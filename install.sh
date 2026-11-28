#!/bin/sh
# hwinfo-freebsd installer
# 用法：
#   ./install.sh                 # 自动安装（本地 release 或 GitHub 下载）
#   ./install.sh --cli-only      # 只装 CLI
#   ./install.sh --check         # 只检查依赖与安装源
#   ./install.sh --from-source   # 源码构建（需要 Rust/GTK4 开发包）
#   PREFIX=$HOME/.local ./install.sh
#   sudo ./install.sh --uninstall
set -eu

VERSION="${HWINFO_VERSION:-v5.4.1}"
PREFIX="${PREFIX:-/usr/local}"
CLI_ONLY=0
CHECK_ONLY=0
FROM_SOURCE=0
ASSUME_YES=0
UNINSTALL=0
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

info() { printf '==> %s\n' "$*"; }
warn() { printf 'WARN: %s\n' "$*" >&2; }
die() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }

usage() {
    cat <<USAGE
hwinfo-freebsd install.sh（$VERSION）

选项：
  --cli-only       只安装 hwinfo CLI
  --from-source    从当前源码构建（cargo build --release）
  --check          只检查系统/依赖/安装源，不安装
  --yes            包安装不询问
  --prefix PATH    安装前缀（默认 /usr/local）
  --uninstall      删除已安装的 CLI/GUI/desktop/icon
  --help           显示帮助

环境变量：
  HWINFO_VERSION   下载的 release tag（默认 v5.0.0）
  PREFIX           同 --prefix
  SUDO             非 root 时使用的 sudo 命令（默认 sudo）
USAGE
}

for arg in "$@"; do
    case "$arg" in
        --cli-only) CLI_ONLY=1 ;;
        --from-source) FROM_SOURCE=1 ;;
        --check) CHECK_ONLY=1 ;;
        --yes) ASSUME_YES=1 ;;
        --uninstall) UNINSTALL=1 ;;
        --help|-h) usage; exit 0 ;;
        --prefix) die "--prefix 需要参数：--prefix PATH" ;;
        --prefix=*) PREFIX=${arg#--prefix=} ;;
        *) die "未知选项：$arg（--help 查看用法）" ;;
    esac
done
# 支持 --prefix PATH（简单两段解析）
prev=
for arg in "$@"; do
    if [ "$prev" = "--prefix" ]; then PREFIX=$arg; fi
    prev=$arg
done

if [ "$(uname -s)" != "FreeBSD" ]; then
    die "当前不是 FreeBSD（uname -s=$(uname -s)）"
fi
if [ "$(uname -m)" != "amd64" ]; then
    warn "当前架构 $(uname -m)；预编译 release 仅含 amd64，建议 --from-source"
fi

PKG=/usr/sbin/pkg
[ -x "$PKG" ] || PKG=$(command -v pkg 2>/dev/null || true)
[ -n "$PKG" ] && [ -x "$PKG" ] || die "找不到 pkg；请先安装 FreeBSD pkg"

if [ "$(id -u)" -eq 0 ]; then
    SUDO_CMD=
else
    SUDO_CMD="${SUDO:-sudo}"
    command -v "$SUDO_CMD" >/dev/null 2>&1 || die "非 root 且找不到 sudo；请用 root 或设置 SUDO"
fi
as_root() {
    if [ -z "$SUDO_CMD" ]; then "$@"; else "$SUDO_CMD" "$@"; fi
}

has_lib() {
    ldconfig -r 2>/dev/null | grep -q -- "$1"
}
missing_pkgs=""
need_pkg() {
    "$PKG" info -e "$1" >/dev/null 2>&1 || missing_pkgs="$missing_pkgs $1"
}

info "检查基础库（libdevinfo/libgeom/libusb/libcam）"
for lib in libdevinfo.so.7 libgeom.so.5 libusb.so.3 libcam.so.7; do
    has_lib "$lib" || die "缺少 FreeBSD base 库 $lib（需要 FreeBSD 15.x）"
done

if [ "$CLI_ONLY" -eq 0 ]; then
    need_pkg gtk4
fi
need_pkg libdrm
# 预编译二进制由 libdrm_amdgpu 链接，CLI/GUI 都需要；源码构建时也建议安装。
for lib in libdrm.so.2 libdrm_amdgpu.so.1; do
    has_lib "$lib" || missing_pkgs="$missing_pkgs libdrm"
done
if [ "$CLI_ONLY" -eq 0 ]; then
    has_lib libgtk-4.so.1 || missing_pkgs="$missing_pkgs gtk4"
fi
# 去重
missing_pkgs=$(printf '%s\n' $missing_pkgs | sed '/^$/d' | sort -u | tr '\n' ' ')
missing_pkgs=${missing_pkgs# }
missing_pkgs=${missing_pkgs% }
if [ -n "$missing_pkgs" ]; then
    info "缺失包：$missing_pkgs"
    if [ "$CHECK_ONLY" -eq 1 ]; then
        die "依赖不完整（--check 不安装）"
    fi
    if [ "$ASSUME_YES" -eq 0 ]; then
        printf '使用 pkg 安装上述包？[Y/n] '
        read answer
        case "$answer" in n|N|no|NO) die "用户取消依赖安装" ;; esac
    fi
    as_root "$PKG" install -y $missing_pkgs
else
    info "依赖完整"
fi

if [ "$CHECK_ONLY" -eq 1 ]; then
    if [ "$FROM_SOURCE" -eq 1 ]; then
        command -v cargo >/dev/null 2>&1 || die "缺少 cargo（--from-source）"
        command -v cc >/dev/null 2>&1 || die "缺少 cc（--from-source）"
        command -v pkg-config >/dev/null 2>&1 || die "缺少 pkg-config（--from-source）"
    elif [ -x "$SCRIPT_DIR/target/release/hwinfo" ]; then
        info "本地 release 可用：$SCRIPT_DIR/target/release/"
    else
        info "将从 GitHub 下载 $VERSION（网络需可达）"
    fi
    info "检查完成（未安装）"
    exit 0
fi

BIN_DIR="$PREFIX/bin"
APP_DIR="$PREFIX/share/applications"
ICON_DIR="$PREFIX/share/icons/hicolor/scalable/apps"

if [ "$UNINSTALL" -eq 1 ]; then
    for file in "$BIN_DIR/hwinfo" "$BIN_DIR/hwinfo-gui" \
                "$APP_DIR/hwinfo-freebsd.desktop" "$ICON_DIR/hwinfo-freebsd.svg"; do
        [ -e "$file" ] && as_root rm -f "$file" && info "已删除 $file"
    done
    info "卸载完成"
    exit 0
fi

TMP_DIR=$(mktemp -d /tmp/hwinfo-install.XXXXXX)
trap 'rm -rf "$TMP_DIR"' EXIT INT TERM
CLI_SRC=
GUI_SRC=

if [ "$FROM_SOURCE" -eq 1 ]; then
    command -v cargo >/dev/null 2>&1 || die "缺少 cargo（请安装 rust）"
    info "源码构建 release"
    ( cd "$SCRIPT_DIR" && cargo build --release -p cli -p gui )
    CLI_SRC="$SCRIPT_DIR/target/release/hwinfo"
    GUI_SRC="$SCRIPT_DIR/target/release/hwinfo-gui"
elif [ -x "$SCRIPT_DIR/target/release/hwinfo" ] && \
     { [ "$CLI_ONLY" -eq 1 ] || [ -x "$SCRIPT_DIR/target/release/hwinfo-gui" ]; }; then
    info "使用本地 release：$SCRIPT_DIR/target/release/"
    CLI_SRC="$SCRIPT_DIR/target/release/hwinfo"
    GUI_SRC="$SCRIPT_DIR/target/release/hwinfo-gui"
else
    BASE_URL="${HWINFO_BASE_URL:-https://github.com/Nickhades/hwinfo-freebsd/releases/download/$VERSION}"
    info "从 $BASE_URL 下载 $VERSION"
    download() {
        # GitHub release 会 302 到 objects.githubusercontent.com；curl -L 最稳。
        if command -v curl >/dev/null 2>&1; then
            if curl -fsSL --connect-timeout 15 --max-time 120 -o "$2" "$1"; then
                return 0
            fi
            warn "curl 下载失败，回退 fetch"
        fi
        if command -v fetch >/dev/null 2>&1; then
            fetch -q -o "$2" "$1"
            return 0
        fi
        die "缺少可用的 fetch/curl"
    }
    download "$BASE_URL/SHA256SUMS" "$TMP_DIR/SHA256SUMS"
    for name in hwinfo hwinfo-gui; do
        if [ "$name" = hwinfo-gui ] && [ "$CLI_ONLY" -eq 1 ]; then
            continue
        fi
        download "$BASE_URL/$name" "$TMP_DIR/$name"
        expected=$(awk -v file="$name" '$2 == file { print $1 }' "$TMP_DIR/SHA256SUMS")
        [ -n "$expected" ] || die "SHA256SUMS 缺少 $name"
        actual=$(sha256 -q "$TMP_DIR/$name")
        [ "$expected" = "$actual" ] || die "$name 校验失败"
        chmod 0755 "$TMP_DIR/$name"
        info "$name SHA256 校验通过"
    done
    CLI_SRC="$TMP_DIR/hwinfo"
    GUI_SRC="$TMP_DIR/hwinfo-gui"
fi

[ -x "$CLI_SRC" ] || die "找不到可执行 CLI：$CLI_SRC"
if [ "$CLI_ONLY" -eq 0 ]; then
    [ -x "$GUI_SRC" ] || die "找不到可执行 GUI：$GUI_SRC"
fi

if [ "$PREFIX" = "/usr/local" ] && [ "$(id -u)" -ne 0 ]; then
    info "安装到 /usr/local 需要 root"
fi
as_root install -d "$BIN_DIR"
as_root install -m 0755 "$CLI_SRC" "$BIN_DIR/hwinfo"
info "已安装 $BIN_DIR/hwinfo"
if [ "$CLI_ONLY" -eq 0 ]; then
    as_root install -m 0755 "$GUI_SRC" "$BIN_DIR/hwinfo-gui"
    info "已安装 $BIN_DIR/hwinfo-gui"
    if [ -f "$SCRIPT_DIR/assets/icon/icon.svg" ]; then
        as_root install -d "$APP_DIR" "$ICON_DIR"
        as_root install -m 0644 "$SCRIPT_DIR/assets/icon/icon.svg" \
            "$ICON_DIR/hwinfo-freebsd.svg"
        cat > "$TMP_DIR/hwinfo-freebsd.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=FreeBSD HWINFO
Comment=Native FreeBSD hardware information dashboard
Exec=hwinfo-gui
Icon=hwinfo-freebsd
Terminal=false
Categories=System;Utility;
DESKTOP
        as_root install -m 0644 "$TMP_DIR/hwinfo-freebsd.desktop" \
            "$APP_DIR/hwinfo-freebsd.desktop"
        command -v gtk-update-icon-cache >/dev/null 2>&1 && \
            as_root gtk-update-icon-cache -q -f -t "$PREFIX/share/icons/hicolor" 2>/dev/null || true
    fi
fi

info "验证：$BIN_DIR/hwinfo --version"
"$BIN_DIR/hwinfo" --version
info "安装完成"
info "  CLI: $BIN_DIR/hwinfo"
[ "$CLI_ONLY" -eq 0 ] && info "  GUI: $BIN_DIR/hwinfo-gui"
