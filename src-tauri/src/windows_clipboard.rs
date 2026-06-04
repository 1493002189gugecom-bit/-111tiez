#[cfg(target_os = "windows")]
mod imp {
    use std::ffi::CString;
    use std::ptr;
    use windows::core::PCSTR;
    use windows::Win32::Foundation::{HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable,
        OpenClipboard, RegisterClipboardFormatA, SetClipboardData,
    };
    use windows::Win32::System::Memory::{
        GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
    };

    const CF_UNICODETEXT: u32 = 13;
    const HTML_FORMAT: &str = "HTML Format";
    const RTF_FORMAT: &str = "Rich Text Format";

    struct ClipboardGuard;

    impl ClipboardGuard {
        fn open() -> Result<Self, String> {
            unsafe { OpenClipboard(None) }
                .map(|_| Self)
                .map_err(|err| err.to_string())
        }
    }

    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            let _ = unsafe { CloseClipboard() };
        }
    }

    pub fn read_rich_text() -> Option<String> {
        read_registered_format(HTML_FORMAT).or_else(|| read_registered_format(RTF_FORMAT))
    }

    pub fn write_rtf(rtf: &str, alt_text: &str) -> Result<(), String> {
        let _guard = ClipboardGuard::open()?;
        unsafe { EmptyClipboard() }.map_err(|err| err.to_string())?;
        set_unicode_text(alt_text)?;
        let format = registered_format(RTF_FORMAT)?;
        set_bytes(format, rtf.as_bytes())
    }

    fn read_registered_format(name: &str) -> Option<String> {
        let _guard = ClipboardGuard::open().ok()?;
        let format = registered_format(name).ok()?;
        unsafe { IsClipboardFormatAvailable(format) }.ok()?;
        let handle = unsafe { GetClipboardData(format) }.ok()?;
        read_handle_bytes(handle).and_then(|bytes| String::from_utf8(bytes).ok())
    }

    fn registered_format(name: &str) -> Result<u32, String> {
        let name = CString::new(name).map_err(|err| err.to_string())?;
        let format = unsafe { RegisterClipboardFormatA(PCSTR(name.as_ptr() as *const u8)) };
        if format == 0 {
            Err(format!("failed to register clipboard format {name:?}"))
        } else {
            Ok(format)
        }
    }

    fn read_handle_bytes(handle: HANDLE) -> Option<Vec<u8>> {
        let hglobal = HGLOBAL(handle.0);
        let size = unsafe { GlobalSize(hglobal) };
        if size == 0 {
            return None;
        }
        let ptr = unsafe { GlobalLock(hglobal) } as *const u8;
        if ptr.is_null() {
            return None;
        }
        let bytes = unsafe { std::slice::from_raw_parts(ptr, size) }
            .iter()
            .copied()
            .take_while(|byte| *byte != 0)
            .collect::<Vec<_>>();
        let _ = unsafe { GlobalUnlock(hglobal) };
        Some(bytes)
    }

    fn set_unicode_text(text: &str) -> Result<(), String> {
        let mut wide = text.encode_utf16().collect::<Vec<_>>();
        wide.push(0);
        let bytes = unsafe {
            std::slice::from_raw_parts(
                wide.as_ptr() as *const u8,
                wide.len() * std::mem::size_of::<u16>(),
            )
        };
        set_bytes(CF_UNICODETEXT, bytes)
    }

    fn set_bytes(format: u32, bytes: &[u8]) -> Result<(), String> {
        let hglobal = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len() + 1) }
            .map_err(|err| err.to_string())?;
        let ptr = unsafe { GlobalLock(hglobal) } as *mut u8;
        if ptr.is_null() {
            return Err("failed to lock clipboard memory".to_string());
        }
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            ptr.add(bytes.len()).write(0);
        }
        let _ = unsafe { GlobalUnlock(hglobal) };
        unsafe { SetClipboardData(format, Some(HANDLE(hglobal.0))) }
            .map(|_| ())
            .map_err(|err| err.to_string())
    }
}

#[cfg(target_os = "windows")]
pub use imp::{read_rich_text, write_rtf};

#[cfg(not(target_os = "windows"))]
pub fn read_rich_text() -> Option<String> {
    None
}

#[cfg(not(target_os = "windows"))]
pub fn write_rtf(_rtf: &str, _alt_text: &str) -> Result<(), String> {
    Err("RTF clipboard support is only available on Windows".to_string())
}
