//! devd 热插拔监听（v2.4）：后台线程读 `/var/run/devd.seqpacket.pipe`。
//!
//! 这里直接使用 `libc` 的 AF_UNIX SOCK_SEQPACKET：`std` 不暴露 seqpacket。
//! unsafe 仅在 `open_pipe/read_loop` 两个小函数中，封装成安全 channel 后
//! 其余 GUI 代码零 unsafe；socket 不可用时调用方回退到低频轮询。

use std::mem::size_of;
use std::os::raw::{c_char, c_int, c_void};

const DEVD_PIPE: &[u8] = b"/var/run/devd.seqpacket.pipe";

/// 打开 devd socket，成功返回后台线程的 event receiver；失败返回可读错误。
pub fn spawn_listener() -> Result<async_channel::Receiver<String>, String> {
    let fd = open_pipe()?;
    let (sender, receiver) = async_channel::unbounded::<String>();
    std::thread::spawn(move || read_loop(fd, sender));
    Ok(receiver)
}

fn open_pipe() -> Result<c_int, String> {
    unsafe {
        let fd = libc::socket(libc::AF_UNIX, libc::SOCK_SEQPACKET, 0);
        if fd < 0 {
            return Err(format!(
                "devd socket(): {}",
                std::io::Error::last_os_error()
            ));
        }
        let mut addr: libc::sockaddr_un = std::mem::zeroed();
        addr.sun_family = libc::AF_UNIX as libc::sa_family_t;
        let max = addr.sun_path.len().saturating_sub(1);
        for (slot, byte) in addr.sun_path.iter_mut().zip(DEVD_PIPE.iter().take(max)) {
            *slot = *byte as c_char;
        }
        let len = size_of::<libc::sockaddr_un>() as libc::socklen_t;
        if libc::connect(fd, &addr as *const _ as *const libc::sockaddr, len) < 0 {
            let err = std::io::Error::last_os_error();
            libc::close(fd);
            return Err(format!("devd connect(): {err}"));
        }
        Ok(fd)
    }
}

fn read_loop(fd: c_int, sender: async_channel::Sender<String>) {
    let mut buffer = [0u8; 4096];
    loop {
        let read = unsafe { libc::read(fd, buffer.as_mut_ptr() as *mut c_void, buffer.len()) };
        if read > 0 {
            let text = String::from_utf8_lossy(&buffer[..read as usize])
                .trim()
                .to_owned();
            if !text.is_empty() && sender.send_blocking(text).is_err() {
                break;
            }
        } else if read == 0 {
            break;
        } else {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            break;
        }
    }
    unsafe {
        libc::close(fd);
    }
}
