# Troubleshooting

- For a blank window, check that the Microsoft Edge WebView2 Runtime is installed. Quit via the tray and relaunch.
- If ports appear missing, resume monitoring, clear search and protocol filters, and compare with Get-NetTCPConnection or Get-NetUDPEndpoint. Unknown TCP states can indicate a local binding with no confirmed listener.
- A force-stop request needs a supported runtime, a detected project and matching live process identity. Stop the server from its own terminal if ineligible. Never run elevated to bypass a safety check.
- Preview releases do not appear in the stable update feed. Visit [Releases](https://github.com/DevzShaman/OpenPort/releases).
- When reporting a problem, include the Windows version and a minimal reproduction. Remove paths, usernames and unrelated processes.
