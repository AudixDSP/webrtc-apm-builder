//! WebRTC Audio Processing Module (APM) C-FFI Shared Library
//!
//! Exposes a high-performance, real-time safe C-ABI interface around the
//! pure-Rust WebRTC Audio Processing pipeline provided by the `sonora` engine.
//!
//! Provides the complete WebRTC audio processing suite:
//! - Acoustic Echo Cancellation (AEC3) with delay estimation and echo suppression
//! - Noise Suppression (NS) with adaptive Wiener filtering
//! - Automatic Gain Control (AGC2 / Gain Controller 2) with RNN VAD and digital limiter
//! - High-Pass Filter (HPF) for DC offset removal and low-frequency rumble rejection
//! - Pre-amplifier & Capture Level Adjustment
//! - Playout / Render stream analysis for echo reference modeling
//! - Multi-channel capture downmixing and interleaved/planar audio formats (f32 & i16)

pub mod types;

mod conversions;
pub mod functions;
mod panic_guard;

pub use functions::*;
pub use types::*;
