# OpenPort 0.1.0 preview for Windows x64

Inspect listening TCP ports, UDP endpoints, process ancestry and development projects. Filter by port or process, check alternative TCP ports and review recent changes in SQLite. The tray menu can pause and resume monitoring.

## Install

- **OpenPort-Setup-x64.exe** is the recommended per-user installer.
- **OpenPort-x64.msi** is the alternative Windows Installer package.
- **OpenPort-Portable-x64.zip** includes the desktop app and openport-cli.exe. Extract both before use. WebView2 is required. The portable app still stores preferences and history in the Windows user profile.
- Compare the output of Get-FileHash with SHA256SUMS.txt before installing. The packages are unsigned. Windows SmartScreen may warn. Keep Windows security enabled.

Targets Windows 10 and 11 x64. Windows runner validation covers installation, launch, and uninstallation. This preview has no previous released upgrade path. Close the app before replacing portable files or installing a newer version. Avoid mixing installation formats.

## Safety and limitations

Only selected runtimes with a detected project can request force termination. Confirm the executable, PID and ports in the native dialog. Unsaved work may be lost. Prefer graceful shutdown in your terminal. Do not rely on process attribution as proof of origin. Some TCP states may appear as unknown. CLI and MCP are included in the portable archive. Review the [MCP guide](https://github.com/DevzShaman/OpenPort/blob/main/docs/MCP.md) before sharing local metadata with an agent.

This is an early preview. No bulk stop, automated cleanup, configurable process exemptions, signed automatic updates, guaranteed framework identification or validated cross-version upgrade. Use the release page for preview updates. Please report issues with private details removed.
