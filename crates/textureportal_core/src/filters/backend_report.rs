// Path: crates/textureportal_core/src/filters/backend_report.rs
// Description: Filter backend execution reporting.

use crate::config::options::ComputeBackend;
use crate::BackendExecution;

#[derive(Clone, Debug)]
pub struct BackendUsage {
    requested: ComputeBackend,
    gpu_accelerated_ops: Vec<String>,
    cpu_fallback_ops: Vec<String>,
}

impl BackendUsage {
    pub fn new(requested: ComputeBackend) -> Self {
        Self {
            requested,
            gpu_accelerated_ops: Vec::new(),
            cpu_fallback_ops: Vec::new(),
        }
    }

    pub fn record(&mut self, op: &str, executed: ComputeBackend) {
        match executed {
            ComputeBackend::Gpu => self.gpu_accelerated_ops.push(op.to_string()),
            ComputeBackend::Cpu if self.requested != ComputeBackend::Cpu => {
                self.cpu_fallback_ops.push(op.to_string());
            }
            _ => {}
        }
    }

    pub fn requested(&self) -> ComputeBackend {
        self.requested
    }

    pub fn executed(&self) -> BackendExecution {
        match (
            self.gpu_accelerated_ops.is_empty(),
            self.cpu_fallback_ops.is_empty(),
        ) {
            (false, false) => BackendExecution::Hybrid,
            (false, true) => BackendExecution::Gpu,
            (true, _) => BackendExecution::Cpu,
        }
    }

    pub fn gpu_fallback(&self) -> bool {
        self.requested != ComputeBackend::Cpu && !self.cpu_fallback_ops.is_empty()
    }

    pub fn gpu_accelerated_ops(&self) -> Vec<String> {
        self.gpu_accelerated_ops.clone()
    }

    pub fn cpu_fallback_ops(&self) -> Vec<String> {
        self.cpu_fallback_ops.clone()
    }
}

pub struct FilterResult<T> {
    pub output: T,
    pub executed: ComputeBackend,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_reports_mixed_execution_as_hybrid() {
        let mut usage = BackendUsage::new(ComputeBackend::Auto);
        usage.record("large_blur", ComputeBackend::Cpu);
        usage.record("small_blur", ComputeBackend::Gpu);

        assert_eq!(usage.requested(), ComputeBackend::Auto);
        assert_eq!(usage.executed(), BackendExecution::Hybrid);
        assert!(usage.gpu_fallback());
        assert_eq!(usage.cpu_fallback_ops(), vec!["large_blur".to_string()]);
        assert_eq!(usage.gpu_accelerated_ops(), vec!["small_blur".to_string()]);
    }

    #[test]
    fn cpu_request_does_not_call_cpu_work_a_fallback() {
        let mut usage = BackendUsage::new(ComputeBackend::Cpu);
        usage.record("cpu_blur", ComputeBackend::Cpu);

        assert_eq!(usage.executed(), BackendExecution::Cpu);
        assert!(!usage.gpu_fallback());
        assert!(usage.cpu_fallback_ops().is_empty());
    }
}
