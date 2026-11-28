//! XSTL Upscaling - FSR/DLSS/XeSS + Frame Generation Universal

pub mod optiscaler;
pub mod dlss;
pub mod xess;
pub mod manager;

pub use optiscaler::OptiScalerConfig;
pub use dlss::DlssConfig;
pub use xess::XessConfig;
pub use manager::UpscalingManager;