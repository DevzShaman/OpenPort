# Windows 10 and 11 x64

[Download setup](https://github.com/DevzShaman/OpenPort/releases/download/v0.1.0-preview.1/OpenPort-Setup-x64.exe) or choose the [MSI](https://github.com/DevzShaman/OpenPort/releases/download/v0.1.0-preview.1/OpenPort-x64.msi). Verify the file first with Get-FileHash and [SHA256SUMS.txt](https://github.com/DevzShaman/OpenPort/releases/download/v0.1.0-preview.1/SHA256SUMS.txt). These builds are unsigned, so SmartScreen may warn. Leave Windows protections enabled.

Run one installer and launch OpenPort from Start. Quit through the tray before changing versions. Remove it through Settings → Apps → Installed apps. Cross-version upgrades are unverified. Avoid installing both formats side by side.

For CLI and MCP, extract the [portable archive](https://github.com/DevzShaman/OpenPort/releases/download/v0.1.0-preview.1/OpenPort-Portable-x64.zip) to a writable folder and launch openport.exe or openport-cli.exe. WebView2 must be available. Settings and history still use the Windows profile. See [MCP configuration](MCP.md).
