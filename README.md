# KullaOS — Router Firmware & Web Console (Cudy WR3000 v1)

**KullaOS** is a fast, clean, console-styled router firmware and native Web UI designed specifically for the **Cudy WR3000 v1**.

## Architecture
- **Firmware Image**: Lightweight **KullaOS** image built directly with `build/image.sh`.
- **Web Interface**: Static HTML/CSS/JS served directly at `/` (`https://<router-ip>/`) with **Light** and **Dark** Console themes.
- **System API (`/ubus`)**: Authenticated JSON-RPC communication (`root` login) with standard `uci` configuration management and custom system helpers in `files/usr/share/rpcd/ucode/kullabox.uc` + `files/usr/share/rpcd/acl.d/kullabox.json`.
- **Kernel & Wireless Tuning**: Tuned network stack (`/etc/sysctl.d/90-kullaos.conf`), multi-core packet steering, and Wi-Fi 6 defaults (BSS Coloring, SU/MU Beamforming, Zero-Wait Background Radar on 5 GHz).
- **Safe Apply**: Risky network, mode, or VLAN changes automatically roll back after 90s unless confirmed in the browser.

## Highlights
- **Operating Modes**: Wireless Router, Access Point (AP), Range Extender, WISP, and Client.
- **Live Telemetry**: Interactive back-panel port LEDs & speeds, live SVG **WAN / Wi-Fi Traffic** sparkline, CPU & radio temperatures, RAM/storage meters, active IPv6/VPN/DHCP status.
- **Advanced Wi-Fi 6 Management**: Live radio strip (channel, bandwidth, TX power, noise, connected clients), **RF Channel Analyzer** with best-channel recommendation, Smart Connect (802.11k/v), Fast Roaming (802.11r), WPA3-SAE + 802.11w PMF, Guest Network, and Extra VLAN SSIDs.
- **Clients & Devices**: Offline OUI vendor lookup, custom device nicknames, 1-click Static IP pinning, live PHY & RX/TX rates, Reconnect, MAC Block/Unblock, and Forget.
- **Networking, VPN & Hardware Offloading**: VLAN & port tagging, Hardware & Software Flow Offloading, WireGuard, OpenVPN, L2TP/PPTP, ZeroTier, IPSec, IGMP proxy/snooping, QoS, Parental Control, Captive Portal, DDNS, Wake on LAN, and Firewall.
- **Online Updates**: Direct version check & SHA-256 verified firmware upgrades.

## Build Firmware Image (WSL / Linux)
```sh
bash build/image.sh
```

## Local UI Simulation (Without Router)
```sh
python tools/mockubus.py 18300
```
Open `http://127.0.0.1:18300/` and sign in with `root` / `admin`.
