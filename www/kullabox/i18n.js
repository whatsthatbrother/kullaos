// KullaBox languages: the pages are written in Albanian; in English (the default) every text the page shows is
// translated as it is drawn. The choice is kept in this browser (System > Language).
'use strict';
const LANG_KEY = 'kb_lang';
function getLang() { try { return localStorage.getItem(LANG_KEY) || 'en'; } catch (e) { return 'en'; } }
function setLang(l) { try { localStorage.setItem(LANG_KEY, l); } catch (e) { /* private mode */ } }
const EN = {
  '1 (recommended)': '1 (recommended)', '6 (recommended)': '6 (recommended)', '11 (recommended)': '11 (recommended)',
  'SHOW': 'SHOW', 'HIDE': 'HIDE',
  'Të dhënat live të radios': 'Live radio telemetry', 'Kanali aktiv': 'Active channel', 'Gjerësia': 'Bandwidth', 'Zhurma': 'Noise',
  'Analizuesi i kanaleve RF': 'RF Channel Analyzer', 'Skano 2.4 GHz': 'Scan 2.4 GHz', 'Skano 5 GHz': 'Scan 5 GHz',
  'Kanali më i pastër': 'Cleanest channel', 'Zbato kanalin më të mirë': 'Apply best channel', 'Fqinjë': 'Neighbors', 'Sinjali më i fortë': 'Strongest signal', 'Ngarkesa e kanalit': 'Congestion',
  'Cilësime të avancuara Wi-Fi 6 & Roaming': 'Advanced Wi-Fi 6 & Roaming',
  'Densiteti i qelizës': 'Cell density', 'Normal': 'Normal', 'I lartë': 'High', 'Shumë i lartë': 'Very high',
  'Drejtësia e kohës së ajrit (Airtime)': 'Airtime fairness', 'Stacionet': 'Stations', 'TX/RX': 'TX/RX', 'Gjithë': 'All (TX/RX + AC)', 'Ngjyra BSS (Wi-Fi 6 OBSS PD)': 'BSS Color (Wi-Fi 6)',
  'Radar në sfond (Zero-Wait DFS)': 'Background radar (Zero-Wait DFS)', 'Mbrojtja e kornizave (802.11w PMF)': 'Management Frame Protection (802.11w)',
  'Opsionale': 'Optional', 'E detyrueshme': 'Required', 'Periudha DTIM': 'DTIM period',
  'Multicast në Unicast': 'Multicast to Unicast', 'Shkëput në sinjal/ACK të dobët': 'Disassociate on low ACK', 'WNM Sleep Mode': 'WNM Sleep Mode',
  'Shkruaj fjalëkalimin Wi-Fi (8–63 shenja)': 'Enter Wi-Fi password (8–63 characters)',
  'Përshpejtimi Software Flow Offloading': 'Software Flow Offloading', 'Përshpejtimi Hardware Flow Offloading': 'Hardware Flow Offloading',
  'Përshpejton trafikun NAT me shpejtësi maksimale në harduer (çaktivizoni nëse përdorni kufizime QoS sipas IP-së).': 'Accelerates NAT forwarding at hardware line rate (turn off if using per-IP QoS bandwidth limits).',
  'Trafiku në kohë reale (Wi-Fi)': 'Live Traffic (Wi-Fi)', 'Trafiku në kohë reale (WAN)': 'Live Traffic (WAN)',
  'Raporti u shkarkua': 'Report downloaded',
  // top, tabs, login
  'Dil': 'Log out', 'Hyrja': 'Log in', 'Hyr': 'Log in', 'Përdoruesi': 'User', 'Fjalëkalimi': 'Password', 'Duke lexuar…': 'Loading…',
  'Gjendja e sistemit': 'System Status', 'Konfigurimi i shpejtë': 'Quick Setup', 'Cilësimet e përgjithshme': 'General Settings',
  'Cilësimet e avancuara': 'Advanced Settings', 'Mjetet e diagnostikës': 'Diagnostic Tools', '← Kthehu': '← Back',
  'Përdoruesi ose fjalëkalimi është gabim': 'Wrong user name or password',
  // modes
  'Ruter Wi-Fi': 'Wireless Router', 'Pikë hyrjeje (AP)': 'Access Point', 'Zgjerues': 'Extender', 'WISP': 'WISP', 'Klient': 'Client',
  'Ndrysho mënyrën': 'Change mode', 'Mënyra': 'Mode',
  'Ndryshimi i mënyrës ndryshon rrjetin: zbatohet me kthim automatik pas 90 s nëse faqja s\'e konfirmon. Në AP/Zgjerues/Klient adresa e pajisjes merret nga ruteri kryesor.':
    'Changing the mode changes the network: it is applied with an automatic rollback after 90 s unless this page confirms it. In AP/Extender/Client mode the device gets its address from the main router.',
  // status
  'Interneti (WAN)': 'Internet (WAN)', 'Gjendja': 'Status', 'Lidhur': 'Connected', 'Pa lidhje': 'Disconnected', 'Lloji': 'Type', 'Pajisje të njohura': 'Known devices',
  'Sistemi': 'System', 'Modeli': 'Model', 'Softueri': 'Software', 'Ngarkesa': 'Load', 'Ndezur prej': 'Uptime', 'Fikur': 'Off', 'Ndezur': 'On',
  'Mysafirët': 'Guests', 'Serveri WireGuard': 'WireGuard server', 'Klienti VPN': 'VPN client', 'Lease-t DHCP': 'DHCP leases',
  'Asnjë lease (në AP adresat i jep ruteri kryesor).': 'No leases (in AP mode the main router hands out addresses).',
  'Portat dhe VLAN-et': 'Ports and VLANs', 'lidhur': 'connected', 'pa kabllo': 'no cable', 'Ndrysho VLAN-et dhe portat': 'Edit VLANs and ports',
  // menus
  'Mënyra e WAN': 'WAN Mode', 'Rrjeti burim': 'Uplink network', 'e re': 'new', 'SSID shtesë me VLAN': 'Extra SSIDs with VLAN', 'Klientët Wi-Fi': 'Wi-Fi Clients',
  'Pajisjet': 'Devices', 'Klientët VPN': 'VPN Clients', 'Serverët VPN': 'VPN Servers', 'VPN (WireGuard)': 'VPN (WireGuard)', 'Kontrolli prindëror': 'Parental Control',
  'Firmware': 'Firmware', 'Rrjeti': 'Network', 'Siguria': 'Security', 'VLAN dhe portat': 'VLANs and Ports', 'LAN/WAN switch': 'LAN/WAN Switch',
  'Rrjeti i mysafirëve': 'Guest Network', 'Serveri DHCP': 'DHCP Server', 'DNS i personalizuar': 'Custom DNS', 'Rrugët statike': 'Static Routing',
  'Port forwards': 'Port Forwards', 'Port trigger': 'Port Trigger', 'Kontrolli i internetit': 'Online Detection', 'Wake on LAN': 'Wake on LAN',
  'Filtri MAC': 'MAC Filter', 'Filtri IP': 'IP Filter', 'Filtri i domeneve': 'Domain Filter', 'IP/MAC Binding': 'IP/MAC Binding', 'Orari i Wi-Fi': 'Wi-Fi Schedule',
  'Ora e sistemit': 'System Time', 'Backup / Rikthim': 'Backup / Restore', 'Administrimi': 'Administration', 'Llogaria e admin-it': 'Admin Account',
  'Gjuha': 'Language', 'Emri i pajisjes': 'Device Name', 'Rinisja me orar': 'Timed Reboot', 'Rinisja': 'Reboot', 'Rikthim në fabrikë': 'Factory Reset',
  'Diagnoza': 'Diagnosis', 'Regjistri i sistemit': 'System Log',
  // forms
  'IP statike': 'Static IP', 'Përdoruesi (PPPoE/L2TP/PPTP)': 'User name (PPPoE/L2TP/PPTP)', 'Serveri (L2TP/PPTP)': 'Server (L2TP/PPTP)', 'IP (statike)': 'IP (static)',
  'Maska': 'Subnet mask', 'Emri i hostit': 'Host name', 'Klonimi i MAC': 'MAC clone', 'Ruaj dhe zbato': 'Save & Apply', 'opsionale': 'optional',
  'Lidhur me': 'Connected to', 'Brezi': 'Band', 'Skano': 'Scan', 'Fjalëkalimi i rrjetit': 'Network password', 'Lidhu': 'Connect', 'S\'u gjet asnjë rrjet.': 'No networks found.',
  'Zbato': 'Apply', 'Brezi i ndezur': 'Band on', 'Rrjeti Wi-Fi i ndezur': 'Wi-Fi network on', 'Enkriptimi': 'Encryption', 'Pa fjalëkalim': 'No password',
  'Kanali': 'Channel', 'Automatik': 'Auto', 'Mode dhe gjerësia': 'Mode and width', 'Fuqia (dBm, bosh = maks.)': 'TX power (dBm, empty = max)', 'Shteti': 'Country',
  'Kosova': 'Kosovo', 'Shqipëria': 'Albania', 'Gjermania': 'Germany', 'SHBA': 'USA', 'Klientë maksimum': 'Max stations', 'Rrjet i fshehur': 'Hidden network',
  'Ndaj klientët': 'Client isolation', '802.11r (roaming i shpejtë)': '802.11r (fast roaming)', 'Smart Connect': 'Smart Connect',
  'Një emër dhe një fjalëkalim për të dy brezat; pajisjet zgjedhin vetë brezin (802.11k/v). Emri dhe fjalëkalimi merren nga 2.4G.':
    'One name and password for both bands; devices pick the band themselves (802.11k/v). The name and password are taken from 2.4G.',
  'Rrjeti / VLAN': 'Network / VLAN', 'Asnjë SSID shtesë ende.': 'No extra SSIDs yet.', 'Shto SSID': 'Add SSID', 'Emri': 'Name', 'Gjendja e SSID': 'SSID state',
  'VLAN-et e reja krijohen te „VLAN dhe portat".': 'New VLANs are made under "VLANs and Ports".', 'Shto dhe zbato': 'Add & Apply', 'Fik': 'Turn off', 'Ndiz': 'Turn on', 'Hiq': 'Remove',
  'Pajisja': 'Device', 'Shpejtësia ↓/↑': 'Rate ↓/↑', 'Trafiku ↓/↑': 'Traffic ↓/↑', 'Lidhur prej': 'Connected for', 'Standardi': 'Standard', 'Sinjali': 'Signal',
  'Shkëpute': 'Disconnect', 'Blloko': 'Block', 'Zhblloko': 'Unblock', 'Të bllokuarit': 'Blocked', 'Asnjë pajisje e bllokuar.': 'No blocked devices.', 'Blloko MAC': 'Block MAC',
  'Rifresko': 'Refresh', 'Asnjë klient Wi-Fi i lidhur.': 'No Wi-Fi clients connected.', 'më i vjetër': 'older',
  'Pajisjet e lidhura': 'Connected devices', 'Ndërfaqja': 'Interface', 'Asnjë pajisje.': 'No devices.',
  'Porta': 'Port', 'Adresa e VPN-it': 'VPN address', 'Klientët': 'Clients', 'Asnjë klient ende.': 'No clients yet.', 'Shto klient': 'Add client',
  'Ruaje tani: çelësi privat i klientit s\'ruhet në pajisje dhe s\'shfaqet më. Fute te aplikacioni WireGuard (Import from file / tekst).':
    'Save it now: the client\'s private key is not kept on the device and won\'t be shown again. Import it in the WireGuard app.',
  'Klienti WireGuard': 'WireGuard client', 'Çelësi privat': 'Private key', 'Adresa': 'Address', 'Çelësi publik i serverit': 'Server public key', 'Serveri': 'Server',
  'Gjithë trafiku përmes VPN': 'All traffic through the VPN', 'VPN kill switch': 'VPN kill switch', 'Po': 'Yes', 'Jo': 'No',
  'Kur VPN-i bie, pajisjet e LAN-it mbeten pa internet në vend që të dalin pa VPN.': 'When the VPN drops, LAN devices lose internet instead of going out without the VPN.',
  'Emri p.sh. Telefoni': 'Name, e.g. Phone', 'IP publike ose domeni DDNS': 'Public IP or DDNS domain', 'VPN të tjera': 'Other VPNs',
  'Klienti L2TP / PPTP': 'L2TP / PPTP client', 'Klienti OpenVPN': 'OpenVPN client', 'Ngarko skedarin .ovpn nga ofruesi yt i VPN-it.': 'Upload the .ovpn file from your VPN provider.',
  'Ngarko dhe ndiz': 'Upload & enable', 'Serveri OpenVPN': 'OpenVPN server', 'Protokolli': 'Protocol', 'Nënrrjeti i VPN-it': 'VPN subnet', 'Shto klient (.ovpn)': 'Add client (.ovpn)',
  'Pa CA: çdo klient ka certifikatën e vet dhe njihet nga gjurma SHA-256 (OpenVPN 2.6). Skedari .ovpn shkarkohet një herë; çelësi s\'ruhet në pajisje.':
    'No CA: every client has its own certificate, recognised by its SHA-256 fingerprint (OpenVPN 2.6). The .ovpn file downloads once; the key is not kept on the device.',
  'Serveri L2TP': 'L2TP server', 'Adresa e serverit': 'Server address', 'Adresat për klientët': 'Client addresses', 'Përdoruesit': 'Users',
  'Pa IPsec: iPhone dhe Windows i ri kërkojnë L2TP/IPsec; për ta përdor WireGuard ose OpenVPN.': 'No IPsec: iPhone and recent Windows need L2TP/IPsec; use WireGuard or OpenVPN for them.',
  'Serveri PPTP': 'PPTP server', 'PPTP është i pasigurt; përdore vetëm për pajisje të vjetra.': 'PPTP is insecure; use it only for old devices.',
  'Emri p.sh. Laptopi': 'Name, e.g. Laptop', 'IP publike ose DDNS': 'Public IP or DDNS', 'emri fjalëkalimi (një për rresht)': 'user password (one per line)',
  'Pas lidhjes, aprovoje pajisjen te my.zerotier.com.': 'After joining, approve the device at my.zerotier.com.', '16 shifra nga my.zerotier.com': '16 hex digits from my.zerotier.com',
  'S\'po punon.': 'Not running.', 'IPSec (site-to-site)': 'IPSec (site-to-site)', 'Gateway i largët': 'Remote gateway', 'Nënrrjeti lokal': 'Local subnet',
  'Nënrrjeti i largët': 'Remote subnet', 'Çelësi i përbashkët (PSK)': 'Pre-shared key (PSK)', 'Dead Peer Detection': 'Dead Peer Detection', 'Rinis': 'Restart', 'Mbaj': 'Hold', 'Pastro': 'Clear',
  'IKEv2, AES-256, SHA-256, grupi DH 14. Ana tjetër duhet të ketë të njëjtat.': 'IKEv2, AES-256, SHA-256, DH group 14. The other side must use the same.',
  'bosh = mbaje të vjetrin': 'empty = keep the current one', 'Profilet': 'Profiles', 'Profili': 'Profile', 'Pajisja (MAC)': 'Device (MAC)', 'Interneti lejohet': 'Internet allowed',
  'Ditët': 'Days', 'Asnjë profil ende.': 'No profiles yet.', 'Shto profil': 'Add profile', 'MAC e pajisjes': 'Device MAC', 'Interneti lejohet nga': 'Internet allowed from', 'deri': 'until',
  'Hën': 'Mon', 'Mar': 'Tue', 'Mër': 'Wed', 'Enj': 'Thu', 'Pre': 'Fri', 'Sht': 'Sat', 'Die': 'Sun', 'çdo ditë': 'every day', 'Çdo ditë': 'Every day', 'Hën–Pre': 'Mon–Fri',
  'Filtri i uebit': 'Web filter', 'Domenet e bllokuara për të gjithë rrjetin (fjalë kyçe ose domene, p.sh. tiktok.com).': 'Domains blocked for the whole network (keywords or domains, e.g. tiktok.com).',
  'Domenet': 'Domains', 'Ruaj filtrin': 'Save filter', 'Fëmijët': 'Kids', 'Titulli i faqes': 'Page title', 'Koha e seancës (minuta)': 'Session time (minutes)', 'Mirë se vini': 'Welcome',
  'Vlen për rrjetin e mysafirëve: mysafirët shohin së pari faqen dhe shtypin „Vazhdo". Ndize së pari rrjetin e mysafirëve.': 'Works on the guest network: guests see the page first and press "Continue". Turn on the guest network first.',
  'Versioni': 'Version', 'Mbaj cilësimet': 'Keep settings', 'Ngarko dhe kontrollo': 'Upload & check', 'Instalo': 'Install',
  'Mos e fik pajisjen gjatë instalimit (3–4 minuta); pastaj kjo faqe lidhet vetë.': 'Do not power off the device during the install (3–4 minutes); this page reconnects by itself.',
  'interneti': 'internet', 'Shto VLAN': 'Add VLAN', 'pa tag': 'untagged', 'me tag': 'tagged', 'ID p.sh. 30': 'ID, e.g. 30', 'Emri p.sh. Kamerat': 'Name, e.g. Cameras',
  'Porta WAN si LAN': 'WAN port as LAN', 'P.sh. në WISP ose kur interneti vjen me Wi-Fi: porta WAN bëhet porta e katërt LAN.': 'E.g. in WISP, or when the internet comes over Wi-Fi: the WAN port becomes a fourth LAN port.',
  'Adresa IP': 'IP address', 'Pas ndryshimit hape faqen te adresa e re; ndryshimi kthehet vetë pas 90 s nëse s\'konfirmohet.': 'After the change, open the page at the new address; it rolls back by itself after 90 s unless confirmed.',
  'Mysafirët 2.4G': 'Guests 2.4G', 'Mysafirët 5G': 'Guests 5G', 'Adresa e rrjetit': 'Network address',
  'Mysafirët marrin adresa këtu, kanë vetëm internet dhe s\'shohin pajisjet e shtëpisë as njëri-tjetrin.': 'Guests get addresses here, have internet only, and see neither the home devices nor each other.',
  'Serveri DHCP_': 'DHCP Server', 'Fillimi (numri)': 'Start (number)', 'Sa adresa': 'Number of addresses', 'Koha e lease': 'Lease time', '12 orë': '12 hours', '1 ditë': '1 day', '1 orë': '1 hour',
  'DNS për klientët': 'DNS for clients', 'Dinamik (SLAAC/DHCPv6)': 'Dynamic (SLAAC/DHCPv6)', 'Statik': 'Static', 'Relay': 'Relay', 'Passthrough': 'Passthrough',
  'Dinamik: ruteri merr një prefiks nga ofruesi dhe ua ndan pajisjeve. Relay/Passthrough: e kalon IPv6 të ofruesit te LAN-i. 464XLAT, DS-Lite, MAP-E: IPv4 përmes IPv6 të ofruesit.':
    'Dynamic: the router gets a prefix from the ISP and shares it. Relay/Passthrough: passes the ISP\'s IPv6 to the LAN. 464XLAT, DS-Lite, MAP-E: IPv4 over the ISP\'s IPv6.',
  'AFTR (DS-Lite) / BR (MAP-E)': 'AFTR (DS-Lite) / BR (MAP-E)', 'MAP-E: IPv4 / prefiksi IPv6': 'MAP-E: IPv4 / IPv6 prefix', 'Adresa (Statik)': 'Address (static)',
  'Gateway (Statik)': 'Gateway (static)', 'Prefiksi për LAN (Statik)': 'LAN prefix (static)', 'nga ofruesi': 'from the ISP',
  'IGMP snooping': 'IGMP snooping', 'Multicast-i (p.sh. IPTV) shkon vetëm te portat që e kërkojnë.': 'Multicast (e.g. IPTV) goes only to the ports that ask for it.', 'IGMP proxy': 'IGMP proxy',
  'Kalon multicast-in e ofruesit (IPTV) nga interneti te LAN-i.': 'Passes the ISP\'s multicast (IPTV) from the internet to the LAN.', 'Versioni_': 'Version', 'Pa kufizim': 'No enforcement',
  'VLAN i internetit': 'Internet VLAN', 'Disa ofrues e dërgojnë internetin me VLAN (p.sh. 10, 35). Për portat IPTV përdor „VLAN dhe portat".': 'Some ISPs deliver the internet on a VLAN (e.g. 10, 35). For IPTV ports use "VLANs and Ports".',
  'IP e pajisjes': 'Device IP', 'Shkarkimi': 'Download', 'Ngarkimi': 'Upload', 'Komenti': 'Comment', 'Asnjë kufi ende.': 'No limits yet.', 'Shto kufi': 'Add limit',
  'Jepi pajisjes IP fikse te IP/MAC Binding.': 'Give the device a fixed IP under IP/MAC Binding.', 'Shkarkimi (Mbps)': 'Download (Mbps)', 'Ngarkimi (Mbps)': 'Upload (Mbps)',
  'Mbrojtja nga rebind': 'Rebind protection', 'Serverët DNS': 'DNS servers', 'Mos përdor DNS-in e ofruesit': 'Don\'t use the ISP\'s DNS', 'Ofruesi': 'Provider', 'Domeni': 'Domain',
  'Kontrolli çdo (min)': 'Check every (min)', 'Asnjë rrugë ende.': 'No routes yet.', 'Shto rrugë': 'Add route', 'Destinacioni': 'Target', 'Gateway': 'Gateway',
  'Porta e jashtme': 'External port', 'IP e brendshme': 'Internal IP', 'Porta e brendshme': 'Internal port', 'Asnjë rregull ende.': 'No rules yet.', 'Shto rregull': 'Add rule',
  'S\'është ende': 'Not yet', 'S\'mund të shtohet': 'Can\'t be added',
  'Port trigger kërkon një modul të veçantë të kernelit që s\'është në këtë sistem. Përdor Port forwards ose UPnP.': 'Port trigger needs a kernel module that this system does not have. Use Port Forwards or UPnP.',
  'Ky sistem s\'ka asnjë paketë TR069 (easycwmp/icwmp mungojnë). Përdoret vetëm nga ofruesit për menaxhim në distancë.': 'This system has no TR069 package (easycwmp/icwmp are missing). Only ISPs use it for remote management.',
  'IP e hostit DMZ': 'DMZ host IP', 'Të gjitha portat nga interneti shkojnë te kjo pajisje.': 'All ports from the internet go to this device.', 'bosh = fikur': 'empty = off',
  'Hosti': 'Host', 'Çdo (minuta)': 'Every (minutes)', 'Rezultatet e fundit': 'Latest results', 'Asnjë ende.': 'None yet.', 'Zgjat (+1)': 'Extend (+1)', 'Spoof LAN (64)': 'Spoof LAN (64)',
  'Vlera (Custom)': 'Value (custom)', 'Vendos TTL-në e paketave që dalin në internet (disa ofrues numërojnë pajisjet me TTL).': 'Sets the TTL of packets going to the internet (some ISPs count devices by TTL).',
  'Orari': 'Schedule', 'Shto pajisje': 'Add device', 'Zgjoje me orar në': 'Wake on schedule at', 'Zgjoje tani': 'Wake now', 'Shto': 'Add', 'PC i zyrës': 'Office PC', 'bosh = pa orar, p.sh. 07:30': 'empty = no schedule, e.g. 07:30',
  'Firewall (SPI)': 'Firewall (SPI)', 'Bllokon lidhjet e paftuara nga interneti.': 'Blocks unsolicited connections from the internet.', 'Mbrojtja nga SYN flood': 'SYN flood protection',
  'Përgjigju ping-ut nga interneti': 'Answer ping from the internet', 'Asnjë MAC e bllokuar ende.': 'No blocked MACs yet.', 'Shto MAC e bllokuar': 'Add blocked MAC',
  'Asnjë IP e bllokuar ende.': 'No blocked IPs yet.', 'Shto IP e bllokuar': 'Add blocked IP', 'Porta (opsionale)': 'Port (optional)', 'Domenet e bllokuara': 'Blocked domains',
  'Një për rresht. Bllokohen edhe nëndomenet (p.sh. example.com bllokon www.example.com).': 'One per line. Subdomains are blocked too (example.com blocks www.example.com).',
  'Asnjë lidhje ende.': 'No bindings yet.', 'Shto lidhje': 'Add binding', 'WPS (butoni)': 'WPS (push button)', 'Vetëm me WPA2-PSK.': 'WPA2-PSK only.', 'Nis lidhjen WPS (2 min)': 'Start WPS (2 min)',
  'Fik Wi-Fi në': 'Turn Wi-Fi off at', 'Ndize në': 'Turn on at', 'Orari është aktiv.': 'The schedule is active.', 'Orari s\'është aktiv.': 'The schedule is not active.',
  'Ndihmësit e protokolleve (SIP, FTP, PPTP, …)': 'Protocol helpers (SIP, FTP, PPTP, …)', 'Lejon protokollet që hapin lidhje shtesë të kalojnë NAT-in.': 'Lets protocols that open extra connections pass the NAT.',
  'Ora tani': 'Time now', '(e këtij kompjuteri)': '(this computer\'s)', 'Zona kohore': 'Time zone', 'Ora nga interneti (NTP)': 'Time from the internet (NTP)', 'Vendose me dorë': 'Set manually',
  'Vetëm kur s\'ka internet; bosh = mos e ndrysho.': 'Only when there is no internet; empty = leave it.', 'Merr orën nga ky kompjuter': 'Take the time from this computer',
  'Backup': 'Backup', 'Rikthim': 'Restore', 'Ruan të gjitha cilësimet në një skedar në këtë kompjuter (përmban edhe fjalëkalimet e Wi-Fi: ruaje në vend të sigurt).': 'Saves all settings to a file on this computer (it holds the Wi-Fi passwords too: keep it safe).',
  'Shkarko backup-in': 'Download backup', 'Zgjidh një backup të KullaOS-it; pajisja i merr cilësimet dhe riniset.': 'Choose a KullaOS backup; the device takes its settings and restarts.', 'Rikthe dhe rinis': 'Restore & reboot',
  'Vetëm HTTPS': 'HTTPS only', 'Menaxherët lokalë': 'Local managers', 'Vetëm këto MAC (një për rresht) hapin KullaOS-in dhe SSH-në. Shto patjetër MAC-un e kësaj pajisjeje.': 'Only these MACs (one per line) can open KullaOS and SSH. Be sure to add this device\'s MAC.',
  'Qasja nga interneti': 'Remote access', 'Lejon hapjen e KullaOS-it nga jashtë (HTTPS). Mbaje fikur nëse s\'të duhet.': 'Lets KullaOS be opened from outside (HTTPS). Keep it off unless you need it.',
  'Vetëm nga IP': 'Only from IP', 'bosh = të gjitha pajisjet': 'empty = all devices', 'bosh = nga kudo': 'empty = from anywhere', 'Fjalëkalimi i admin-it': 'Admin Password',
  'Fjalëkalimi i ri (8–64)': 'New password (8–64)', 'Konfirmo': 'Confirm', 'Ndrysho': 'Change', 'Ora': 'Time', 'Rinis pajisjen tani': 'Reboot the device now',
  'Fshi të gjitha cilësimet dhe kthe gjendjen e fabrikës': 'Erase all settings and return to factory state', 'E kuptoj që fshihen të gjitha cilësimet': 'I understand all settings are erased',
  'Rikthe': 'Reset', 'Dritat e pajisjes': 'Device LEDs', 'Vetëm HTTPS_': 'HTTPS only',
  'Shkarko raportin': 'Download report', 'Interneti': 'Internet', 'Në rregull': 'OK', 'Problem': 'Problem', 'Shkëputur': 'Disconnected', 'S\'përdoret në këtë mënyrë': 'Not used in this mode',
  'Nise': 'Start', 'Shkarko': 'Download', 'Duke punuar…': 'Working…', 'Adresë e pavlefshme': 'Invalid address', 'Host i pavlefshëm': 'Invalid host',
  'Fikur (DMZ)': 'Off', 'Shqip': 'Albanian', 'English': 'English', 'Gjuha e ndërfaqes': 'Interface language',
  'Ruaj': 'Save', 'shkurtesa': 'shortcuts', 'Komandat e sistemit': 'System commands', 'Programet e tjera': 'Other programs', 'shkruaj help për komandat': 'type help for the commands',
  'Për ndihmë për një komandë: emri --help (p.sh. ip --help, uci --help)': 'For help on one command: name --help (e.g. ip --help, uci --help)',
  'Komandat ekzekutohen si root në pajisje, një nga një (30 s maksimum). Shkruaj help për të gjitha komandat. Programet interaktive (vi, top pa -n 1) nuk punojnë këtu. Shigjetat ↑↓ = historia, Tab = plotëso, Ctrl+L = pastro.': 'Commands run as root on the device, one at a time (30 s at most). Type help for all commands. Interactive programs (vi, top without -n 1) do not work here. ↑↓ = history, Tab = complete, Ctrl+L = clear.', 'Instalimi dështoi': 'Installation failed', 'Lidhet në hapin tjetër': 'Coming in the next step', "Kjo faqe s'është lidhur ende me sistemin.": "This page isn't connected to the system yet.",
  "Kjo veçori s'është ende në KullaOS (kërkon një paketë që s'është në imazh).": "This feature isn't in KullaOS yet (it needs a package that isn't in the image).", "S'është ende": 'Not yet', "S'mund të shtohet": "Can't be added",
  "Ky sistem s'ka asnjë paketë TR069 (easycwmp/icwmp mungojnë). Përdoret vetëm nga ofruesit për menaxhim në distancë.": 'This system has no TR069 package (easycwmp/icwmp are missing). It is only used by providers for remote management.',
  'Rrjeti Wi-Fi (2.4G + 5G) · radio 2.4G': 'Wi-Fi network (2.4G + 5G) · 2.4G radio', 'Radio 5G': '5G radio', 'Wi-Fi u ruajt për të dy brezat': 'Wi-Fi saved for both bands',
  'Smart Connect është ndezur: emri, fjalëkalimi dhe cilësimet e rrjetit merren nga 2.4G. Këtu ndryshon vetëm radioja 5G.': 'Smart Connect is on: the name, password and network settings come from 2.4G. Here you change only the 5G radio.', 'Ka përditësim të ri': 'New update available', 'Versioni yt': 'Your version', 'Përditëso tani': 'Update now', 'Mbyll': 'Close', 'Rilidhe': 'Reconnect', 'Harroje': 'Forget', 'Pajisja u harrua': 'The device was forgotten',
  'Shkëputet dhe lidhet përsëri': 'Disconnects it; it connects again by itself', "S'lidhet më derisa ta zhbllokosh": "Can't connect until you unblock it",
  'Fshin gjithçka që KullaOS di për këtë pajisje': 'Erases everything KullaOS knows about this device',
  'Ta harrojë këtë pajisje? Fshihen bllokimi, adresa fikse dhe IP e mësuar; pajisja lidhet sërish si e re.': 'Forget this device? Its block, fixed address and learned IP are removed; it connects again as new.', 'Emri': 'Name', 'Prodhuesi': 'Vendor', 'Lidhja': 'Connection', 'Adresa IP': 'IP address', 'Rrjeti Wi-Fi': 'Wi-Fi network',
  'Përvoja': 'Experience', 'Shkarkim': 'Down', 'Ngarkim': 'Up', 'Përdorimi': 'Usage', 'Pa emër': 'Unknown', 'MAC private': 'Private MAC',
  'Shkarkimi dhe ngarkimi tregojnë shpejtësinë e tanishme dhe rifreskohen çdo 5 sekonda.': 'Down and Up show the current speed and refresh every 5 seconds.', "IP-të s'shihen ende: diagnoza": "IPs not seen yet: diagnosis", 'Sistemi dhe shëndeti': 'System & Health', 'Çfarë ka të re': "What's new", 'Versioni aktual': 'Current version', 'Shëndeti': 'Health', 'Hapësira': 'Storage', 'Lidhjet': 'Connections', 'Klientët Wi-Fi': 'Wi-Fi Clients', 'Paneli i pasëm': 'Back panel', 'Ndryshimet': 'Changelog', "Ndryshimet s'u lexuan": "Couldn't read the changelog", 'Konfirmo': 'Confirm',
  'Fjalëkalimi i root': 'Root password', 'Fjalëkalimi është gabim': 'Wrong password', 'Fjalëkalimi i root kërkohet': 'The root password is required',
  'Pa këtë, pajisja kthehet në cilësimet e fabrikës. Për ta fikur kërkohet fjalëkalimi i root.': 'Without this the device goes back to factory settings. Turning it off asks for the root password.', 'Aktuale': 'Current', 'Interneti vjen me kabllo te WAN; pajisja bën rrjetin e vet.': 'Internet comes by cable to WAN; the device makes its own network.',
  'Lidhet me kabllo te ruteri kryesor dhe jep Wi-Fi.': 'Connects by cable to the main router and gives Wi-Fi.', 'Merr Wi-Fi nga ruteri kryesor dhe e zgjeron.': 'Takes Wi-Fi from the main router and extends it.',
  'Interneti vjen me Wi-Fi nga ofruesi; pajisja bën rrjetin e vet.': 'Internet comes over Wi-Fi from the provider; the device makes its own network.', 'Merr Wi-Fi dhe e jep me kabllo te pajisjet.': 'Takes Wi-Fi and gives it by cable to devices.',
  'Po kontrollohet…': 'Checking…', 'Kontrollo online': 'Check online', 'Shkarko përditësimin': 'Download update', 'Nga skedari': 'From file', 'Cilësimet e Wi-Fi': 'Wi-Fi Settings', 'WireGuard': 'WireGuard', 'Asnjë hyrje ende.': 'No entries yet.', 'Shtyp WPS te pajisja brenda 2 minutave': 'Press WPS on the device within 2 minutes',
  'Statike': 'Static', 'Dinamike': 'Dynamic', 'Lease': 'Lease', 'Riemërto': 'Rename', 'Fikso IP': 'Pin IP',
  'Shkruaj emrin e pajisjes (bosh = hiqe)': 'Enter device nickname (empty = clear)', 'Emri u ruajt': 'Name saved', 'IP statike u fiksua': 'Static IP pinned',
  // messages
  'U ruajt dhe u zbatua': 'Saved and applied', 'U zbatua dhe u konfirmua': 'Applied and confirmed', 'U ruajt': 'Saved', 'U hoq': 'Removed', 'U shtua': 'Added', 'U ndryshua': 'Changed',
  'U ruajt (prototip: s\'dërgohet asgjë)': 'Saved', 'Seanca mbaroi': 'Session expired', 'Wi-Fi 2.4G u ruajt': 'Wi-Fi 2.4G saved', 'Wi-Fi 5G u ruajt': 'Wi-Fi 5G saved',
  'Smart Connect u zbatua': 'Smart Connect applied', 'VLAN-et u zbatuan dhe u konfirmuan': 'VLANs applied and confirmed', 'Mënyra u ndryshua': 'Mode changed', 'U lidh me rrjetin': 'Connected to the network',
  'Fjalëkalimi u ndryshua': 'Password changed', 'Fjalëkalimi nuk u ndryshua': 'The password was not changed', 'Fjalëkalimi duhet 8–64 shenja': 'The password must be 8–64 characters',
  'Fjalëkalimet s\'përputhen': 'The passwords do not match', 'Pajisja po riniset': 'The device is restarting', 'Pajisja po kthehet në fabrikë': 'The device is returning to factory state',
  'Shëno konfirmimin së pari': 'Tick the confirmation first', 'DMZ u ruajt': 'DMZ saved', 'LAN u ruajt': 'LAN saved', 'Rrjeti i mysafirëve u ruajt': 'Guest network saved',
  'SSID u shtua': 'SSID added', 'Serveri VPN u ruajt': 'VPN server saved', 'Klienti u shtua': 'Client added', 'Klienti u hoq': 'Client removed', 'Klienti VPN u ruajt': 'VPN client saved',
  'Backup-i u shkarkua': 'Backup downloaded', 'Cilësimet u rikthyen; pajisja po riniset': 'Settings restored; the device is restarting', 'Profili u hoq': 'Profile removed', 'Profili u shtua': 'Profile added',
  'Filtri u ruajt': 'Filter saved', 'Filtri i domeneve u ruajt': 'Domain filter saved', 'Orari i Wi-Fi u ruajt': 'Wi-Fi schedule saved', 'Rinisja me orar u ruajt': 'Timed reboot saved',
  'Kontrolli i internetit u ruajt': 'Online detection saved', 'TTL u ruajt': 'TTL saved', 'Kufiri u hoq': 'Limit removed', 'Kufiri u shtua': 'Limit added', 'ALG u ruajt': 'ALG saved',
  'IPv6 u ruajt': 'IPv6 saved', 'VLAN i internetit u ruajt': 'Internet VLAN saved', 'Porta u ndryshua': 'Port changed', 'WPS u ruajt': 'WPS saved', 'LED-et u ndryshuan': 'LEDs changed',
  'Administrimi u ruajt': 'Administration saved', 'Ora u ruajt': 'Time saved', 'Ora u vendos': 'Time set', 'Firewall u ruajt': 'Firewall saved', 'Klienti VPN u ruajt_': 'VPN client saved',
  'OpenVPN u ndez': 'OpenVPN on', 'OpenVPN u fik': 'OpenVPN off', 'Serveri OpenVPN u ruajt': 'OpenVPN server saved', 'Skedari .ovpn u shkarkua': '.ovpn file downloaded',
  'Serveri L2TP u ruajt': 'L2TP server saved', 'Serveri PPTP u ruajt': 'PPTP server saved', 'ZeroTier u ruajt': 'ZeroTier saved', 'IPSec u ruajt': 'IPSec saved', 'Captive Portal u ruajt': 'Captive Portal saved',
  'IGMP u ruajt': 'IGMP saved', 'Pajisja u shtua': 'Device added', 'Paketa e zgjimit u dërgua': 'Wake packet sent', 'Pajisja u bllokua': 'Device blocked', 'Pajisja u zhbllokua': 'Device unblocked',
  'Klienti u shkëput (mund të lidhet përsëri)': 'Client disconnected (it may reconnect)', 'Serveri VPN u ruajt_': 'VPN server saved',
  'MAC e pavlefshme': 'Invalid MAC', 'Ora duhet HH:MM': 'Time must be HH:MM', 'Zgjidh të paktën një ditë': 'Choose at least one day', 'Zgjidh ditët': 'Choose the days',
  'Zgjidh skedarin e backup-it': 'Choose the backup file', 'Zgjidh skedarin e firmware-it': 'Choose the firmware file', 'Zgjidh skedarin .ovpn': 'Choose the .ovpn file',
  'Shkruaj emrin e SSID-it': 'Enter the SSID name', 'Fjalëkalimi duhet 8–63 shenja': 'The password must be 8–63 characters', 'Shkruaj IP-në publike ose domenin': 'Enter the public IP or domain',
  'Shkruaj emrin dhe adresën': 'Enter the name and address', 'Plotëso të gjitha fushat e klientit': 'Fill in all client fields', 'Plotëso serverin dhe përdoruesin': 'Fill in the server and user name',
  'Ndize dhe ruaje serverin së pari': 'Turn on and save the server first', 'Shpejtësitë duhet > 0': 'Rates must be > 0', 'Porta 1024–65535': 'Port 1024–65535', 'Porta duhet 1–65535': 'Port must be 1–65535',
  'VLAN ID 1–4094': 'VLAN ID 1–4094', 'Adresa dhe gateway IPv6 duhen': 'IPv6 address and gateway are needed', 'Shkruaj adresën AFTR/BR nga ofruesi': 'Enter the AFTR/BR address from your ISP',
  'Network ID ka 16 shifra hex': 'The network ID has 16 hex digits', 'Plotëso gateway-n dhe nënrrjetet (a.b.c.0/24)': 'Fill in the gateway and subnets (a.b.c.0/24)', 'PSK duhet të paktën 8 shenja': 'The PSK needs at least 8 characters',
  'Shkruaj përsëri fjalëkalimet e përdoruesve': 'Enter the users\' passwords again', 'Fjalëkalimi 8–64 shenja': 'Password 8–64 characters', 'adresë IPv4 e pavlefshme': 'invalid IPv4 address',
  'Jep një ID 2–4094 që s\'ekziston': 'Enter an ID 2–4094 that does not exist yet', 'Pajisja s\'u përgjigj; ndryshimi do të kthehet vetë': 'The device did not answer; the change will roll back by itself',
  'Imazhi është i vlefshëm për këtë pajisje': 'The image is valid for this device', 'Po instalohet… mos e fik pajisjen.': 'Installing… do not power off the device.',
  'Duke shkruar firmware-in…': 'Writing firmware image…', 'Pajisja po riniset…': 'Rebooting router…',
  'Duke pritur rilidhjen e KullaOS…': 'Waiting for KullaOS to come back online…', 'KullaOS u rikthye — po rifreskohet…': 'KullaOS is back online — reloading…',
  'S\'u gjet radio Wi-Fi': 'No Wi-Fi radio found', 'WPS s\'është ndezur te asnjë Wi-Fi': 'WPS is not on for any Wi-Fi', 'LED-et s\'u ndryshuan': 'The LEDs did not change', 'Ora s\'u vendos': 'The time was not set',
  'Ora duhet YYYY-MM-DD HH:MM': 'Time must be YYYY-MM-DD HH:MM', 'Shkruaj adresën': 'Enter the address',
  'OpenVPN, L2TP, PPTP, ZeroTier dhe IPSec: te „Serverët VPN", „Klientët VPN", „ZeroTier" dhe „IPSec".': 'OpenVPN, L2TP, PPTP, ZeroTier and IPSec: under "VPN Servers", "VPN Clients", "ZeroTier" and "IPSec".',
  "– → pa tag → me tag. Wi-Fi s'mund të jetë „me tag\". Në mënyrën ruter porta WAN është për internetin dhe nuk hyn në VLAN. Zbatohet me kthim automatik pas 90 s nëse faqja s'e konfirmon.": "– → untagged → tagged. Wi-Fi can't be tagged. In router mode the WAN port is for the internet and is not in a VLAN. Applied with an automatic rollback after 90 s unless this page confirms it.",
  "– → pa tag → me tag. Wi-Fi s'mund të jetë „me tag\". Zbatohet me kthim automatik pas 90 s nëse faqja s'e konfirmon.": "– → untagged → tagged. Wi-Fi can't be tagged. Applied with an automatic rollback after 90 s unless this page confirms it.",
};
// texts with numbers or names in them
const EN_RX = [
  [/^Ka version të ri: (\S+(?: \S+)*?)(\n[\s\S]*)?$/, m => `A new version is available: ${m[1]}${m[2] || ""}`], [/^Je në versionin më të ri \((.+)\)\.$/, m => `You have the latest version (${m[1]}).`],
  [/^Po shkarkohet…$/, () => 'Downloading…'], [/^(.+) u shkarkua dhe u kontrollua \((.+) MB\)\. Shtyp Instalo\.$/, m => `${m[1]} was downloaded and verified (${m[2]} MB). Press Install.`],
  [/^Shkarkimi dështoi: (.*)$/, m => `Download failed: ${m[1]}`], [/^Kontrolli online dështoi: (.*)$/, m => `Online check failed: ${m[1]}`], [/^Backup-i s'u pranua: (.*)$/, m => `The backup was not accepted: ${m[1]}`],
  [/^Mënyra: (.+)$/, m => `Mode: ${tr(m[1])}`], [/^Vetëm në mënyrën (.+)$/, m => `Only in ${tr(m[1])} mode`],
  [/^Kjo faqe është vetëm në mënyrën (.+)\. Mënyra ndryshohet te Konfigurimi i shpejtë\.$/, m => `This page is only in ${tr(m[1])} mode. Change the mode under Quick Setup.`],
  [/^(\d+) klientë$/, m => `${m[1]} clients`], [/^(.+) · (\d+) klientë$/, m => `${m[1]} · ${m[2]} clients`], [/^(\d+) ditë (\d+) orë (\d+) min$/, m => `${m[1]}d ${m[2]}h ${m[3]}m`],
  [/^(\d+) orë (\d+) min$/, m => `${m[1]}h ${m[2]}m`], [/^(\d+)% e (\d+) MB$/, m => `${m[1]}% of ${m[2]} MB`], [/^(\d+) rrjete të ndezura$/, m => `${m[1]} networks on`],
  [/^(\d+) të njohura$/, m => `${m[1]} known`], [/^Asnjë (.+) ende\.$/, m => `No ${tr(m[1])} yet.`], [/^Shto (.+)$/, m => `Add ${tr(m[1])}`],
  [/^VLAN (.+)$/, m => `VLAN ${m[1].replace('(tag)', '(tagged)')}`], [/^(.+): (.+)$/, m => EN[m[1]] ? `${EN[m[1]]}: ${tr(m[2])}` : null],
  [/^Po ngarkohet (.+)…$/, m => `Uploading ${m[1]}…`], [/^Imazhi është i vlefshëm për këtë pajisje \((.+)\)\.$/, m => `The image is valid for this device (${m[1]}).`],
  [/^Ngarkimi dështoi \((\d+)\)$/, m => `Upload failed (${m[1]})`], [/^Backup-i dështoi \((\d+)\)$/, m => `Backup failed (${m[1]})`], [/^S'u lexua: (.+)$/, m => `Could not read: ${m[1]}`],
  [/^U lidh me (.+)$/, m => `Connected to ${m[1]}`], [/^(.+) është „pa tag" në më shumë se një VLAN$/, m => `${m[1]} is untagged in more than one VLAN`],
  [/^VLAN (\d+) s'ka asnjë portë$/, m => `VLAN ${m[1]} has no port`], [/^Imazhi u refuzua:/, () => 'The image was refused:'],
  [/^(\d+) min$/, m => `${m[1]} min`], [/^Paketa e zgjimit u dërgua$/, () => 'Wake packet sent'], [/^Trafiku në kohë reale \((.+)\)$/, m => `Live Traffic (${m[1]})`],
];
const EN_WORDS = { 'rregull': 'rule', 'rrugë': 'route', 'lidhje': 'binding', 'MAC e bllokuar': 'blocked MAC', 'IP e bllokuar': 'blocked IP', 'pajisje': 'device', 'klient': 'client', 'SSID shtesë': 'extra SSIDs', 'profil': 'profile', 'kufi': 'limit', 'hyrje': 'entries' };
function tr(s) {
  if (getLang() !== 'en' || !s) return s;
  const t = s.trim(); if (!t) return s;
  if (EN[t] !== undefined) return s.replace(t, EN[t]);
  if (EN_WORDS[t]) return EN_WORDS[t];
  for (const [rx, f] of EN_RX) { const m = rx.exec(t); if (m) { const r = f(m); if (r) return s.replace(t, r); } }
  return s;
}
// translates everything under root that is drawn as text, placeholders and titles
function translate(root) {
  if (getLang() !== 'en' || !root) return;
  const w = document.createTreeWalker(root, NodeFilter.SHOW_TEXT); const nodes = [];
  let n; while ((n = w.nextNode())) if (n.parentElement && !['SCRIPT', 'STYLE', 'PRE', 'TEXTAREA'].includes(n.parentElement.tagName)) nodes.push(n);
  for (const x of nodes) { const v = tr(x.textContent); if (v !== x.textContent) x.textContent = v; }
  root.querySelectorAll('[placeholder],[title]').forEach(e => { if (e.placeholder) e.placeholder = tr(e.placeholder); if (e.title) e.title = tr(e.title); });
  document.documentElement.lang = 'en';
}
// every change of the page is translated (pages, toasts, the login)
(function () {
  const go = () => translate(document.body);
  const ob = new MutationObserver(() => { ob.disconnect(); go(); ob.observe(document.body, { childList: true, subtree: true, characterData: true }); });
  document.addEventListener('DOMContentLoaded', () => { go(); ob.observe(document.body, { childList: true, subtree: true, characterData: true }); });
})();
