//! XSTL Audio — Audio completo (XAudio2, XMA, Opus, AcpHal, xapu)

pub mod xaudio;
pub mod xma;
pub mod opus;
pub mod acphal;
pub mod xapu;

pub use xaudio::XAudioEngine;
pub use xma::XmaDecoder;
pub use opus::OpusDecoder;
pub use acphal::AcpHal;
pub use xapu::XapuEngine;