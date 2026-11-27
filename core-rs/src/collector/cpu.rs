//! CPUID 采集（v2.1）：raw-cpuid 在 Rust 内安全读取，FreeBSD/Linux 通用。
//!
//! 不做 CPU 型号/缓存大小表硬编码：品牌串、family/model/stepping、
//! 指令集位、缓存拓扑全部来自 CPUID；频率来自 CPUID 0x16（若 CPU 支持）。

use raw_cpuid::CpuId;

use crate::model::{CpuCache, CpuInfo};

/// 采集 CPU0 的 CPUID 信息；非 x86 或 CPUID 不可用时返回 None。
pub fn collect() -> Option<CpuInfo> {
    let cpuid = CpuId::new();
    let vendor = cpuid
        .get_vendor_info()
        .map(|vendor| vendor.as_str().trim().to_owned())
        .filter(|vendor| !vendor.is_empty())?;
    let brand = cpuid
        .get_processor_brand_string()
        .map(|brand| brand.as_str().trim().to_owned())
        .unwrap_or_default();
    let feature_info = cpuid.get_feature_info()?;

    let microcode = crate::ffi::cpu::microcode();
    let family = feature_info.family_id();
    let model = feature_info.model_id();
    let stepping = feature_info.stepping_id();

    let (base_mhz, max_mhz) = cpuid
        .get_processor_frequency_info()
        .map(|info| {
            let base = info.processor_base_frequency();
            let max = info.processor_max_frequency();
            ((base > 0).then_some(base), (max > 0).then_some(max))
        })
        .unwrap_or((None, None));

    let mut features = Vec::new();
    macro_rules! feature {
        ($flag:expr, $name:expr) => {
            if $flag {
                features.push($name.to_owned());
            }
        };
    }
    feature!(feature_info.has_sse2(), "SSE2");
    feature!(feature_info.has_sse41(), "SSE4.1");
    feature!(feature_info.has_sse42(), "SSE4.2");
    feature!(feature_info.has_avx(), "AVX");
    feature!(feature_info.has_fma(), "FMA3");
    feature!(feature_info.has_aesni(), "AES-NI");
    feature!(feature_info.has_popcnt(), "POPCNT");
    feature!(feature_info.has_rdrand(), "RDRAND");
    feature!(feature_info.has_xsave(), "XSAVE");
    feature!(feature_info.has_oxsave(), "OSXSAVE");

    if let Some(extended) = cpuid.get_extended_feature_info() {
        feature!(extended.has_avx2(), "AVX2");
        feature!(extended.has_bmi1(), "BMI1");
        feature!(extended.has_bmi2(), "BMI2");
        feature!(extended.has_sha(), "SHA-NI");
        feature!(extended.has_avx512f(), "AVX-512F");
        feature!(extended.has_avx512cd(), "AVX-512CD");
        feature!(extended.has_avx512bw(), "AVX-512BW");
        feature!(extended.has_avx512dq(), "AVX-512DQ");
        feature!(extended.has_avx512vl(), "AVX-512VL");
        feature!(extended.has_avx512vbmi(), "AVX-512VBMI");
        feature!(extended.has_avx512vnni(), "AVX-512VNNI");
    }

    let caches = collect_caches(&cpuid);
    Some(CpuInfo {
        vendor,
        brand,
        family,
        model,
        stepping,
        microcode,
        base_mhz,
        max_mhz,
        features,
        caches,
    })
}

fn collect_caches<R: raw_cpuid::CpuIdReader>(cpuid: &CpuId<R>) -> Vec<CpuCache> {
    let Some(iter) = cpuid.get_cache_parameters() else {
        return Vec::new();
    };
    let mut caches = Vec::new();
    for cache in iter {
        if cache.level() == 0 {
            continue;
        }
        let ways = cache.associativity();
        let sets = cache.sets();
        let line = cache.coherency_line_size();
        let partitions = cache.physical_line_partitions().max(1);
        let size_bytes = (ways as u64)
            .saturating_mul(sets as u64)
            .saturating_mul(line as u64)
            .saturating_mul(partitions as u64);
        if size_bytes == 0 {
            continue;
        }
        let item = CpuCache {
            level: cache.level(),
            kind: cache.cache_type().to_string(),
            size_bytes,
            line_size: line as u32,
            ways: ways as u32,
            shared_by: cache.max_cores_for_cache() as u32,
        };
        if !caches.contains(&item) {
            caches.push(item);
        }
    }
    caches.sort_by_key(|cache| (cache.level, cache.kind.clone()));
    caches
}

#[cfg(test)]
mod tests {
    use super::collect;

    #[test]
    fn cpuid_reports_vendor_brand_and_cache() {
        let cpu = collect().expect("x86_64 CPUID 应可用");
        assert!(!cpu.vendor.is_empty());
        assert!(!cpu.brand.is_empty());
        assert!(cpu.stepping <= 15);
        assert!(!cpu.caches.is_empty(), "至少应有 L1 缓存");
        assert!(cpu.caches.iter().any(|cache| cache.level == 1));
        assert!(cpu.caches.iter().all(|cache| cache.size_bytes > 0));
    }
}
