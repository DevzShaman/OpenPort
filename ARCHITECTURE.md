# Architecture

The Tauri webview uses React and Zustand. A Rust mutex owns the sysinfo process cache and previous snapshot. netstat2 queries IP Helper tables. Each row combines the endpoint with the owner and up to 16 ancestors. SQLite stores changes and enforces retention at refresh. The free-port command attempts short-lived TCP binds. Tray events reach only the main window.
