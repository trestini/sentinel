use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};

pub const PROM_CACHE_HIT: &str = "sentinel_cache_hit";
pub const PROM_CACHE_MISS: &str = "sentinel_cache_miss";

pub fn init_metrics() -> PrometheusHandle {
    let prom = PrometheusBuilder::new();
    prom.install_recorder()
        .expect("Prometheus metrics exporter failed to start")
}
