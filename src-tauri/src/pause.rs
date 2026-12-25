// Keep a process state-change handle alive for each pause. Windows releases
// the suspension when the final handle closes, including after a crash.
use std::collections::HashMap;
use std::ffi::c_void;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::Mutex;
type H = *mut c_void;
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> H;
    fn GetProcAddress(module: H, name: *const u8) -> H;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> H;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
}
type Create = unsafe extern "system" fn(*mut H, u32, H, H, u64) -> i32;
type Change = unsafe extern "system" fn(H, H, u32, H, usize, u64) -> i32;
fn api() -> Result<(Create, Change), String> {
    unsafe {
        let lib = GetModuleHandleW("ntdll.dll\0".encode_utf16().collect::<Vec<_>>().as_ptr());
        if lib.is_null() {
            return Err("Windows process controls unavailable".into());
        }
        let a = GetProcAddress(lib, c"NtCreateProcessStateChange".as_ptr().cast());
        let b = GetProcAddress(lib, c"NtChangeProcessState".as_ptr().cast());
        if a.is_null() || b.is_null() {
            return Err("Safe pause requires Windows 11".into());
        }
        Ok((
            std::mem::transmute::<H, Create>(a),
            std::mem::transmute::<H, Change>(b),
        ))
    }
}
#[derive(Default)]
pub struct Pauses(Mutex<HashMap<(u32, String), (OwnedHandle, OwnedHandle)>>);
impl Pauses {
    pub fn list(&self) -> Vec<(u32, String)> {
        let mut list = self.0.lock().unwrap_or_else(|e| e.into_inner());
        list.retain(|_, (process, _)| unsafe {
            WaitForSingleObject(process.as_raw_handle(), 0) == 258
        });
        list.keys().cloned().collect()
    }
}
pub fn available() -> bool {
    api().is_ok()
}
fn suspend(process: OwnedHandle) -> Result<(OwnedHandle, OwnedHandle), String> {
    let (create, change) = api()?;
    let mut raw = std::ptr::null_mut();
    unsafe {
        if create(
            &mut raw,
            1,
            std::ptr::null_mut(),
            process.as_raw_handle(),
            0,
        ) < 0
            || raw.is_null()
        {
            return Err("Windows refused the pause handle".into());
        }
        let guard = OwnedHandle::from_raw_handle(raw);
        if change(raw, process.as_raw_handle(), 0, std::ptr::null_mut(), 0, 0) < 0 {
            return Err("Windows refused to pause this process".into());
        }
        Ok((process, guard))
    }
}
#[tauri::command]
pub fn control(
    pauses: tauri::State<Pauses>,
    pid: u32,
    port: u16,
    token: String,
    resume: bool,
) -> Result<(), String> {
    let key = (pid, token.clone());
    if resume {
        let mut held = pauses.0.lock().map_err(|_| "Pause state unavailable")?;
        let (process, guard) = held.get(&key).ok_or("No pause owned by this session")?;
        let (_, change) = api()?;
        if unsafe {
            change(
                guard.as_raw_handle(),
                process.as_raw_handle(),
                1,
                std::ptr::null_mut(),
                0,
                0,
            )
        } < 0
        {
            return Err("Windows could not resume this process".into());
        }
        held.remove(&key);
        return Ok(());
    }
    if pid <= 4 || pid == std::process::id() {
        return Err("Protected process".into());
    }
    let raw = unsafe { OpenProcess(0x101a00, 0, pid) };
    if raw.is_null() {
        return Err("No permission to pause".into());
    }
    let h = unsafe { OwnedHandle::from_raw_handle(raw) };
    crate::safety::confirm(&h, pid, port, &token, true)?;
    let mut held = pauses.0.lock().map_err(|_| "Pause state unavailable")?;
    if held.contains_key(&key) {
        return Err("Already paused".into());
    }
    held.insert(key, suspend(h)?);
    Ok(())
}
#[test]
fn pause_guard() {
    if !available() {
        return;
    }
    let mut child = std::process::Command::new("cmd.exe")
        .args(["/d", "/c", "pause"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let raw = unsafe { OpenProcess(0x101a00, 0, child.id()) };
    assert!(!raw.is_null());
    let pair = suspend(unsafe { OwnedHandle::from_raw_handle(raw) }).unwrap();
    drop(child.stdin.take());
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert!(child.try_wait().unwrap().is_none());
    drop(pair);
    for _ in 0..50 {
        if child.try_wait().unwrap().is_some() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
    panic!("Guard did not release child")
}
