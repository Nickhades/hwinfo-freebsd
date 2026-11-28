//! CPU 核心温度聚合纯函数（无 GTK 依赖，便于单测）。

pub const CORE_OUTLIER_DELTA: f32 = 3.0;
pub const CORE_UNIFORM_EPS: f32 = 0.1;

#[derive(Debug, Clone, PartialEq)]
pub struct AggregatedCores {
    pub avg: f32,
    pub max: f32,
    pub min: f32,
    pub outliers: Vec<(usize, f32)>,
    pub is_uniform: bool,
}

/// 纯聚合函数：空数组/全同值/离群三种情况都可单测。
pub fn aggregate_core_temps(cores: &[(usize, f32)]) -> AggregatedCores {
    if cores.is_empty() {
        return AggregatedCores {
            avg: 0.0,
            max: 0.0,
            min: 0.0,
            outliers: Vec::new(),
            is_uniform: true,
        };
    }
    let sum: f32 = cores.iter().map(|(_, temp)| *temp).sum();
    let avg = sum / cores.len() as f32;
    let max = cores.iter().map(|(_, temp)| *temp).fold(f32::MIN, f32::max);
    let min = cores.iter().map(|(_, temp)| *temp).fold(f32::MAX, f32::min);
    let raw_outliers: Vec<(usize, f32)> = cores
        .iter()
        .filter(|(_, temp)| (*temp - avg).abs() > CORE_OUTLIER_DELTA)
        .cloned()
        .collect();
    // 两簇温度（如大小核/单侧出风口）常会出现超过半数的“离群核”；
    // 此时点名会变成噪音，退回区间带，由 UI 展示 min~max。
    let outliers = if raw_outliers.len() > cores.len() / 2 {
        Vec::new()
    } else {
        raw_outliers
    };
    AggregatedCores {
        avg,
        max,
        min,
        outliers,
        is_uniform: (max - min) < CORE_UNIFORM_EPS,
    }
}

#[cfg(test)]
mod tests {
    use super::{aggregate_core_temps, CORE_OUTLIER_DELTA};

    #[test]
    fn empty_is_valid() {
        let agg = aggregate_core_temps(&[]);
        assert_eq!(agg.avg, 0.0);
        assert!(agg.outliers.is_empty());
        assert!(agg.is_uniform);
    }

    #[test]
    fn uniform_cores_collapse() {
        let cores = (0..16).map(|core| (core, 42.7)).collect::<Vec<_>>();
        let agg = aggregate_core_temps(&cores);
        assert!(agg.is_uniform);
        assert!(agg.outliers.is_empty());
        assert!((agg.avg - 42.7).abs() < 1e-4);
        assert!((agg.max - 42.7).abs() < 1e-4);
        assert!((agg.min - 42.7).abs() < 1e-4);
    }

    #[test]
    fn outlier_core_is_named() {
        let mut cores = (0..16).map(|core| (core, 42.2)).collect::<Vec<_>>();
        cores[13].1 = 51.0;
        let agg = aggregate_core_temps(&cores);
        assert!(!agg.is_uniform);
        assert!(agg
            .outliers
            .iter()
            .any(|(core, temp)| *core == 13 && *temp == 51.0));
        assert!(agg
            .outliers
            .iter()
            .all(|(_, temp)| (temp - agg.avg).abs() > CORE_OUTLIER_DELTA));
    }

    #[test]
    fn jitter_within_eps_is_uniform() {
        // 传感器批次/精度抖动 ±0.05°C 不应触发“展开逐核”。
        let cores = (0..16)
            .map(|core| (core, 42.70_f32 + (core as f32 % 3.0) * 0.02))
            .collect::<Vec<_>>();
        let agg = aggregate_core_temps(&cores);
        assert!(agg.is_uniform, "0.05°C jitter must be uniform: {agg:?}");
        assert!(agg.outliers.is_empty());
    }

    #[test]
    fn two_clusters_do_not_name_more_than_half() {
        let mut cores = Vec::new();
        cores.extend((0..8).map(|core| (core, 50.0)));
        cores.extend((8..16).map(|core| (core, 42.0)));
        let agg = aggregate_core_temps(&cores);
        assert!(!agg.is_uniform);
        assert!(
            agg.outliers.is_empty(),
            "two clusters must fall back to range: {agg:?}"
        );
        assert!((agg.avg - 46.0).abs() < 1e-4);
        assert_eq!(agg.max, 50.0);
        assert_eq!(agg.min, 42.0);
    }
}
