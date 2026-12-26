<img src="public/openport.png" width="72" alt="OpenPort">

# OpenPort

**Every port. Every process. One dashboard.**

[![Windows CI](https://github.com/DevzShaman/OpenPort/actions/workflows/windows.yml/badge.svg)](https://github.com/DevzShaman/OpenPort/actions/workflows/windows.yml)
[![Stars](https://img.shields.io/github/stars/DevzShaman/OpenPort)](https://github.com/DevzShaman/OpenPort/stargazers)
[![Forks](https://img.shields.io/github/forks/DevzShaman/OpenPort)](https://github.com/DevzShaman/OpenPort/forks)
[![License](https://img.shields.io/badge/license-Noncommercial_only-70491f)](LICENSE)
[![Release](https://img.shields.io/github/v/release/DevzShaman/OpenPort?include_prereleases)](https://github.com/DevzShaman/OpenPort/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/DevzShaman/OpenPort/total)](https://github.com/DevzShaman/OpenPort/releases)

Downloads count release files across all versions, including repeat downloads and checksums.

Windows 10/11 x64 · **Noncommercial use only. No resale.** [Website](https://devzshaman.github.io/OpenPort/) · [Release status](https://github.com/DevzShaman/OpenPort/releases) · [Roadmap](ROADMAP.md)

![OpenPort inspecting a controlled Node server](site/ports.png)

[Overview](site/overview.png) · [Processes](site/processes.png) · [Settings](site/settings.png) · [Watch the live demonstration](site/demo.gif)

[**Download Windows setup · v0.2.0**](https://github.com/DevzShaman/OpenPort/releases/download/v0.2.0/OpenPort-Setup-x64.exe) · [MSI](https://github.com/DevzShaman/OpenPort/releases/download/v0.2.0/OpenPort-x64.msi) · [Portable ZIP with CLI](https://github.com/DevzShaman/OpenPort/releases/download/v0.2.0/OpenPort-Portable-x64.zip) · [Checksums](https://github.com/DevzShaman/OpenPort/releases/download/v0.2.0/SHA256SUMS.txt)

Unsigned Windows packages. Read the [installation guide](docs/installation.md) and [troubleshooting notes](docs/troubleshooting.md). The NSIS upgrade from 0.1.0-preview.1 is tested on a Windows runner.

## License

From 0.2.0, OpenPort is source-available under the [PolyForm Noncommercial License 1.0.0](LICENSE). Noncommercial use only. Commercial use and resale require separate permission. Preserve the [required notice](NOTICE) and license when redistributing. The [original MIT terms](LICENSE-MIT-legacy.txt) remain in effect for the earlier preview.

## Process controls

Open **Ports**. For an eligible project runtime, choose **Pause** on Windows 11 to suspend its process, including every port it owns. Ports remain occupied. Choose **Continue** or quit OpenPort to release the suspension. **End** requests force termination with a native confirmation. Prefer your terminal for graceful shutdown. The header Pause feed button only stops dashboard refresh.

![Checking a port and viewing processes](site/demo.gif)

## Quick start

Open **Ports** and enter the port your server needs. Check TCP to probe alternatives. A successful bind is a point-in-time result and never reserves the port. Select an endpoint to inspect the executable, parent chain, children, working set and uptime. Treat project and editor matches as hints. A duplicate means different PIDs and ports with matching inferred project and runtime.

## Building

Install Git, Node.js 22.12+, stable Rust for MSVC, Visual Studio C++ Build Tools with the Windows SDK, and WebView2. In PowerShell run

```powershell
git clone https://github.com/DevzShaman/OpenPort.git
cd OpenPort
npm ci
npm run tauri dev
```

For validation run `npm run build`, then `cargo test --manifest-path src-tauri/Cargo.toml`. To produce unsigned Windows packages run `npm run tauri build`. Review the source and publisher before installing. SmartScreen may warn about unsigned builds. Keep Windows security enabled.

## Privacy and troubleshooting

The Rust backend reads local socket and process metadata. The React dashboard receives argument counts, never complete argument lists. SQLite keeps timestamped endpoint changes. Set retention to zero and refresh to clear them. Manual update checks query GitHub. No telemetry or accounts.

**Missing data?** Windows can restrict process details. Verify the endpoint with Get-NetTCPConnection or Get-NetUDPEndpoint. Check the protocol, clear filters and resume monitoring. Report mismatches with OS build and redacted reproduction steps.

**Does it close servers?** Only selected project runtimes qualify for force stop. A Windows dialog requires explicit approval. Unsaved work can be lost. Use your terminal for graceful shutdown first.

## CLI and MCP

Build the CLI using the [integration guide](docs/MCP.md). Run `openport-cli list`, `openport-cli inspect 3000`, `openport-cli find-free`, `openport-cli projects`, `openport-cli duplicates`, `openport-cli doctor` or `openport-cli stop 3000`.

See [architecture](ARCHITECTURE.md), [security](SECURITY.md) and [contributing](CONTRIBUTING.md).
