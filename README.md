# KullaOS Web UI for OpenWrt 25.12 (Cudy WR3000 v1)

A lightweight, console-inspired web interface built directly on top of official **OpenWrt 25.12.6** (kernel 6.12) without LuCI.

## Architecture
- **System**: Official OpenWrt 25.12.6 image built with ImageBuilder (`build/image.sh`), keeping standard kernel and drivers intact.
- **Web UI**: Vanilla HTML/CSS/JS served statically by `uhttpd` at `/www/kullabox/` with full **Light** and **Dark** console themes.
- **Backend (`ubus` / `rpcd`)**: Communicates over `/ubus` JSON-RPC using `rpcd` sessions (`root` login):
  - Configuration reads/writes go straight to standard OpenWrt `uci`.
  - Extended system operations (modes, Wi-Fi scans, live health telemetry, diagnostics, VPN helpers, safe rollback apply) live in `files/usr/share/rpcd/ucode/kullabox.uc` and ACL rules in `files/usr/share/rpcd/acl.d/kullabox.json`.
- **Safe Apply**: Risky network/mode/VLAN changes apply with automatic 90s/120s rollback unless confirmed by the browser.

## Features
- **5 Operating Modes**: Wireless Router, Access Point (AP), Range Extender (`relayd`), WISP, and Client.
- **System Status & Monitoring**: Back-panel port status & link speeds, live SVG **WAN Traffic** sparkline, CPU/Wi-Fi temperatures, RAM/storage meters, active IPv6/VPN/DHCP overview.
- **Devices & Wi-Fi Clients**: Offline OUI vendor identification, custom device nicknames, 1-click Static IP pinning, live RX/TX speeds, Reconnect, MAC Block/Unblock, and Forget.
- **Networking, VPN & Security**: VLAN & port tagging, WireGuard, OpenVPN, L2TP/PPTP, ZeroTier, IPSec, IGMP proxy/snooping, QoS, Parental Control, Captive Portal, DDNS, Wake on LAN, Firewall & filters.
- **Firmware Updates**: Check online via `api.github.com` Releases, SHA-256 verification, `.bin` local upload with Keep-Settings protection, update diagnostics, and release changelog.

## Building the Firmware Image
Run inside WSL (Ubuntu):
```sh
bash build/image.sh
```
Output image: `~/owrt/cudyui-img/openwrt-25.12.6-mediatek-filogic-cudy_wr3000-v1-squashfs-sysupgrade.bin`.

## Local UI Simulation (Without Router)
```sh
python tools/mockubus.py 18300
```
Open `http://127.0.0.1:18300/kullabox/` and sign in with `root` / `admin`.

## Online Updates & Releases
Routers check `https://github.com/whatsthatbrother/kullaos/releases/latest/download/latest.json` (**Firmware → Check online**), verify the SHA-256 checksum, and upgrade safely with settings preserved.

To package release artifacts locally:
```sh
sh tools/release.sh <version> <sysupgrade.bin> "Release notes"
```
Then upload `dist/*` to a GitHub Release tagged `v<version>`.
