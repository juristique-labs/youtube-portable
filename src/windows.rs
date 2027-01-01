// Copyright (c) 2026 Pascal FROMAGER
// SPDX-License-Identifier: Apache-2.0

use crate::language::{Language, tr};
use std::ffi::{OsStr, c_void};
use std::io::{self, Write};
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, MAX_PATH};
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MoveFileExW};
use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::JobObjects::*;
use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows_sys::Win32::UI::Shell::*;

fn wide(value: impl AsRef<OsStr>) -> Vec<u16> {
    value.as_ref().encode_wide().chain([0]).collect()
}

pub fn desktop() -> io::Result<PathBuf> {
    let mut path = null_mut();
    // The shell allocates the returned UTF-16 string with CoTaskMemAlloc.
    unsafe {
        let status = SHGetKnownFolderPath(&FOLDERID_Desktop, 0, null_mut(), &mut path);
        if status < 0 {
            CoTaskMemFree(path.cast());
            return Err(io::Error::other(match Language::current() {
                Language::French => format!("Bureau Windows inaccessible ({status:#x})"),
                Language::English => format!("Windows desktop unavailable ({status:#x})"),
                Language::Spanish => format!("Escritorio de Windows no disponible ({status:#x})"),
                Language::SimplifiedChinese => format!("无法访问 Windows 桌面 ({status:#x})"),
            }));
        }
        let length = (0..).take_while(|&index| *path.add(index) != 0).count();
        let result = PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(
            path, length,
        )));
        CoTaskMemFree(path.cast());
        Ok(result)
    }
}

pub fn choose_folder() -> io::Result<Option<PathBuf>> {
    // The native dialog is modal and runs on the GUI thread with a COM apartment.
    unsafe {
        let result = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        if result < 0 {
            return Err(io::Error::other(match Language::current() {
                Language::French => format!("Sélecteur de dossier indisponible ({result:#x})"),
                Language::English => format!("Folder picker unavailable ({result:#x})"),
                Language::Spanish => {
                    format!("No se puede abrir el selector de carpetas ({result:#x})")
                }
                Language::SimplifiedChinese => format!("无法打开文件夹选择器 ({result:#x})"),
            }));
        }
        let title = wide(tr(
            "Choisir le dossier de destination",
            "Choose destination folder",
            "Elegir carpeta de destino",
            "选择保存文件夹",
        ));
        let browse = BROWSEINFOW {
            hwndOwner: GetActiveWindow(),
            lpszTitle: title.as_ptr(),
            ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
            ..zeroed()
        };
        let chosen = SHBrowseForFolderW(&browse);
        let mut path = [0; MAX_PATH as usize];
        let result = if chosen.is_null() {
            Ok(None)
        } else if SHGetPathFromIDListW(chosen, path.as_mut_ptr()) == 0 {
            Err(io::Error::other(tr(
                "Le dossier choisi est inaccessible ou son chemin est trop long.",
                "The selected folder is inaccessible or its path is too long.",
                "La carpeta no es accesible o su ruta es demasiado larga.",
                "无法访问文件夹或路径过长。",
            )))
        } else {
            let length = path
                .iter()
                .position(|&character| character == 0)
                .unwrap_or(path.len());
            Ok(Some(PathBuf::from(std::ffi::OsString::from_wide(
                &path[..length],
            ))))
        };
        CoTaskMemFree(chosen.cast());
        CoUninitialize();
        result
    }
}

pub fn move_file(source: &Path, destination: &Path, replace: bool) -> io::Result<()> {
    let source = wide(source);
    let destination = wide(destination);
    let flags = if replace {
        MOVEFILE_REPLACE_EXISTING
    } else {
        0
    };
    // Both strings are nul-terminated and remain alive for the call.
    check(unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), flags) })
}

fn check(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

struct Handle(HANDLE);

impl Handle {
    fn new(raw: HANDLE) -> io::Result<Self> {
        if raw.is_null() || raw == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(raw))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

pub struct Job(Handle);

impl Job {
    pub fn new() -> io::Result<Self> {
        // A private job closes the whole process tree on cancel or on app exit.
        unsafe {
            let job = Handle::new(CreateJobObjectW(null(), null()))?;
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            check(SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            ))?;
            Ok(Self(job))
        }
    }

    pub fn start(&self, child: &Child) -> io::Result<()> {
        // Command creates the process suspended. Its initial thread cannot start
        // another process until it is assigned to our job and resumed below.
        unsafe {
            check(AssignProcessToJobObject(self.0.0, child.as_raw_handle()))?;
            let snapshot = Handle::new(CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0))?;
            let mut entry: THREADENTRY32 = zeroed();
            entry.dwSize = size_of::<THREADENTRY32>() as u32;
            check(Thread32First(snapshot.0, &mut entry))?;
            loop {
                if entry.th32OwnerProcessID == child.id() {
                    let thread =
                        Handle::new(OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID))?;
                    if ResumeThread(thread.0) == u32::MAX {
                        return Err(io::Error::last_os_error());
                    }
                    return Ok(());
                }
                entry.dwSize = size_of::<THREADENTRY32>() as u32;
                if Thread32Next(snapshot.0, &mut entry) == 0 {
                    return Err(io::Error::other(tr(
                        "Le thread du composant est introuvable.",
                        "Component thread not found.",
                        "No se encuentra el hilo del componente.",
                        "找不到组件线程。",
                    )));
                }
            }
        }
    }

    pub fn stop(&self) -> io::Result<()> {
        check(unsafe { TerminateJobObject(self.0.0, 1) })
    }

    pub fn wait_for_exit(&self) {
        let until = Instant::now() + Duration::from_secs(3);
        unsafe {
            let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = zeroed();
            while Instant::now() < until
                && QueryInformationJobObject(
                    self.0.0,
                    JobObjectBasicAccountingInformation,
                    (&mut info as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                    size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                    null_mut(),
                ) != 0
                && info.ActiveProcesses > 0
            {
                std::thread::sleep(Duration::from_millis(25));
            }
        }
    }
}

struct HttpHandle(*mut c_void);

impl HttpHandle {
    fn new(raw: *mut c_void) -> io::Result<Self> {
        if raw.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(raw))
        }
    }
}

impl Drop for HttpHandle {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

pub fn system_folder() -> PathBuf {
    let mut buf = [0u16; MAX_PATH as usize];
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemDirectoryW(buf: *mut u16, len: u32) -> u32;
    }
    // SAFETY: the length is the number of writable UTF-16 code units.
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    assert!(len > 0 && len < buf.len());
    PathBuf::from(std::ffi::OsString::from_wide(&buf[..len]))
}
pub fn trusted_signature(path: &Path) -> io::Result<()> {
    use windows_sys::Win32::Security::WinTrust::*;
    let path = wide(path);
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: path.as_ptr(),
        ..Default::default()
    };
    let mut trust = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: path, file and trust live for the duration of this synchronous call.
    if unsafe {
        WinVerifyTrust(
            INVALID_HANDLE_VALUE,
            &mut action,
            (&mut trust as *mut WINTRUST_DATA).cast(),
        )
    } != 0
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(())
}

pub fn free_space(path: &Path) -> io::Result<u64> {
    let dir = wide(path);
    let mut available = 0;
    // SAFETY: NUL terminated directory, valid storage for the returned count.
    unsafe {
        check(
            windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
                dir.as_ptr(),
                &mut available,
                null_mut(),
                null_mut(),
            ),
        )?;
    }
    Ok(available)
}

fn next_asset(current: &str, location: &str) -> io::Result<(String, String)> {
    let err = || io::Error::other("HTTPS redirect");
    if current != "github.com"
        || !location.starts_with("https://release-assets.githubusercontent.com/")
        || location.chars().any(|c| c == '\\' || c.is_control())
    {
        return Err(err());
    }
    let parsed = url::Url::parse(location).map_err(|_| err())?;
    if parsed.host_str() != Some("release-assets.githubusercontent.com")
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
        || parsed.fragment().is_some()
    {
        return Err(err());
    }
    Ok((
        "release-assets.githubusercontent.com".into(),
        parsed[url::Position::BeforePath..].to_string(),
    ))
}

pub fn https_get(
    host: &str,
    path: &str,
    allow_redirects: bool,
    max_bytes: usize,
    cancelled: &AtomicBool,
    writer: &mut impl Write,
) -> io::Result<()> {
    if cancelled.load(Ordering::Relaxed) {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let agent = wide(concat!("TelechargeurYouTube/", env!("CARGO_PKG_VERSION")));
    let hostname = host;
    let host = wide(host);
    let path = wide(path);
    let get = wide("GET");
    // Every native request is HTTPS with Windows certificate validation. Redirects
    // are limited to HTTPS for the official GitHub release assets.
    unsafe {
        let session = HttpHandle::new(WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        check(WinHttpSetTimeouts(session.0, 5000, 5000, 5000, 5000))?;
        let connection = HttpHandle::new(WinHttpConnect(session.0, host.as_ptr(), 443, 0))?;
        let request = HttpHandle::new(WinHttpOpenRequest(
            connection.0,
            get.as_ptr(),
            path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let redirect = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        let disabled = WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION;
        for (option, value) in [
            (WINHTTP_OPTION_REDIRECT_POLICY, redirect),
            (WINHTTP_OPTION_DISABLE_FEATURE, disabled),
        ] {
            check(WinHttpSetOption(
                request.0,
                option,
                (&value as *const u32).cast(),
                size_of::<u32>() as u32,
            ))?;
        }
        check(WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0))?;
        check(WinHttpReceiveResponse(request.0, null_mut()))?;
        let mut status = 0u32;
        let mut length = size_of::<u32>() as u32;
        check(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut length,
            null_mut(),
        ))?;
        if allow_redirects && matches!(status, 301 | 302 | 303 | 307 | 308) {
            let mut location = vec![0u16; 8192];
            let mut size = (location.len() * 2) as u32;
            check(WinHttpQueryHeaders(
                request.0,
                WINHTTP_QUERY_LOCATION,
                null(),
                location.as_mut_ptr().cast(),
                &mut size,
                null_mut(),
            ))?;
            let link = String::from_utf16(&location[..size as usize / 2])
                .map_err(|_| io::ErrorKind::InvalidData)?;
            let (cdn, resource) = next_asset(hostname, &link)?;
            return https_get(&cdn, &resource, false, max_bytes, cancelled, writer);
        }
        if status != 200 {
            if status == 404 || status == 410 {
                return Err(io::ErrorKind::NotFound.into());
            }

            return Err(io::Error::other(match Language::current() {
                Language::French => format!("Le serveur a répondu HTTP {status}."),
                Language::English => format!("The server returned HTTP {status}."),
                Language::Spanish => format!("El servidor devolvió HTTP {status}."),
                Language::SimplifiedChinese => format!("服务器返回 HTTP {status}。"),
            }));
        }
        let mut bytes = 0usize;
        let mut buffer = [0u8; 32768];
        loop {
            if cancelled.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let mut read = 0u32;
            check(WinHttpReadData(
                request.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
            ))?;
            if read == 0 {
                return Ok(());
            }
            bytes += read as usize;
            if bytes > max_bytes {
                return Err(io::Error::other(tr(
                    "La réponse dépasse la taille autorisée.",
                    "The response exceeded the size limit.",
                    "La respuesta supera el tamaño permitido.",
                    "响应超出大小限制。",
                )));
            }
            writer.write_all(&buffer[..read as usize])?;
        }
    }
}

#[test]
fn rejects_cross_origin_or_downgrade_redirects() {
    for url in [
        "http://release-assets.githubusercontent.com/a",
        "https://release-assets.githubusercontent.com.evil.test/a",
        "https://evil.test/a",
        "https://release-assets.githubusercontent.com@evil.test/a",
        "https://github.com/download",
    ] {
        assert!(next_asset("github.com", url).is_err());
    }
    let url = "https://release-assets.githubusercontent.com/sample?x=3";
    assert!(next_asset("github.com", url).is_ok());
    assert!(next_asset("release-assets.githubusercontent.com", url).is_err());
}
