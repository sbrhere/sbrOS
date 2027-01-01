use std::{
    ffi::c_void,
    ptr::{null, null_mut},
};
use windows_sys::{w, Win32::Networking::WinHttp::*};
#[derive(Debug, PartialEq)]
pub enum Error {
    Windows(i32),
    Status(u32),
    TooBig,
}
impl Error {
    fn last() -> Self {
        Self::Windows(std::io::Error::last_os_error().raw_os_error().unwrap_or(0))
    }
    pub fn reason(&self) -> String {
        match self {
            Self::Windows(n) => format!("Windows network error {n}"),
            Self::Status(n) => format!("HTTP {n}"),
            Self::TooBig => "Response exceeds expected size".into(),
        }
    }
    fn transient(&self) -> bool {
        matches!(
            self,
            Self::Windows(12002 | 12007 | 12029 | 12030 | 12031 | 12032 | 12152)
                | Self::Status(408 | 500 | 502 | 503 | 504)
        )
    }
}
struct Http(*mut c_void);
impl Http {
    fn new(p: *mut c_void) -> Result<Self, Error> {
        if p.is_null() {
            Err(Error::last())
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
pub fn fetch(api: bool, path: &str, limit: usize) -> Result<Vec<u8>, Error> {
    match once(api, path, limit) {
        Err(e) if e.transient() => {
            std::thread::sleep(std::time::Duration::from_secs(2));
            once(api, path, limit)
        }
        result => result,
    }
}
fn once(api: bool, path: &str, limit: usize) -> Result<Vec<u8>, Error> {
    let target: Vec<u16> = path.encode_utf16().chain([0]).collect();
    unsafe {
        let session = Http::new(WinHttpOpen(
            w!("SimoIsland/0.4.1"),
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
        let (header, n) = if api && path.contains("/releases/assets/") {
            (w!("Accept: application/octet-stream\r\n"), u32::MAX)
        } else {
            (null(), 0)
        };
        if WinHttpSendRequest(req, header, n, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req, null_mut()) == 0
        {
            return Err(Error::last());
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
        {
            return Err(Error::last());
        }
        if status != 200 {
            return Err(Error::Status(status));
        }
        let mut data = Vec::new();
        let mut part = [0u8; 16384];
        loop {
            let mut len = 0;
            if WinHttpReadData(req, part.as_mut_ptr() as _, part.len() as u32, &mut len) == 0 {
                return Err(Error::last());
            }
            if len == 0 {
                return Ok(data);
            }
            if data.len() + len as usize > limit {
                return Err(Error::TooBig);
            }
            data.extend_from_slice(&part[..len as usize]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_policy() {
        assert!(Error::Status(503).transient());
        assert!(Error::Windows(12002).transient());
        for n in [401, 403, 404, 429] {
            assert!(!Error::Status(n).transient());
        }
        assert!(!Error::Windows(12175).transient());
    }
}
