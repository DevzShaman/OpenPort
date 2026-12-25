use serde_json::Value;
use std::ffi::c_void;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
type Handle = *mut c_void;
#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn GetProcessTimes(
        h: Handle,
        start: *mut u64,
        end: *mut u64,
        kernel: *mut u64,
        user: *mut u64,
    ) -> i32;
    fn IsProcessCritical(h: Handle, critical: *mut i32) -> i32;
    fn TerminateProcess(h: Handle, exit: u32) -> i32;
    fn QueryFullProcessImageNameW(h: Handle, flags: u32, path: *mut u16, size: *mut u32) -> i32;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(parent: Handle, text: *const u16, title: *const u16, style: u32) -> i32;
}
fn open(pid: u32, terminate: bool) -> Option<OwnedHandle> {
    if pid <= 4 || pid == std::process::id() {
        return None;
    }
    unsafe {
        let h = OpenProcess(0x1000 | u32::from(terminate), 0, pid);
        if h.is_null() {
            None
        } else {
            Some(OwnedHandle::from_raw_handle(h))
        }
    }
}
fn stamp(h: &OwnedHandle) -> Option<String> {
    let (mut a, mut b, mut c, mut d) = (0, 0, 0, 0);
    (unsafe { GetProcessTimes(h.as_raw_handle(), &mut a, &mut b, &mut c, &mut d) } != 0 && a > 0)
        .then(|| a.to_string())
}
pub fn identity(pid: u32) -> Option<String> {
    stamp(&open(pid, false)?)
}
fn eligible(name: &str) -> bool {
    matches!(
        name,
        "node.exe" | "python.exe" | "python3.exe" | "deno.exe" | "bun.exe"
    )
}
fn validate(h: &OwnedHandle, expected: &str) -> Result<String, String> {
    if stamp(h).as_deref() != Some(expected) {
        return Err("Process identity changed".into());
    }
    let mut critical = 1;
    let mut buf = vec![0u16; 32768];
    let mut len = buf.len() as u32;
    unsafe {
        if IsProcessCritical(h.as_raw_handle(), &mut critical) == 0
            || critical != 0
            || QueryFullProcessImageNameW(h.as_raw_handle(), 0, buf.as_mut_ptr(), &mut len) == 0
        {
            return Err("Protected or inaccessible process".into());
        }
    }
    let path = String::from_utf16_lossy(&buf[..len as usize]);
    let lower = path.to_lowercase();
    if lower.contains("\\windows\\")
        || lower.contains("openport")
        || !eligible(lower.rsplit('\\').next().unwrap_or_default())
    {
        return Err("Protected executable".into());
    }
    Ok(path)
}
pub fn request(pid: u32, port: u16, token: &str) -> Result<String, String> {
    let h = open(pid, true).ok_or("Protected or inaccessible process")?;
    confirm(&h, pid, port, token, false)?;
    if unsafe { TerminateProcess(h.as_raw_handle(), 1) } == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(format!("Force stop requested for PID {pid}"))
}
pub fn confirm(
    h: &OwnedHandle,
    pid: u32,
    port: u16,
    token: &str,
    pause: bool,
) -> Result<(), String> {
    let path = validate(h, token)?;
    let rows = crate::monitor::scan(&mut sysinfo::System::new().map_err(|e| e.to_string())?)?;
    let row = rows
        .iter()
        .find(|r| {
            r["pid"] == pid && r["port"] == port && r["token"] == token && r["project"].is_string()
        })
        .ok_or("No matching project endpoint")?;
    if row["tree"].as_array().is_none_or(|a| {
        a.iter()
            .any(|p| p[1].as_str().unwrap_or("").contains("openport"))
    }) {
        return Err("Protected process tree".into());
    }
    let ports: Vec<&Value> = rows
        .iter()
        .filter(|r| r["pid"] == pid)
        .map(|r| &r["port"])
        .collect();
    let msg = if pause {
        format!(
            "Pause PID {pid}?\n{path}\nPorts: {ports:?}\n\nAll threads will pause. Ports remain occupied and clients may time out. Resume here or quit OpenPort to release this pause.\0"
        )
    } else {
        format!(
            "Force stop PID {pid}?\n{path}\nProject: {}\nPorts: {ports:?}\n\nAll work in this process ends immediately. Unsaved data may be lost. Children may continue. This cannot be undone.\0",
            row["project"]
        )
    };
    let text: Vec<_> = msg.encode_utf16().collect();
    let title: Vec<_> = (if pause {
        "OpenPort • Confirm pause\0"
    } else {
        "OpenPort • Confirm force stop\0"
    })
    .encode_utf16()
    .collect();
    if unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), 0x134) } != 6 {
        return Err("Cancelled".into());
    }
    validate(h, token)?;
    Ok(())
}
#[test]
fn protection() {
    assert!(open(4, true).is_none());
    assert!(open(std::process::id(), true).is_none());
    assert!(!eligible("wininit.exe"));
    assert!(!eligible("openport.exe"));
    assert!(eligible("node.exe"));
}
#[test]
fn stale_identity() {
    let mut child = std::process::Command::new("cmd.exe")
        .args(["/d", "/c", "pause"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let h = open(child.id(), false).unwrap();
    assert!(validate(&h, "0").is_err());
    drop(child.stdin.take());
    child.wait().unwrap();
}
