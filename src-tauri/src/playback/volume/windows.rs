//! Windows Core Audio master volume.
//!
//! `IAudioEndpointVolume` on the default render endpoint is the same control the
//! Windows volume flyout and the media keys move, which is what makes SONO's
//! slider stay in step with the rest of the machine in both directions.
//!
//! Everything here runs on the audio worker thread. cpal initialises COM as an
//! apartment-threaded apartment on the thread that opens the device, so this
//! module initialises COM the same way first and tolerates a second attempt: a
//! mismatch (`COINIT_MULTITHREADED` elsewhere) would make the endpoint unusable.

use std::fmt;
use std::ptr;

use windows::core::IUnknown;
use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};

use super::{SystemVolume, VolumeError};

/// Initialises COM on the calling thread, once. Safe to call again.
fn ensure_com() -> Result<(), VolumeError> {
    // SAFETY: no reserved value; a thread that is already initialised returns
    // S_FALSE, and one initialised with another model returns
    // RPC_E_CHANGED_MODE, which COM tolerates for marshalled calls.
    let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    if result.is_ok() || result == RPC_E_CHANGED_MODE {
        Ok(())
    } else {
        Err(VolumeError::new(format!(
            "COM is unavailable on the audio thread ({result:?})"
        )))
    }
}

pub struct EndpointVolume {
    inner: IAudioEndpointVolume,
    description: String,
}

impl fmt::Debug for EndpointVolume {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "EndpointVolume({})", self.description)
    }
}

impl EndpointVolume {
    pub fn open() -> Result<Self, VolumeError> {
        ensure_com()?;

        // SAFETY: COM is initialised above; the enum is in-process and every
        // returned interface is held for the lifetime of the struct.
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None::<&IUnknown>, CLSCTX_ALL).map_err(
                    |error| VolumeError::new(format!("no audio device enumerator: {error}")),
                )?;

            let device = enumerator
                .GetDefaultAudioEndpoint(eRender, eMultimedia)
                .map_err(|error| VolumeError::new(format!("no default output device: {error}")))?;

            let inner: IAudioEndpointVolume =
                device.Activate(CLSCTX_ALL, None).map_err(|error| {
                    VolumeError::new(format!("the output device exposes no volume: {error}"))
                })?;

            Ok(Self {
                inner,
                description: "default output endpoint".to_string(),
            })
        }
    }

    fn describe_error(what: &str, error: windows::core::Error) -> VolumeError {
        VolumeError::new(format!("{what}: {error}"))
    }
}

impl SystemVolume for EndpointVolume {
    fn volume(&mut self) -> Result<f32, VolumeError> {
        // SAFETY: read-only call on a live interface held by `self`.
        unsafe { self.inner.GetMasterVolumeLevelScalar() }
            .map_err(|error| Self::describe_error("the system volume could not be read", error))
    }

    fn set_volume(&mut self, volume: f32) -> Result<(), VolumeError> {
        // A null event context means "no correlation id": Windows attributes the
        // change to this process, exactly as if the user had moved the flyout.
        // SAFETY: see above; the pointer argument is documented as optional.
        unsafe {
            self.inner
                .SetMasterVolumeLevelScalar(volume.clamp(0.0, 1.0), ptr::null())
        }
        .map_err(|error| Self::describe_error("the system volume could not be set", error))
    }

    fn muted(&mut self) -> Result<bool, VolumeError> {
        // SAFETY: read-only call on a live interface held by `self`.
        unsafe { self.inner.GetMute() }
            .map(|muted| muted.as_bool())
            .map_err(|error| Self::describe_error("the system mute state could not be read", error))
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), VolumeError> {
        // SAFETY: see `set_volume`; the pointer argument is documented as optional.
        unsafe { self.inner.SetMute(muted, ptr::null()) }
            .map_err(|error| Self::describe_error("the system mute state could not be set", error))
    }

    fn describe(&self) -> String {
        self.description.clone()
    }
}
