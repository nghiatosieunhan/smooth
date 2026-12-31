//! Connecting Bluetooth headphones and speakers. Windows has no call for it: the request goes to
//! the audio driver behind the device, as the sound settings send it.
use crate::util::take;
use windows::core::*;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::KernelStreaming::*;
use windows::Win32::System::Com::StructuredStorage::PropVariantToGUID;
use windows::Win32::System::Com::*;

/// Which physical device something belongs to.
const CONTAINER: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c), pid: 2 };

/// The driver behind one Bluetooth sound output or microphone. A device can have several.
pub struct Driver {
    pub container: GUID,
    filter: IMMDevice,
}

impl Driver {
    pub fn ask(&self, connect: bool) -> Result<()> {
        let id = if connect { KSPROPERTY_ONESHOT_RECONNECT } else { KSPROPERTY_ONESHOT_DISCONNECT };
        let what = KSIDENTIFIER { Anonymous: KSIDENTIFIER_0 { Anonymous: KSIDENTIFIER_0_0 { Set: KSPROPSETID_BtAudio, Id: id.0 as u32, Flags: KSPROPERTY_TYPE_GET } } };
        unsafe {
            let control: IKsControl = self.filter.Activate(CLSCTX_ALL, None)?;
            let mut got = 0;
            control.KsProperty(&what, size_of::<KSIDENTIFIER>() as u32, std::ptr::null_mut(), 0, &mut got)
        }
    }
}

/// Those of every paired device, connected or not.
pub fn drivers() -> Vec<Driver> {
    all().unwrap_or_default()
}

fn all() -> Result<Vec<Driver>> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let ends = e.EnumAudioEndpoints(eAll, DEVICE_STATE(DEVICE_STATEMASK_ALL))?;
        let mut out = vec![];
        for i in 0..ends.GetCount()? {
            let one = || -> Result<Option<Driver>> {
                let end = ends.Item(i)?;
                let topology: IDeviceTopology = end.Activate(CLSCTX_ALL, None)?;
                let id = take(topology.GetConnector(0)?.GetDeviceIdConnectedTo()?);
                if !id.to_lowercase().contains(r"\\?\bth") {
                    return Ok(None);
                }
                let container = PropVariantToGUID(&end.OpenPropertyStore(STGM_READ)?.GetValue(&CONTAINER)?)?;
                Ok(Some(Driver { container, filter: e.GetDevice(&HSTRING::from(id))? }))
            };
            // Some of them are remnants that cannot be asked anything.
            if let Ok(Some(d)) = one() {
                out.push(d);
            }
        }
        Ok(out)
    }
}
