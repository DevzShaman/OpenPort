# Local MCP

Build with `cargo build --release --manifest-path src-tauri/Cargo.toml --bin openport-cli`. Substitute the absolute executable location in the examples. The server reads newline-delimited JSON-RPC over stdio. It does not listen on a port. A connected client can see local paths, process names and ports. Use a trusted client and review its own data sharing settings.

## Codex (config.toml)

```toml
[mcp_servers.openport]
command = 'D:\Github\OpenPort\src-tauri\target\release\openport-cli.exe'
args = ["mcp"]
```

## Claude Code (.mcp.json)

```json
{"mcpServers":{"openport":{"command":"D:/Github/OpenPort/src-tauri/target/release/openport-cli.exe","args":["mcp"]}}}
```

## OpenCode (opencode.json)

```json
{"mcp":{"openport":{"type":"local","command":["D:/Github/OpenPort/src-tauri/target/release/openport-cli.exe","mcp"]}}}
```

Call list_ports, inspect_port (port), find_free_port (optional start), list_projects, get_process_tree (endpoint PID), find_duplicates or get_system_usage. request_stop_process (port) requires a unique eligible project endpoint and explicit confirmation in a native Windows dialog. It force-stops the process and can lose unsaved work.

