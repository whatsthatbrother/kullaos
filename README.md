# KullaBox UI për OpenWrt 25.12 (Cudy WR3000 v1)

Ndërfaqe web në stilin e firmware-it të fabrikës së Cudy-t, mbi OpenWrt 25.12.6 zyrtar (kernel 6.12.112).
Prototipi i miratuar: https://claude.ai/artifact/FJCt2A4V3wgRMHxz4WDRgx

## Arkitektura
- **Sistemi:** OpenWrt 25.12.6 zyrtar, i ndërtuar me image builder-in (`build/image.sh`). Asnjë kernel apo drejtues i ndryshuar.
- **Faqja:** skedarë statikë (HTML/CSS/JS) te `/www/kullabox/`, të shërbyer nga `uhttpd`. Pa LuCI: çdo funksion (edhe backup, rikthimi dhe firmware) është brenda KullaBox-it.
- **Lidhja me sistemin:** JSON-RPC i `ubus` (`/ubus`) me sesionet e `rpcd` (hyrja me përdoruesin `root`).
  - cilësimet lexohen/shkruhen te `uci` standard i OpenWrt-së (asnjë format i vetin);
  - veprimet që s'janë në uci (mënyra e punës, skanimi i Wi-Fi, diagnostika, zbatimi me kthim automatik) janë te `rpcd` plugin-i `files/usr/libexec/rpcd/kullabox`.
- **Të drejtat:** `files/usr/share/rpcd/acl.d/kullabox.json`.
- **Zbatimi i sigurt:** ndryshimet e rrezikshme (mënyra, IP, VLAN) zbatohen me `uci` + kthim automatik pas 120 s nëse faqja s'e konfirmon.

## Mënyrat e punës
Ruter Wi-Fi, Pikë hyrjeje, Zgjerues (relayd), WISP (sta në WAN), Klient (sta + relayd) – sipas Cudy-t.

## Ndërtimi
`bash build/image.sh` → `~/owrt/cudyui-img/openwrt-...-sysupgrade.bin`
