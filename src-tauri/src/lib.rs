mod monitor;
mod pause;
mod safety;
#[tauri::command]
fn force_stop(pid: u32, port: u16, token: String) -> Result<String, String> {
    safety::request(pid, port, &token)
}
use serde_json::{Value, json};
use std::sync::Mutex;
use sysinfo::System;
use tauri::{Emitter, Manager};
#[tauri::command]
fn scan(
    app: tauri::AppHandle,
    state: tauri::State<Mutex<(System, Vec<String>)>>,
    days: u32,
    pauses: tauri::State<pause::Pauses>,
) -> Result<Value, String> {
    let mut s = state.lock().map_err(|_| "Monitor unavailable")?;
    let rows = monitor::scan(&mut s.0)?;
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let current: Vec<_> = rows
        .iter()
        .map(|r| {
            format!(
                "{} {}:{} PID {} start {} {}",
                r["protocol"],
                r["address"],
                r["port"],
                r["pid"],
                r["started"],
                if r["duplicate"] == true {
                    "possible duplicate"
                } else {
                    ""
                }
            )
        })
        .collect();
    let events=(||->rusqlite::Result<Vec<String>>{
 let db=rusqlite::Connection::open(dir.join("history.db"))?;
 db.execute_batch("CREATE TABLE IF NOT EXISTS events(t INTEGER DEFAULT (unixepoch()),message TEXT)")?;
 db.execute("DELETE FROM events WHERE t <= unixepoch()-?*86400",[days.min(365)])?;
 if days>0{for (label,a,b) in [("Detected",&current,&s.1),("Closed",&s.1,&current)]{
 for row in a.iter().filter(|r|!b.contains(r)){db.execute("INSERT INTO events(message) VALUES (?)",[format!("{label} {row}")])?;}
 }}
 let mut stmt=db.prepare("SELECT datetime(t,'unixepoch','localtime') || '  ' || message FROM events ORDER BY rowid DESC LIMIT 500")?;
 stmt.query_map([],|r|r.get(0))?.collect()
 })().map_err(|e|e.to_string())?;
    s.1 = current;
    if let Some(t) = app.tray_by_id("main") {
        let _ = t.set_tooltip(Some(format!("OpenPort • {} endpoints", rows.len())));
    }
    Ok(json!({"rows":rows,"events":events,"held":pauses.list(),"canPause":pause::available()}))
}
#[tauri::command]
fn free(start: u16) -> Result<Vec<u16>, String> {
    monitor::free(start)
}
pub fn run() {
    tauri::Builder::default()
        .manage(pause::Pauses::default())
        .manage(Mutex::new((
            System::new().expect("Windows process access"),
            Vec::<String>::new(),
        )))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .setup(|app| {
            let menu = tauri::menu::MenuBuilder::new(app)
                .text("open", "Open dashboard")
                .text("pause", "Pause / resume")
                .text("update", "Check for updates")
                .text("quit", "Quit")
                .build()?;
            tauri::tray::TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("OpenPort")
                .on_menu_event(|a, e| {
                    let Some(w) = a.get_webview_window("main") else {
                        return;
                    };
                    match e.id.as_ref() {
                        "quit" => a.exit(0),
                        "pause" => {
                            let _ = w.emit("toggle", ());
                        }
                        id => {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                            if id == "update" {
                                let _ = w.emit("update", ());
                            }
                        }
                    }
                })
                .build(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            scan,
            free,
            force_stop,
            pause::control
        ])
        .run(tauri::generate_context!())
        .expect("OpenPort startup failed");
}
