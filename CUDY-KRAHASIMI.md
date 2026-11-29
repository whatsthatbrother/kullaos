# KullaBox përballë firmware-it zyrtar të Cudy WR3000 (29.11.2026)

Burimi: udhëzuesi zyrtar docs.cudy.com (WR3000 dhe faqet e përbashkëta) dhe FAQ-ja e cudy.com.
✅ = e ka · 🟡 = pjesërisht · ❌ = s'e ka ende · — = Cudy s'e ka për WR3000

| Pjesa | Veçoria e Cudy-t | KullaBox |
|---|---|---|
| Mënyrat | Ruter, AP, Zgjerues, WISP, Klient | ✅ të 5 |
| Konfigurimi i shpejtë | Mënyra | ✅ |
| | Zona kohore + përditësim automatik, WAN, Wi-Fi brenda magjistarit | 🟡 janë faqe më vete, jo hapa të magjistarit |
| Gjendja | Status, pajisjet, WAN, LAN, sistemi | ✅ |
| | Portat (shtesë e jona) | ✅ me VLAN-et |
| | Kartela Wi-Fi 2.4/5 (klientët), IPv6, VPN, lease-t DHCP | ✅ |
| WAN | DHCP, PPPoE, statike, L2TP, PPTP, MTU, emri, klonimi i MAC | ✅ |
| WISP | Skanimi, lidhja | ✅ |
| Wi-Fi | SSID, enkriptimi, kanali, gjerësia, fuqia, klientë maks., i fshehur, ndarja e klientëve | ✅ (+ 802.11r, VLAN, SSID shtesë) |
| | Mode (802.11ax/ac/n), Smart Connect (me 802.11k/v) | ✅ |
| | MLO | — (s'e ka WR3000) |
| VPN – serverë | WireGuard me eksport të klientit | ✅ |
| | OpenVPN (pa CA, me gjurmë SHA-256), L2TP, PPTP, ZeroTier, IPSec site-to-site | ✅ (L2TP pa IPsec) |
| VPN – klientë | WireGuard, OpenVPN (.ovpn), L2TP, PPTP | ✅ |
| | VPN kill switch (zona e vet e VPN-it) | ✅ |
| | Politika VPN sipas domeneve/nënrrjeteve, lejo/ndalo pajisjet | ❌ |
| Captive Portal | Te rrjeti i mysafirëve (openNDS) | ✅ |
| Kontrolli prindëror | Profili, pajisja, koha online | ✅ |
| | Filtri i uebit për profil | 🟡 filtri vlen për gjithë rrjetin |
| Rrjeti | LAN/WAN switch, LAN, DHCP, DNS i personalizuar, DDNS, rrugët statike, port forwards, DMZ, kontrolli i internetit, TTL, UPnP | ✅ |
| | Rrjeti i mysafirëve | ✅ (filtri i qasjes ❌) |
| | IPv6 | ✅ Dinamik, Relay, Passthrough, Statik, 464XLAT, DS-Lite, MAP-E, Fikur |
| | IGMP | ✅ snooping, proxy, versioni |
| | IPTV/VLAN | 🟡 VLAN i ofruesit; portat IPTV nga „VLAN dhe portat" |
| | QoS | 🟡 sipas IP-së (Cudy sipas MAC-it) |
| | Port trigger | ❌ (s'ka modul në kernel) |
| | Wake on LAN | ✅ me dorë dhe me orar |
| | LAN: IP Routed Subnet | ❌ |
| Siguria | Firewall, filtri MAC, filtri IP, filtri i domeneve, IP/MAC, WPS, orari i Wi-Fi, ALG | ✅ |
| Sistemi | Ora, firmware, backup/rikthim, administrimi, fjalëkalimi, rinisja me orar, rinisja, rikthimi në fabrikë, LED | ✅ |
| | Gjuha | 🟡 vetëm shqip |
| | Firmware: kontrolli online | ❌ (s'ka server përditësimesh të KullaBox-it) |
| | Administrimi: menaxherët sipas MAC-it | ✅ |
| | Butoni (VPN/LED) | ❌ |
| | TR069 | ❌ (OpenWrt 25.12 s'ka paketë TR069) |
| Diagnostika | Diagnoza, ping, traceroute, nslookup, regjistri | ✅ |
| | Shkarkimi i raportit / regjistrit | ✅ |
| Mesh | | — (s'thuhet për WR3000) |

**Shtesa që Cudy s'i ka:** VLAN dhe portat (me tag/pa tag), SSID shtesë me VLAN, VLAN për Wi-Fi-n dhe mysafirët,
DoH, 802.11r, zbatimi me kthim automatik për ndryshimet e rrezikshme.
