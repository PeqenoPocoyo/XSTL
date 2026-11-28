//! XSTL Upscaling - FSR/DLSS/XeSS + Frame Generation Universal

pub mod optiscaler;
pub mod dlss;
pub mod dlss_real;
pub mod xess;
pub mod xess_real;
pub mod fsr;
pub mod manager;
pub mod ffi;
pub mod antilag;
pub mod config_lock;

pub use optiscaler::OptiScalerConfig;
pub use dlss::DlssConfig;
pub use dlss_real::StreamlineDlss;
pub use xess::XessConfig;
pub use xess_real::XessContext;
pub use fsr::FsrConfig;
pub use manager::UpscalingManager;
pub use ffi::*;
pub use antilag::AntiLagConfig;
pub use config_lock::{ConfigLockManager, ConfigSnapshot, LockState, LockReason};