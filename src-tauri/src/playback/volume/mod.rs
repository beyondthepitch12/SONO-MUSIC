//! System master volume.
//!
//! One port in front of the platform control, so the state machine can be tested
//! without a sound card and so a platform without one degrades to SONO's own gain
//! instead of failing.
//!
//! On Windows the port is the default render endpoint's `IAudioEndpointVolume`:
//! the control the Windows volume flyout and the media keys move, and a
//! multiplier applied by the audio engine to every application on the device.
//! Because it is a multiplier, the sink stays at unity while SONO owns it — two
//! gain stages would make 50 % sound like 25 %.

#[cfg(windows)]
mod windows;

use std::error::Error;
use std::fmt;

/// A platform volume control: a level in `0.0..=1.0` plus the mute flag.
pub trait SystemVolume: fmt::Debug {
    fn volume(&mut self) -> Result<f32, VolumeError>;
    fn set_volume(&mut self, volume: f32) -> Result<(), VolumeError>;
    fn muted(&mut self) -> Result<bool, VolumeError>;
    fn set_muted(&mut self, muted: bool) -> Result<(), VolumeError>;
    /// Human description for the diagnostics log.
    fn describe(&self) -> String;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeError {
    message: String,
}

// Constructed by the platform implementations below and in tests; on a Linux
// build only the test fake calls it, so the non-test build would warn.
#[cfg_attr(not(windows), allow(dead_code))]
impl VolumeError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for VolumeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for VolumeError {}

/// Builds the control, or returns `None` while the platform has nothing to give
/// (no device yet, audio service stopped). The session retries later.
pub type VolumeFactory = Box<dyn FnMut() -> Option<Box<dyn SystemVolume>> + Send>;

#[cfg(windows)]
pub fn platform_factory() -> VolumeFactory {
    Box::new(|| match windows::EndpointVolume::open() {
        Ok(volume) => Some(Box::new(volume) as Box<dyn SystemVolume>),
        Err(error) => {
            eprintln!("[sono] system volume unavailable: {error}");
            None
        }
    })
}

#[cfg(not(windows))]
pub fn platform_factory() -> VolumeFactory {
    Box::new(|| None)
}
