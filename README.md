# KullaOS — Router OS & Console Web UI (Cudy WR3000 v1)

A fast, lightweight Console Web UI and router operating system built specifically for the **Cudy WR3000 v1**.

## Architecture
- **System**: Dedicated KullaOS router firmware built with `build/image.sh`.
- **Web UI**: Lightweight HTML/CSS/JS served natively at `/` (`https://<router-ip>/`) with **Light** and **Dark** console themes.
- **Backend (`ubus` / `rpcd`)**: Communicates over `/ubus` JSON-RPC with authenticated sessions (`root` login):
  - System configuration is managed cleanly via `uci`.
  - Extended system features (operating modes, Wi-Fi scans, live health telemetry, diagnostics, VPN helpers, and safe rollback apply) live in `files/usr/share/rpcd/ucode/kullabox.uc` and ACL rules in `files/usr/share/rpcd/acl.d/kullabox.json`.
- **Safe Apply**: Risky network, mode, or VLAN changes automatically roll back after 90s/120s unless confirmed in the browser.

## Features
- **5 Operating Modes**: Wireless Router, Access Point (AP), Range Extender, WISP, and Client.
- **System Status & Monitoring**: Back-panel port status & link speeds, live SVG **WAN Traffic** sparkline, CPU/Wi-Fi temperatures, RAM/storage meters, active IPv6/VPN/DHCP overview.
- **Devices & Wi-Fi Clients**: Offline OUI vendor identification, custom device nicknames (**Rename**), 1-click **Pin IP** static reservations, live RX/TX speeds, Reconnect, MAC Block/Unblock, and Forget.
- **Networking, VPN & Security**: VLAN & port tagging, WireGuard, OpenVPN, L2TP/PPTP, ZeroTier, IPSec, IGMP proxy/snooping, QoS, Parental Control, Captive Portal, DDNS, Wake on LAN, Firewall & filters.
- **Firmware Updates**: Check online via `api.github.com` Releases, SHA-256 verification, local `.bin` upload with Keep-Settings root password guard, update diagnostics, and current-version release changelog.

## Building the Firmware Image
Run inside WSL (Ubuntu):
```sh
bash build/image.sh
```

## Local UI Simulation (Without Router)
```sh
python tools/mockubus.py 18300
```
Open `http://127.0.0.1:18300/` and sign in with `root` / `admin`.

## Online Updates & Releases
Routers check `https://github.com/whatsthatbrother/kullaos/releases/latest/download/latest.json` (**Firmware → Check online**), verify the SHA-256 checksum, and install safely with settings preserved.

To package release artifacts locally:
```sh
sh tools/release.sh <version> <image.bin> "Release notes"
```
Then upload `dist/*` to a GitHub Release tagged `v<version>`.
