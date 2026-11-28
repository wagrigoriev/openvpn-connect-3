<h1 align="center">Openvpn Connect 3 - VPN Tunnel Client on Windows 10/11</h1>

<p align="center"><i>Openvpn Connect 3 is a Windows VPN client that connects to remote OpenVPN servers, imports .ovpn profiles, and switches between saved tunnels. This page covers configuration paths, protocol behavior, CLI options, shortcuts, and fixes for admins and frequent travelers.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-8957e5?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Openvpn Connect 3 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://wagrigoriev.github.io/openvpn-connect-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#protocol-comparison">Protocol Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

### What It Does
Openvpn Connect 3 establishes an encrypted tunnel from a Windows host to a remote OpenVPN access server or community server. It reads imported `.ovpn` profiles, negotiates the tunnel with the server, and routes traffic through the assigned virtual adapter. The client also surfaces connection state in the tray so users can confirm whether the tunnel is active before accessing private resources.

### Who It Is For
The client targets remote workers reaching internal file shares, admins who manage multiple site-to-site credentials, and travelers on untrusted Wi-Fi who need a managed exit node. It assumes the user has a valid profile or a server-issued username and certificate, and is comfortable with per-tunnel settings.

### What Ships in the Build
The installer bundles the Connect GUI, the OpenVPN data channel driver (DCO), the `openvpnserv` Windows service, and a helper CLI (`ovpncli`). Imported profiles live in the user profile, and the service runs in the background so tunnels survive a GUI restart.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 1809 (x64) | Windows 11 23H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz with AES-NI |
| RAM | 2 GB | 4 GB or more |
| Display | 1024 x 768 | 1920 x 1080, per-monitor DPI |
| Storage | 250 MB free | 500 MB free for profile and log cache |
| Network | Any IPv4-capable adapter | Wired or 5 GHz Wi-Fi with stable MTU 1500 |

## Key Features

* **Profile Import** , loads `.ovpn`, `.conf`, and bundled `.zip` profiles from the file picker or drag and drop.
* **Tunnel Switching** , moves between saved profiles in one click without re-entering credentials when tokens are cached.
* **Per-App Split Routing** , sends only chosen subnets through the tunnel while keeping local LAN traffic direct.
* **Kill Switch** , blocks outbound traffic on the physical adapter if the tunnel drops unexpectedly.
* **DCO Data Channel** , offloads encryption to the kernel driver to reduce CPU load on high-throughput links.
* **Tray Status Indicator** , shows connection state, assigned IP, and current throughput in the notification area.
* **Profile Lockdown** , prevents edits to server-pushed settings when a profile is marked read-only by policy.
* **Log Export** , writes session and driver logs to a dated folder for support handoff.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\OpenVPN Connect\profiles\` | Imported `.ovpn` profiles and per-profile metadata |
| `%APPDATA%\OpenVPN Connect\settings.json` | GUI preferences: tray behavior, auto-connect, update channel |
| `%APPDATA%\OpenVPN Connect\logs\` | Session logs, driver diagnostics, and connection traces |
| `%PROGRAMDATA%\OpenVPN Connect\config\` | Machine-wide defaults applied before user settings |
| `%PROGRAMDATA%\OpenVPN Connect\service.conf` | Service-level options for `openvpnserv` (allowed routes, DCO toggle) |
| `%LOCALAPPDATA%\OpenVPN Connect\cache\` | Auth tokens and CRL cache, encrypted with DPAPI |

| Setting | Default | Notes |
| --- | --- | --- |
| Auto-connect on launch | Off | Reconnects the last active profile at GUI start |
| Launch at Windows sign-in | Off | Registers the client in `Run`; requires service running |
| Kill switch | Off | Drops physical adapter traffic when tunnel state is lost |
| Update channel | Stable | Options: Stable, Beta; Beta ships DCO previews |
| Log level | Info | Levels: Error, Warn, Info, Debug; Debug enlarges log files |
| Protocol preference | Adaptive | Tries UDP, falls back to TCP 443 when UDP is blocked |
| Tray close action | Minimize to tray | Toggle to Exit or Prompt for full close |

## Protocol Comparison

| Protocol | Default Port | Typical Throughput | CPU Load (DCO) | When to Pick |
| --- | --- | --- | --- | --- |
| UDP (DCO enabled) | 1194 | 800 to 1200 Mbps | Low, 8 to 12% | Default for stable wired links |
| UDP (userspace) | 1194 | 300 to 500 Mbps | Medium, 25 to 35% | DCO driver unavailable or blocked |
| TCP 443 | 443 | 150 to 250 Mbps | Medium, 30 to 40% | Restrictive networks or captive portals |
| TCP 443 with `tls-crypt` | 443 | 150 to 250 Mbps | Medium, 30 to 40% | Hostile Wi-Fi where obfuscation helps |
| UDP with `tun-mtu 1400` | 1194 | 700 to 1000 Mbps | Low, 8 to 12% | Links with MTU clamping or PPPoE |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Show or hide the main window | `Ctrl` + `Alt` + `O` |
| Open profile import dialog | `Ctrl` + `O` |
| Connect the selected profile | `Ctrl` + `Enter` |
| Disconnect the active tunnel | `Ctrl` + `Shift` + `D` |
| Cycle to the next saved profile | `Ctrl` + `Tab` |
| Cycle to the previous saved profile | `Ctrl` + `Shift` + `Tab` |
| Copy the active tunnel's assigned IP | `Ctrl` + `Shift` + `C` |
| Copy the current log tail to clipboard | `Ctrl` + `L` |
| Open Settings | `Ctrl` + `,` |
| Exit the client fully | `Ctrl` + `Q` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--connect` | `<profile-name>` | Connects the named profile without opening the GUI |
| `--disconnect` | none | Tears down the active tunnel and stops route injection |
| `--config` | `<path>` | Points the client at an alternate profile directory |
| `--service` | `start` / `stop` / `status` | Controls the `openvpnserv` Windows service |
| `--import` | `<file.ovpn>` | Imports a profile silently and registers it in the GUI |
| `--log-level` | `info` / `debug` | Overrides the persisted log level for this run |
| `--no-gui` | none | Runs headless; intended for scheduled tasks |
| `--version` | none | Prints build number, DCO version, and service state |

```
ovpncli.exe --connect "Corp-Site-A" --config "C:\Users\me\VPN\profiles" --log-level debug
```

| Exit Code | Meaning |
| --- | --- |
| 0 | Command completed successfully (connected or disconnected) |
| 1 | Generic failure; see `%APPDATA%\OpenVPN Connect\logs\` |
| 2 | Profile not found or rejected by policy |
| 3 | Authentication failed or certificate expired |
| 4 | Tunnel failed to establish within timeout |

## Troubleshooting

### Tunnel connects but no DNS resolution
The GUI reports connected, yet internal hostnames fail to resolve.
1. Open Settings, verify the profile is set to use server-pushed DNS.
2. Run `ipconfig /flushdns` in an elevated prompt.
3. Confirm the virtual adapter is first in the interface metric list.
4. If the server pushes `.domain` suffixes, check that they appear under adapter DNS suffixes.
5. Restart the `openvpnserv` service via `ovpncli --service restart`.

### DCO driver fails to load after Windows Update
Connection attempts end with "data channel offload unavailable" in the log.
1. Open Device Manager and expand Network adapters.
2. Look for `OpenVPN Data Channel Offload`; if marked with a warning, uninstall it.
3. Rerun the Openvpn Connect 3 installer and choose Repair.
4. Sign out of Windows and sign back in so the driver re-registers with the service.
5. If it persists, disable DCO in `service.conf` to fall back to userspace.

### Kill switch leaves adapter blocked after exit
All outbound traffic stalls even though the GUI shows disconnected.
1. Exit the client from the tray, not the window close button.
2. Open Settings and toggle the kill switch off, then on again.
3. Run `netsh wfp show state` to confirm no stale filter blocks remain.
4. Reset the Windows Filtering Platform cache with `netcfg -d` and reboot.
5. Reconnect once, then verify normal browsing resumes before reenabling the switch.

### Imported `.ovpn` profile rejected
The import dialog errors with "invalid profile" even though the file opens in a text editor.
1. Confirm the file uses inline `<ca>`, `<cert>`, and `<key>` blocks; external references may not resolve.
2. Check for Windows line endings mixed with Unix; convert to CRLF if needed.
3. Remove any `remote` lines that point to hostnames not reachable from the current network.
4. Verify the client date matches the certificate's validity window.
5. Reimport from `%LOCALAPPDATA%\OpenVPN Connect\profiles\` by dropping the file directly.

## FAQ

### Why does the client prompt for a token even after saving the password?
The cached token in `%LOCALAPPDATA%\OpenVPN Connect\cache\` is encrypted with DPAPI and bound to the current Windows user and machine. Copying the profile folder to another PC or resetting the Windows account invalidates the cache, so the token prompts again until the server issues a new one.

### Can I run multiple tunnels at the same time?
No. Openvpn Connect 3 activates one tunnel at a time per user session, and the split-routing table is rewritten on each switch. Running two connections from separate Windows accounts is possible on a shared machine, but each account has its own service state and adapter.

### How do I push a corporate profile to many users at once?
Place the profile in `%PROGRAMDATA%\OpenVPN Connect\config\` on the reference image, then import it once so it registers under the machine scope. Combined with `service.conf` defaults and a read-only ACL on the folder, users see the profile preloaded and cannot edit server-pushed settings.

## Notes
OpenVPN and OpenVPN Connect are trademarks of OpenVPN Inc. This page documents the Windows client's behavior for administrators and power users. Build numbers, driver versions, and default settings may change between releases; check the application's About dialog for the exact build in use.