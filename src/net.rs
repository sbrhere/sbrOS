use std::{
    ffi::c_void,
    ptr::{null, null_mut},
};
use windows_sys::{w, Win32::Networking::WinHttp::*};
struct Http(*mut c_void);
impl Http {
    fn new(p: *mut c_void) -> Result<Self, ()> {
        if p.is_null() {
            Err(())
        } else {
            Ok(Self(p))
        }
    }
}
impl Drop for Http {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
pub fn fetch(api: bool, path: &str, limit: usize) -> Result<Vec<u8>, ()> {
    let target: Vec<u16> = path.encode_utf16().chain([0]).collect();
    unsafe {
        let session = Http::new(WinHttpOpen(
            w!("SimoIsland/0.3"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, 8000, 8000, 10000, 15000);
        let host = if api {
            w!("api.github.com")
        } else {
            w!("github.com")
        };
        let site = Http::new(WinHttpConnect(session.0, host, 443, 0))?;
        let request = Http::new(WinHttpOpenRequest(
            site.0,
            w!("GET"),
            target.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE | WINHTTP_FLAG_REFRESH,
        ))?;
        let req = request.0;
        if WinHttpSendRequest(req, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req, null_mut()) == 0
        {
            return Err(());
        }
        let mut status = 0u32;
        if WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status as *mut _ as _,
            &mut 4,
            null_mut(),
        ) == 0
            || status != 200
        {
            return Err(());
        }
        let mut data = Vec::new();
        let mut part = [0u8; 16384];
        loop {
            let mut len = 0;
            if WinHttpReadData(req, part.as_mut_ptr() as _, part.len() as u32, &mut len) == 0 {
                return Err(());
            }
            if len == 0 {
                return Ok(data);
            }
            if data.len() + len as usize > limit {
                return Err(());
            }
            data.extend_from_slice(&part[..len as usize]);
        }
    }
}
