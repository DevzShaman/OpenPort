# OpenPort 0.2.0 for Windows x64

New in 0.2.0 — warm light theme, updated icon, a Ports workspace with range and project filters, and Pause / Continue / End for eligible servers. Process suspension needs Windows 11. Paused processes keep their ports. The Pause feed control affects monitoring only.

Noncommercial use only. Commercial use and resale require separate permission under the [new license](https://github.com/DevzShaman/OpenPort/blob/main/LICENSE). Older MIT versions retain their original terms.

Inspect listening TCP ports, UDP endpoints, process ancestry and development projects. Filter by port or process, check alternative TCP ports and review recent changes in SQLite. The tray menu can pause and resume monitoring.

## Install

- **OpenPort-Setup-x64.exe** is the recommended per-user installer.
- **OpenPort-x64.msi** is the alternative Windows Installer package.
- **OpenPort-Portable-x64.zip** includes the desktop app and openport-cli.exe. Extract both before use. WebView2 is required. The portable app still stores preferences and history in the Windows user profile.
- Compare the output of Get-FileHash with SHA256SUMS.txt before installing. The packages are unsigned. Windows SmartScreen may warn. Keep Windows security enabled.

Targets Windows 10 and 11 x64. Windows runner validation covers installation, launch, and uninstallation. The Windows workflow tests upgrading the 0.1.0 preview with NSIS and compares the result to a clean installation. Close the app before replacing portable files or installing a newer version. Avoid mixing installation formats.

## Safety and limitations

Only selected runtimes with a detected project can request force termination. Confirm the executable, PID and ports in the native dialog. Unsaved work may be lost. Prefer graceful shutdown in your terminal. Do not rely on process attribution as proof of origin. Some TCP states may appear as unknown. CLI and MCP are included in the portable archive. Review the [MCP guide](https://github.com/DevzShaman/OpenPort/blob/main/docs/MCP.md) before sharing local metadata with an agent.

This is an early 0.x release. Bulk stop, automatic cleanup, custom process exemptions and signed automatic updates are unavailable. Framework identification is heuristic. Please report issues with private details removed.
