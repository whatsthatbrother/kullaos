# Changelog

All releases of **KullaOS** (Web UI + router firmware for Cudy WR3000 v1).

## v1.35 — 2026-12-04
- Redesigned the Firmware installation screen with a Console Light/Dark progress card, live phase status, and full English localization.
- Fixed remaining untranslated status text in Diagnostic Tools (`Working…`).

## v1.34 — 2026-12-04
- Serve the KullaOS Web UI directly at the router root IP (`/`) with an automatic redirect from `/kullabox/` for existing bookmarks.
- Firmware **Changelog · Current version** card now displays only the current version.

## v1.33 — 2026-12-04
- Full Console **Light / Dark** redesign for the Web UI (`style.css`, `index.html`, `pages.js`, `features.js`, `app.js`).
- Added live **WAN Traffic** SVG sparkline on System Status.
- Added offline **OUI vendor** lookup, custom device nicknames (**Rename**), and 1-click **Pin IP** (static DHCP lease) for Connected Devices & Wi-Fi Clients.
- Fixed empty-list configuration save errors (`uci delete` on empty options instead of `[]`), numeric update version comparison (`verNewer`), in-place `Add VLAN` table edits, and `IGMP` / `Smart Connect` options.
- Updated `updateDiag` targets (`api.github.com`, `release-assets.githubusercontent.com`, `github.com`, `example.com`, `http://1.1.1.1/`) and `ovpnClients` settings output.

## v1.32 — 2026-12-01
- **Fix**: Wi-Fi failed to start after unblocking the last blocked device in 1.31 (`macfilter=disable` is invalid); also automatically repairs existing configs on upgrade.

## v1.31 — 2026-12-01
- **Fix**: Unblocking the last blocked Wi-Fi device (`uci set` empty list error 2).

## v1.30 — 2026-12-01
- **Fix**: Ping, Traceroute, Nslookup, System Log, and shell commands work reliably on the router (built-in watchdog without external `timeout`).

## v1.29 — 2026-11-30
- Renamed the router system to **KullaOS**.

## v1.28 — 2026-11-30
- Added direct deep-links (`#s=page`) to individual Web UI pages.

## v1.27 — 2026-11-29
- Removed web terminal from the Web UI.

## v1.26 — 2026-11-29
- Added root diagnostic backend helpers.

## v1.25 — 2026-11-29
- LEDs Off properly disables all router LEDs and preserves state across reboots and configuration changes.

## v1.24 — 2026-11-29
- Added update banner, Smart Connect shared Wi-Fi view (showing 5G radio controls), and completed English Web UI translations.

## v1.23 — 2026-11-29
- Eliminated unstyled flash while the login page loads.

## v1.22 — 2026-11-29
- Added "New update available" banner after login with direct download jump.

## v1.21 — 2026-11-29
- Added Reconnect, Block, and Forget actions per Wi-Fi client.

## v1.20 — 2026-11-29
- Redesigned Wi-Fi Clients table with vendor, connection, IP, SSID, experience, live down/up speed, usage, and connected time.

## v1.19 — 2026-11-29
- Fixed client IP address table loading in Wi-Fi Clients.

## v1.18 — 2026-11-29
- Auto-loads client IP table when missing and shows diagnostics when IPs are unavailable.

## v1.17 — 2026-11-29
- Added client IP/connected time, combined System & Health card, highlighted What's new box, `google.com` Nslookup default, and conditional field visibility fixes.

## v1.16 — 2026-11-29
- Added Health card (CPU/Wi-Fi temperatures, RAM, storage, conntrack), Wi-Fi Clients shortcut on Status, LED & backup download fixes.

## v1.15 — 2026-11-29
- Added interactive back-panel port status on System Status (link speed, VLANs, 5s refresh).

## v1.14 — 2026-11-29
- Enforced root password confirmation to disable Keep Settings; added Release Changelog on Firmware page.

## v1.13 — 2026-11-29
- Switched online update checks to `api.github.com`.

## v1.12 — 2026-11-29
- Added online update diagnosis; disabled Captive Portal by default.

## v1.11 — 2026-11-29
- **Fix**: Online update check crash (error 9).

## v1.10 — 2026-11-29
- Direct update manifest fetch with detailed error reporting.

## v1.9 — 2026-11-29
- Highlighted current mode in Quick Setup and improved Check online.

## v1.8 — 2026-11-29
- Quick Setup mode cards and clearer online check.

## v1.7 — 2026-11-29
- Online GitHub updates, Wi-Fi and VPN menus.
