//! Small Windows platform reads shared by theme and backdrop helpers.

#[cfg(target_os = "windows")]
pub(crate) fn read_dword(subkey: &str, value: &str) -> Option<u32> {
    use core::ffi::c_void;

    // RegGetValueW flag restricting the read to REG_DWORD data.
    const RRF_RT_REG_DWORD: u32 = 0x0000_0010;
    const HKEY_CURRENT_USER: usize = 0x8000_0001;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(
            hkey: *mut c_void,
            subkey: *const u16,
            value: *const u16,
            flags: u32,
            value_type: *mut u32,
            data: *mut c_void,
            data_size: *mut u32,
        ) -> i32;
    }

    let subkey: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let value: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let mut data: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: the strings are NUL-terminated, `data` is a live u32 and `size`
    // matches its size; HKEY_CURRENT_USER is a predefined registry handle.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER as *mut c_void,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut data).cast::<c_void>(),
            &mut size,
        )
    };
    (status == 0).then_some(data)
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn read_dword(_subkey: &str, _value: &str) -> Option<u32> {
    None
}

#[cfg(target_os = "windows")]
pub(crate) fn build_number() -> u32 {
    #[repr(C)]
    struct OsVersionInfoW {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        csd_version: [u16; 128],
    }

    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut OsVersionInfoW) -> i32;
    }

    let mut info = OsVersionInfoW {
        size: std::mem::size_of::<OsVersionInfoW>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        csd_version: [0; 128],
    };
    // SAFETY: `info` is a live, correctly sized RTL_OSVERSIONINFOW buffer.
    let status = unsafe { RtlGetVersion(&mut info) };
    if status == 0 { info.build } else { 0 }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn build_number() -> u32 {
    0
}

#[cfg(target_os = "windows")]
pub(crate) fn mouse_hover_time_ms() -> u32 {
    use core::ffi::c_void;

    // SPI_GETMOUSEHOVERTIME; WinUI's ToolTipService reads the same value.
    const SPI_GETMOUSEHOVERTIME: u32 = 0x0060;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, data: *mut c_void, win_ini: u32) -> i32;
    }

    let mut value: u32 = 0;
    // SAFETY: `value` is a live u32 and SPI_GETMOUSEHOVERTIME writes a UINT.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETMOUSEHOVERTIME,
            0,
            (&raw mut value).cast::<c_void>(),
            0,
        )
    };
    if ok != 0 && value > 0 { value } else { 400 }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn mouse_hover_time_ms() -> u32 {
    400
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "windows")]
    #[test]
    fn windows_reads_work() {
        assert!(super::build_number() > 0);
        assert!(super::read_dword("Software\\Microsoft\\Windows\\DWM", "AccentColor").is_some());
    }
}
