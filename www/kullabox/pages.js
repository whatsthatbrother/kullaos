// KullaBox UI: the pages, each bound to OpenWrt's own settings (uci) or to the kullabox rpcd plugin.
'use strict';
const MODES = { router: 'Ruter Wi-Fi', ap: 'Pikë hyrjeje (AP)', ext: 'Zgjerues', wisp: 'WISP', client: 'Klient' };
const RT = ['router', 'wisp'], ALL = Object.keys(MODES);
let mode = 'router', page = 'gjendja', sub = null;
let renderSeq = 0, pendingScrollTop = false;
const $ = s => document.querySelector(s);
function toast(t) { const e = $('#toast'); e.textContent = t; e.hidden = false; clearTimeout(toast.h); toast.h = setTimeout(() => e.hidden = true, 2800); }
const ICON = k => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${(window.ICONS || {})[k] || '<circle cx="12" cy="12" r="8"/>'}</svg>`;
const ENC = [['sae-mixed', 'WPA2/WPA3-PSK'], ['psk2', 'WPA2-PSK'], ['sae', 'WPA3-SAE'], ['none', 'Pa fjalëkalim']];
const pw = v => (v.length < 8 || v.length > 63) ? 'duhet 8–63 shenja' : '';
const ip4 = v => /^(\d{1,3}\.){3}\d{1,3}$/.test(v) && v.split('.').every(x => +x < 256) ? '' : 'adresë IPv4 e pavlefshme';

/* ---------------- forms bound to uci, by page key ---------------- */
const FORMS = {
  wanmode: () => [
    { l: 'Protokolli', p: 'network.wan.proto', t: 'sel', o: [['dhcp', 'DHCP'], ['pppoe', 'PPPoE'], ['static', 'IP statike'], ['l2tp', 'L2TP'], ['pptp', 'PPTP']] },
    { l: 'Përdoruesi (PPPoE/L2TP/PPTP)', p: 'network.wan.username', t: 'text' },
    { l: 'Fjalëkalimi', p: 'network.wan.password', t: 'pass' },
    { l: 'Serveri (L2TP/PPTP)', p: 'network.wan.server', t: 'text' },
    { l: 'IP (statike)', p: 'network.wan.ipaddr', t: 'text', ph: '203.0.113.10' },
    { l: 'Maska', p: 'network.wan.netmask', t: 'text', ph: '255.255.255.0' },
    { l: 'Gateway', p: 'network.wan.gateway', t: 'text' },
    { l: 'DNS', p: 'network.wan.dns', t: 'text', list: true, ph: '1.1.1.1 9.9.9.9' },
    { l: 'MTU', p: 'network.wan.mtu', t: 'num', ph: '1500' },
    { l: 'Emri i hostit', p: 'network.wan.hostname', t: 'text', ph: 'opsionale' },
    { l: 'Klonimi i MAC', p: 'network.wan.macaddr', t: 'text', ph: 'aa:bb:cc:dd:ee:ff' }],
  dhcp: () => [
    { l: 'Serveri DHCP', p: 'dhcp.lan.ignore', t: 'bool', inv: true, def: '0' },
    { l: 'Fillimi (numri)', p: 'dhcp.lan.start', t: 'num', def: '100' },
    { l: 'Sa adresa', p: 'dhcp.lan.limit', t: 'num', def: '150' },
    { l: 'Koha e lease', p: 'dhcp.lan.leasetime', t: 'sel', o: [['12h', '12 orë'], ['1d', '1 ditë'], ['1h', '1 orë']], def: '12h' },
    { l: 'DNS për klientët', p: 'dhcp.lan.dhcp_option', t: 'text', list: true, ph: '6,1.1.1.3' }],
  dns: () => [
    { l: 'Mbrojtja nga rebind', p: 'dhcp.@dnsmasq[0].rebind_protection', t: 'bool', def: '1' },
    { l: 'Serverët DNS', p: 'dhcp.@dnsmasq[0].server', t: 'text', list: true, ph: '1.1.1.3 1.0.0.3' },
    { l: 'Mos përdor DNS-in e ofruesit', p: 'network.wan.peerdns', t: 'bool', inv: true, def: '1' }],
  upnp: () => [{ l: 'UPnP', p: 'upnpd.config.enabled', t: 'bool', def: '0' }],
  igmp: () => [{ l: 'IGMP snooping', p: 'network.@device[0].igmp_snooping', t: 'bool', def: '0' }],
  time: () => [
    { l: 'Zona kohore', p: 'system.@system[0].zonename', t: 'sel', o: [['Europe/Belgrade', 'Europe/Belgrade (UTC+1)'], ['Europe/Tirane', 'Europe/Tirane'], ['Europe/London', 'Europe/London'], ['UTC', 'UTC']], def: 'UTC' },
    { l: 'Ora nga interneti (NTP)', p: 'system.ntp.enabled', t: 'bool', def: '1' }],
  ddns: () => [
    { l: 'Ndezur', p: 'ddns.myddns_ipv4.enabled', t: 'bool', def: '0' },
    { l: 'Ofruesi', p: 'ddns.myddns_ipv4.service_name', t: 'sel', o: [['no-ip.com', 'no-ip.com'], ['dyn.com', 'dyn.com'], ['duckdns.org', 'duckdns.org']] },
    { l: 'Domeni', p: 'ddns.myddns_ipv4.lookup_host', t: 'text', ph: 'shtepia.ddns.net' },
    { l: 'Përdoruesi', p: 'ddns.myddns_ipv4.username', t: 'text' },
    { l: 'Fjalëkalimi', p: 'ddns.myddns_ipv4.password', t: 'pass' },
    { l: 'Kontrolli çdo (min)', p: 'ddns.myddns_ipv4.check_interval', t: 'num', def: '10' }],
  hostname: () => [{ l: 'Emri i pajisjes', p: 'system.@system[0].hostname', t: 'text' }],
  admin: () => [
    { l: 'Vetëm HTTPS', p: 'uhttpd.main.redirect_https', t: 'bool', def: '0' }],
};
const SHARED = ['disabled', 'ssid', 'encryption', 'key', 'hidden', 'isolate', 'ieee80211r', 'ieee80211w', 'sae_pwe', 'mobility_domain', 'ft_over_ds', 'ft_psk_generate_local', 'dtim_period', 'multicast_to_unicast', 'disassoc_low_ack', 'wnm_sleep_mode', 'rssi_reject_assoc_rssi', 'rssi_ignore_probe_request'];
function wifiFields(r, b, smart) {
  const ch = b === '2.4G'
    ? [['auto', 'Automatik'], ['1', '1 (recommended)'], '2', '3', '4', '5', ['6', '6 (recommended)'], '7', '8', '9', '10', ['11', '11 (recommended)'], '12', '13']
    : [['auto', 'Automatik'], '36', '40', '44', '48', ['52', '52 (DFS)'], ['56', '56 (DFS)'], ['60', '60 (DFS)'], ['64', '64 (DFS)'], ['100', '100 (DFS)'], ['104', '104 (DFS)'], ['108', '108 (DFS)'], ['112', '112 (DFS)'], ['116', '116 (DFS)'], ['132', '132 (DFS)'], ['136', '136 (DFS)'], ['140', '140 (DFS)'], '149', '153', '157', '161'];
  const hm = b === '2.4G' ? [['HE20', '802.11ax · 20 MHz'], ['HE40', '802.11ax · 40 MHz'], ['HT20', '802.11n · 20 MHz'], ['HT40', '802.11n · 40 MHz']]
    : [['HE80', '802.11ax · 80 MHz'], ['HE160', '802.11ax · 160 MHz'], ['HE40', '802.11ax · 40 MHz'], ['HE20', '802.11ax · 20 MHz'], ['VHT80', '802.11ac · 80 MHz'], ['VHT40', '802.11ac · 40 MHz'], ['HT40', '802.11n · 40 MHz']];
  return [
    { l: 'Brezi i ndezur', p: `wireless.radio${r}.disabled`, t: 'bool', inv: true, def: '0' },
    { l: 'Rrjeti Wi-Fi i ndezur', p: `wireless.default_radio${r}.disabled`, t: 'bool', inv: true, def: '0' },
    { l: 'SSID', p: `wireless.default_radio${r}.ssid`, t: 'text' },
    { l: 'Enkriptimi', p: `wireless.default_radio${r}.encryption`, t: 'sel', o: ENC },
    { l: 'Fjalëkalimi', p: `wireless.default_radio${r}.key`, t: 'pass', check: v => v ? pw(v) : '' },
    { l: 'Kanali', p: `wireless.radio${r}.channel`, t: 'sel', o: ch },
    { l: 'Mode dhe gjerësia', p: `wireless.radio${r}.htmode`, t: 'sel', o: hm },
    { l: 'Fuqia (dBm, bosh = maks.)', p: `wireless.radio${r}.txpower`, t: 'num' },
    { l: 'Shteti', p: `wireless.radio${r}.country`, t: 'sel', o: [['XK', 'Kosova'], ['AL', 'Shqipëria'], ['DE', 'Gjermania'], ['US', 'SHBA']], def: 'XK' },
    { l: 'Klientë maksimum', p: `wireless.default_radio${r}.maxassoc`, t: 'num' },
    { l: 'Rrjet i fshehur', p: `wireless.default_radio${r}.hidden`, t: 'bool', def: '0' },
    { l: 'Ndaj klientët', p: `wireless.default_radio${r}.isolate`, t: 'bool', def: '0' },
    { l: '802.11r (roaming i shpejtë)', p: `wireless.default_radio${r}.ieee80211r`, t: 'bool', def: '0' }]
    .filter(f => !(smart && r === 1 && f.p.startsWith('wireless.default_radio') && SHARED.includes(f.p.split('.').pop())));
}
function wifiAdvFields(r, b, smart) {
  const radioF = [
    { l: 'Densiteti i qelizës', p: `wireless.radio${r}.cell_density`, t: 'sel', o: [['0', 'Fikur'], ['1', 'Normal'], ['2', 'I lartë'], ['3', 'Shumë i lartë']], def: '1' },
    { l: 'Drejtësia e kohës së ajrit (Airtime)', p: `wireless.radio${r}.airtime_mode`, t: 'sel', o: [['0', 'Fikur'], ['1', 'Stacionet'], ['2', 'TX/RX'], ['3', 'Gjithë']], def: '0' },
    { l: 'Ngjyra BSS (Wi-Fi 6 OBSS PD)', p: `wireless.radio${r}.he_bss_color`, t: 'num', ph: b === '2.4G' ? '13' : '37' },
    ...(b === '5G' ? [{ l: 'Radar në sfond (Zero-Wait DFS)', p: `wireless.radio${r}.enable_background_radar`, t: 'bool', def: '1' }] : []),
  ];
  const ifaceF = (smart && r === 1) ? [] : [
    { l: 'Mbrojtja e kornizave (802.11w PMF)', p: `wireless.default_radio${r}.ieee80211w`, t: 'sel', o: [['0', 'Fikur'], ['1', 'Opsionale'], ['2', 'E detyrueshme']], def: '1' },
    { l: 'Pragu minimal i sinjalit (Min-RSSI)', p: `wireless.default_radio${r}.rssi_reject_assoc_rssi`, t: 'sel', o: [['', 'Fikur'], ['-75', '-75 dBm (Agresiv)'], ['-78', '-78 dBm (I balancuar)'], ['-82', '-82 dBm (I butë)'], ['-85', '-85 dBm (Minimal)']], def: '' },
    { l: 'Injoro probe nën (dBm)', p: `wireless.default_radio${r}.rssi_ignore_probe_request`, t: 'sel', o: [['', 'Fikur'], ['-80', '-80 dBm'], ['-84', '-84 dBm'], ['-88', '-88 dBm']], def: '' },
    { l: 'Periudha DTIM', p: `wireless.default_radio${r}.dtim_period`, t: 'num', def: '2' },
    { l: 'Multicast në Unicast', p: `wireless.default_radio${r}.multicast_to_unicast`, t: 'bool', def: '0' },
    { l: 'Shkëput në sinjal/ACK të dobët', p: `wireless.default_radio${r}.disassoc_low_ack`, t: 'bool', def: '1' },
    { l: 'WNM Sleep Mode', p: `wireless.default_radio${r}.wnm_sleep_mode`, t: 'bool', def: '0' },
  ];
  return [...radioF, ...ifaceF];
}
const LISTS = {
  fwd: { config: 'firewall', type: 'redirect', title: 'rregull', filter: r => r.target !== 'SNAT' && r.name !== 'KullaBox-DMZ',
    cols: [['name', 'Emri'], ['proto', 'Protokolli'], ['src_dport', 'Porta e jashtme'], ['dest_ip', 'IP e brendshme'], ['dest_port', 'Porta e brendshme']],
    defaults: { src: 'wan', dest: 'lan', target: 'DNAT' },
    fields: [{ l: 'Emri', o: 'name', t: 'text' }, { l: 'Protokolli', o: 'proto', t: 'sel', o2: [['tcp', 'TCP'], ['udp', 'UDP'], ['tcp udp', 'TCP+UDP']] },
      { l: 'Porta e jashtme', o: 'src_dport', t: 'text' }, { l: 'IP e brendshme', o: 'dest_ip', t: 'text', check: ip4 }, { l: 'Porta e brendshme', o: 'dest_port', t: 'text' }] },
  route: { config: 'network', type: 'route', title: 'rrugë',
    cols: [['interface', 'Ndërfaqja'], ['target', 'Destinacioni'], ['netmask', 'Maska'], ['gateway', 'Gateway']],
    fields: [{ l: 'Ndërfaqja', o: 'interface', t: 'sel', o2: [['lan', 'LAN'], ['wan', 'WAN']] }, { l: 'Destinacioni', o: 'target', t: 'text', check: ip4 },
      { l: 'Maska', o: 'netmask', t: 'text', check: ip4 }, { l: 'Gateway', o: 'gateway', t: 'text', check: ip4 }] },
  bind: { config: 'dhcp', type: 'host', title: 'lidhje',
    cols: [['name', 'Emri'], ['mac', 'MAC'], ['ip', 'IP']],
    fields: [{ l: 'Emri', o: 'name', t: 'text' }, { l: 'MAC', o: 'mac', t: 'text' }, { l: 'IP', o: 'ip', t: 'text', check: ip4 }] },
  macf: { config: 'firewall', type: 'rule', title: 'MAC e bllokuar', filter: r => (r.name || '').startsWith('KB-MAC'),
    cols: [['src_mac', 'MAC'], ['name', 'Emri']], defaults: { src: 'lan', dest: 'wan', target: 'REJECT' }, prefix: 'KB-MAC ',
    fields: [{ l: 'Emri', o: 'name', t: 'text' }, { l: 'MAC', o: 'src_mac', t: 'text' }] },
  ipf: { config: 'firewall', type: 'rule', title: 'IP e bllokuar', filter: r => (r.name || '').startsWith('KB-IP'),
    cols: [['src_ip', 'IP'], ['dest_port', 'Porta'], ['name', 'Emri']], defaults: { src: 'lan', dest: 'wan', target: 'REJECT' }, prefix: 'KB-IP ',
    fields: [{ l: 'Emri', o: 'name', t: 'text' }, { l: 'IP', o: 'src_ip', t: 'text', check: ip4 }, { l: 'Porta (opsionale)', o: 'dest_port', t: 'text' }] },
  wol: { config: 'etherwake', type: 'target', title: 'pajisje',
    cols: [['name', 'Emri'], ['mac', 'MAC']], defaults: { enabled: '1' },
    fields: [{ l: 'Emri', o: 'name', t: 'text' }, { l: 'MAC', o: 'mac', t: 'text' }] },
};

/* ---------------- menus (as Cudy's) ---------------- */
// [key, label, icon, modes, isNew]
const GEN = [['wanmode', 'Mënyra e WAN', 'wan', ['router']], ['wisp', 'WISP', 'scan', ['wisp']], ['uplink', 'Rrjeti burim', 'scan', ['ext', 'client']],
  ['wireless', 'Wi-Fi', 'wifi', ALL], ['ssids', 'SSID shtesë me VLAN', 'ssid', ALL, 1], ['vpn', 'VPN', 'vpn', RT], ['firmware', 'Firmware', 'fwup', ALL]];
const ADV = {
  'Rrjeti': [['vlan', 'VLAN dhe portat', 'net', ALL, 1], ['lan', 'LAN', 'lan', ALL], ['guest', 'Rrjeti i mysafirëve', 'guest', RT], ['dhcp', 'Serveri DHCP', 'dhcp', ALL],
    ['igmp', 'IGMP', 'igmp', ALL], ['dns', 'DNS i personalizuar', 'dns', RT], ['ddns', 'DDNS', 'ddns', RT], ['route', 'Rrugët statike', 'route', RT],
    ['fwd', 'Port forwards', 'fwd', RT], ['dmz', 'DMZ', 'dmz', RT], ['wol', 'Wake on LAN', 'wol', ALL], ['upnp', 'UPnP', 'upnp', RT]],
  'Siguria': [['macf', 'Filtri MAC', 'mac', RT], ['ipf', 'Filtri IP', 'ipf', RT], ['bind', 'IP/MAC Binding', 'bind', RT]],
  'Sistemi': [['time', 'Ora e sistemit', 'time', ALL], ['hostname', 'Emri i pajisjes', 'admin', ALL], ['acct', 'Fjalëkalimi i admin-it', 'acct', ALL], ['admin', 'Administrimi', 'admin', ALL],
    ['backup', 'Backup / Rikthim', 'backup', ALL], ['firmware', 'Firmware', 'fwup', ALL], ['reboot', 'Rinisja', 'reboot', ALL], ['reset', 'Rikthim në fabrikë', 'reset', ALL]]
};
const DIAG = [['ping', 'Ping', 'check'], ['traceroute', 'Traceroute', 'route'], ['nslookup', 'Nslookup', 'dns'], ['syslog', 'Regjistri i sistemit', 'log']];
const TITLE = Object.fromEntries([...GEN, ...Object.values(ADV).flat(), ...DIAG].map(x => [x[0], x[1]]));

const tabsFor = () => [['gjendja', 'Gjendja e sistemit'], ['shpejt', 'Konfigurimi i shpejtë'], ['cilesimet', 'Cilësimet e përgjithshme'], ['avancuara', 'Cilësimet e avancuara'], ['diagnostike', 'Mjetet e diagnostikës']];
// pages of another mode stay visible, greyed out, with the mode they need
const tiles = list => `<div class="icons">${list.map(([k, l, ic, ms, nw, no]) => { const off = !(ms || ALL).includes(mode); return `<button class="tile${nw ? ' new' : ''}${no || off ? ' no' : ''}" ${off ? `data-needmode="${(ms || ALL).includes('router') ? 'router' : ms[0]}" title="Vetëm në mënyrën ${MODES[(ms || ALL).includes('router') ? 'router' : ms[0]]}"` : `data-sub="${k}"`}><span class="ic">${ICON(ic)}</span>${l}</button>`; }).join('')}</div>`;
// back to the menu the page came from (a group such as Wi-Fi or VPN, or the tab)
const back = (p, g) => `<button class="back" data-back="${p}"${g ? ` data-backsub="${g}"` : ''}>← Kthehu</button>`;
function go(p, s) { page = p; sub = s || null; pendingScrollTop = true; render(); }

/* ---------------- pages ---------------- */
// Wi-Fi, IPv6, VPN and DHCP cards of the status page (as Cudy's System Status)
async function statusMore(ifsPre, hostsPre, wlPre, netPre, iwDevsPre) {
  const [wl, net, ifs, iwDevsR, hostsR] = await Promise.all([
    wlPre ? Promise.resolve(wlPre) : K.get('wireless'),
    netPre ? Promise.resolve(netPre) : K.get('network'),
    ifsPre ? Promise.resolve(ifsPre) : K.call('network.interface', 'dump').catch(() => ({})),
    iwDevsPre ? Promise.resolve(iwDevsPre) : K.call('iwinfo', 'devices').catch(() => ({})),
    hostsPre ? Promise.resolve({ hosts: hostsPre }) : K.plugin('hosts').catch(() => ({}))
  ]);
  const devs = (iwDevsR && iwDevsR.devices) || [];
  const entries = await Promise.all(devs.map(async d => {
    try { return [d, ((await K.call('iwinfo', 'assoclist', { device: d })).results || []).length]; }
    catch (e) { return [d, 0]; }
  }));
  const clients = Object.fromEntries(entries);
  const band = r => devs.filter(d => d.startsWith(r === 'radio0' ? 'phy0' : 'phy1')).reduce((a, d) => a + (clients[d] || 0), 0);
  const w = s => wl[s] || {}, on = s => wl[s] && w(s).disabled !== '1' && (wl[w(s).device] || {}).disabled !== '1';
  const wan6 = (ifs.interface || []).find(i => i.interface === 'wan6') || {};
  const a6 = [...(wan6['ipv6-address'] || []), ...(wan6['ipv6-prefix-assignment'] || [])].map(a => `${a.address}/${a.mask}`);
  const peers = Object.values(net).filter(s => s['.type'] === 'wireguard_wg0').length;
  const hosts = hostsR.hosts || {};
  const leases = Object.entries(hosts).filter(([, h]) => h.lease);
  return `<div class="grid" style="margin-top:14px">
    <div class="card"><h4>Wi-Fi</h4><dl class="kv"><dt>2.4 GHz</dt><dd>${on('default_radio0') ? `${esc(w('default_radio0').ssid)} · ${band('radio0')} klientë` : '<span class="pill offp">Fikur</span>'}</dd>
      <dt>5 GHz</dt><dd>${on('default_radio1') ? `${esc(w('default_radio1').ssid)} · ${band('radio1')} klientë` : '<span class="pill offp">Fikur</span>'}</dd>
      <dt>Mysafirët</dt><dd>${on('kb_guest0') || on('kb_guest1') ? '<span class="pill ok">Ndezur</span>' : '<span class="pill offp">Fikur</span>'}</dd></dl>
      <div class="row" style="margin-top:10px"><button class="btn ghost" data-sub-go="clients" data-go-p="cilesimet">Klientët Wi-Fi</button></div></div>
    <div class="card"><h4>IPv6 · VPN</h4><dl class="kv"><dt>IPv6</dt><dd>${a6.length ? esc(a6.join(', ')) : '–'}</dd>
      <dt>Serveri WireGuard</dt><dd>${net.wg0 && net.wg0.disabled !== '1' ? `<span class="pill ok">Ndezur</span> · ${peers} klientë` : '<span class="pill offp">Fikur</span>'}</dd>
      <dt>Klienti VPN</dt><dd>${(net.wgc && net.wgc.disabled !== '1') || (net.vpnc && net.vpnc.disabled !== '1') ? '<span class="pill ok">Ndezur</span>' : '<span class="pill offp">Fikur</span>'}</dd></dl></div>
    <div class="card"><h4>Lease-t DHCP</h4>${leases.length ? `<div class="scroll"><table><tr><th>Emri</th><th>IP</th><th>MAC</th></tr>${leases.map(([m, h]) => `<tr><td>${esc(h.name || '–')}</td><td>${esc(h.ip)}</td><td>${esc(m)}</td></tr>`).join('')}</table></div>` : '<p class="note">Asnjë lease (në AP adresat i jep ruteri kryesor).</p>'}</div>
    <div class="card" id="talkcard"><div class="row" style="justify-content:space-between;margin-bottom:8px"><h4 style="margin:0">${esc(tr('Top Talkers (Wi-Fi · 24h)'))}</h4><button class="btn ghost sm" type="button" id="talkrst">${esc(tr('Pastro'))}</button></div><div id="talkbody"><p class="note">${esc(tr('Duke lexuar…'))}</p></div></div></div>`;
}
function clearPageTimers() {
  for (const k of ['__panelT', '__trafficT', '__dashT', '__kbClT', '__evT']) { if (window[k]) { clearInterval(window[k]); window[k] = null; } }
  if (window.__upT) { clearTimeout(window.__upT); window.__upT = null; }
}
// the ports with their link and the VLANs each one carries (status page)
// The device's back panel (drawn after the WR3000): 4 antennas, WAN + LAN1-3 with a light each, WPS, RESET, POWER.
const PANEL_PORTS = ['wan', 'lan1', 'lan2', 'lan3'];
function panelSvg() {
  const jack = (i, name) => { const x = 254 + i * 62; return `<g class="pj" data-port="${name}">
    <rect x="${x}" y="146" width="54" height="44" rx="4" class="pj-box"/><rect x="${x + 7}" y="153" width="40" height="28" rx="2" class="pj-hole"/>
    <path d="M${x + 15} 181v5h24v-5" class="pj-hole"/>${[0, 1, 2, 3, 4, 5, 6, 7].map(k => `<rect x="${x + 11 + k * 4.2}" y="155" width="2" height="7" class="pj-pin"/>`).join('')}
    <circle cx="${x + 27}" cy="135" r="5" class="pj-led"/><text x="${x + 27}" y="211" class="pj-lbl">${name.toUpperCase()}</text></g>`; };
  const ant = (x, w, tilt) => `<path d="M${x} 112 L${x + tilt} 16 Q${x + tilt + w / 2} 4 ${x + tilt + w} 16 L${x + w} 112 Z" class="ant"/>`;
  const rowL = (y, k, id) => `<text x="38" y="${y}" class="oled-k">${k}</text><rect x="78" y="${y - 6}" width="76" height="5.5" rx="2.7" class="oled-tr"/><rect x="78" y="${y - 6}" width="0" height="5.5" rx="2.7" id="${id}_b" class="oled-fl ok"/><text x="222" y="${y}" id="${id}_v" class="oled-v">–</text>`;
  const rowR = (y, k, id, bar) => `<text x="658" y="${y}" class="oled-k">${k}</text>${bar ? `<rect x="706" y="${y - 6}" width="48" height="5.5" rx="2.7" class="oled-tr"/><rect x="706" y="${y - 6}" width="0" height="5.5" rx="2.7" id="${id}_b" class="oled-fl ok"/>` : ''}<text x="842" y="${y}" id="${id}_v" class="oled-v${id === 'ol_os' ? ' brand' : id === 'ol_mode' ? ' ok' : ''}">–</text>`;
  return `<svg viewBox="0 0 880 246" class="panel" role="img" aria-label="Paneli i pasëm">
    ${ant(28, 20, -5)}${ant(116, 42, 0)}${ant(722, 42, 0)}${ant(832, 20, 5)}
    <rect x="16" y="108" width="848" height="126" rx="14" class="body"/>
    <rect x="28" y="120" width="204" height="102" rx="8" class="oled-box"/>
    <circle cx="40" cy="131" r="2.6" class="pj-led on"/><text x="47" y="134" class="oled-hd">THERMAL // CORE</text>
    <line x1="36" y1="139" x2="224" y2="139" class="oled-line"/>
    ${rowL(152, 'CPU', 'ol_cpu')}${rowL(168, '2.4G', 'ol_w2')}${rowL(184, '5G', 'ol_w5')}${rowL(200, 'LOAD', 'ol_ld')}${rowL(216, 'RAM', 'ol_rm')}
    <rect x="244" y="120" width="256" height="102" rx="8" class="well"/>
    ${PANEL_PORTS.map((n, i) => jack(i, n)).join('')}
    <circle cx="530" cy="170" r="11" class="btn-wps"/><text x="530" y="211" class="pj-lbl">WPS</text>
    <circle cx="572" cy="170" r="3.5" class="pj-hole"/><text x="572" y="211" class="pj-lbl">RESET</text>
    <circle cx="616" cy="170" r="14" class="pj-box"/><circle cx="616" cy="170" r="6" class="pj-hole"/><circle cx="616" cy="135" r="5" class="pj-led on"/><text x="616" y="211" class="pj-lbl">POWER</text>
    <rect x="648" y="120" width="204" height="102" rx="8" class="oled-box"/>
    <circle cx="660" cy="131" r="2.6" class="oled-dot-brand"/><text x="667" y="134" class="oled-hd">KULLAOS // LIVE</text>
    <line x1="656" y1="139" x2="844" y2="139" class="oled-line"/>
    ${rowR(152, 'OS', 'ol_os')}${rowR(168, 'MODE', 'ol_mode')}${rowR(184, 'UP', 'ol_up')}${rowR(200, 'FLASH', 'ol_st', true)}${rowR(216, 'FLOWS', 'ol_ct')}
  </svg>`;
}
function oledPaint(d) {
  const setBar = (id, valTxt, pct, cls = 'ok') => {
    const v = document.getElementById(id + '_v'), b = document.getElementById(id + '_b');
    if (v) { v.textContent = valTxt; if (id !== 'ol_os' && id !== 'ol_mode' && id !== 'ol_up' && id !== 'ol_ct') v.setAttribute('class', 'oled-v ' + cls); }
    if (b) { b.setAttribute('width', String(Math.max(0, Math.min(1, pct)) * (id === 'ol_st' ? 48 : 76))); b.setAttribute('class', 'oled-fl ' + cls); }
  };
  const tCls = t => t == null ? 'ok' : t >= 85 ? 'hot' : t >= 70 ? 'warn' : 'ok';
  const pCls = p => p >= 85 ? 'hot' : p >= 65 ? 'warn' : 'ok';
  if ('cpu' in d) setBar('ol_cpu', d.cpu != null ? `${d.cpu.toFixed(0)}°C` : '–', d.cpu != null ? d.cpu / 100 : 0, tCls(d.cpu));
  if ('w2' in d) setBar('ol_w2', d.w2 != null ? `${d.w2.toFixed(0)}°C` : '–', d.w2 != null ? d.w2 / 100 : 0, tCls(d.w2));
  if ('w5' in d) setBar('ol_w5', d.w5 != null ? `${d.w5.toFixed(0)}°C` : '–', d.w5 != null ? d.w5 / 100 : 0, tCls(d.w5));
  if (d.load != null) { const lf = parseFloat(d.load) || 0; setBar('ol_ld', String(d.load), Math.min(1, lf / 2), lf >= 1.5 ? 'hot' : lf >= 0.8 ? 'warn' : 'ok'); }
  if (d.ramPct != null) setBar('ol_rm', `${d.ramPct}%`, d.ramPct / 100, pCls(d.ramPct));
  if (d.os) setBar('ol_os', d.os, 0, 'brand');
  if (d.modeLabel) setBar('ol_mode', d.modeLabel, 0, 'ok');
  if (d.uptime != null) {
    const s = +d.uptime || 0, dd = Math.floor(s / 86400), hh = Math.floor(s % 86400 / 3600), mm = Math.floor(s % 3600 / 60);
    setBar('ol_up', dd > 0 ? `${dd}d ${hh}h ${mm}m` : `${hh}h ${mm}m`, 0);
  }
  if (d.stTotal) { const sp = d.stUsed / d.stTotal; setBar('ol_st', `${(d.stUsed / 1024).toFixed(1)}/${(d.stTotal / 1024).toFixed(0)}M`, sp, pCls(sp * 100)); }
  if (d.ctCount != null) {
    const hTxt = d.hostsCount != null ? ` · ${d.hostsCount} dev` : (window.__hostsCnt != null ? ` · ${window.__hostsCnt} dev` : '');
    setBar('ol_ct', `${d.ctCount}${hTxt}`, 0);
  }
}
function panelPaintFromTick(portsObj) {
  const now = Date.now(), vl = window.__portVlans || {};
  window.__portPrev = window.__portPrev || {};
  for (const name of PANEL_PORTS) {
    const st = (portsObj || {})[name] || {};
    const up = !!st.up;
    let rate = '';
    const prev = window.__portPrev[name];
    if (up && prev && now > prev.t && st.rx != null) {
      const dt = Math.max(0.5, (now - prev.t) / 1000);
      const rxM = Math.max(0, (st.rx - prev.rx) * 8 / dt / 1e6);
      const txM = Math.max(0, (st.tx - prev.tx) * 8 / dt / 1e6);
      rate = `↓ ${rxM.toFixed(1)} ↑ ${txM.toFixed(1)} Mbps`;
    }
    if (st.rx != null) window.__portPrev[name] = { rx: st.rx, tx: st.tx, t: now };
    const err = (st.rxErr || 0) + (st.txErr || 0);
    const g = document.querySelector(`.pj[data-port="${name}"]`);
    if (g) g.querySelector('.pj-led').classList.toggle('on', up);
    const c = document.querySelector(`.pinfo[data-port="${name}"]`);
    if (c) c.innerHTML = `<b>${name.toUpperCase()}</b><span class="pill ${up ? 'ok' : 'offp'}">${up ? esc(st.speed || tr('lidhur')) : tr('pa kabllo')}</span>${rate ? `<span class="ptraf">${esc(rate)}</span>` : ''}${err > 0 ? `<span class="pill bad">ERR ${err}</span>` : ''}<span class="note">VLAN ${esc(vl[name] || '–')}</span>`;
  }
}
async function panelHtml() {
  let g; try { g = await vlanGet(); } catch (e) { return ''; }
  const inV = p => g.vlans.filter(v => v.ports[p.name]).map(v => `${v.vid}${v.ports[p.name] === 't' ? ' tag' : ''}`);
  window.__portVlans = Object.fromEntries(PANEL_PORTS.map(n => { const p = g.ports.find(x => x.name === n) || { name: n }; return [n, inV(p).join(' · ')]; }));
  return `<div class="card devpanel">${panelSvg()}<div class="pinfos">${PANEL_PORTS.map(n => `<div class="pinfo" data-port="${n}"></div>`).join('')}</div></div>`;
}
// Health: temperatures (CPU, each Wi-Fi radio), RAM, storage, connections
async function healthRows(ramPct, ramMB) {
  let h = {}; try { h = await K.plugin('health'); } catch (e) { /* plugin missing: RAM only */ }
  const bar = (pct, warn = 80) => `<span class="hbar"><i style="width:${Math.min(100, pct)}%" class="${pct >= warn ? 'hot' : ''}"></i></span>`;
  const temp = t => t == null ? '–' : `<span class="pill ${t >= 85 ? 'bad' : t >= 70 ? 'warnp' : 'ok'}">${t.toFixed(0)} °C</span>`;
  const st = h.storage || {}, stPct = st.total ? Math.round(100 * st.used / st.total) : 0;
  const ct = h.conntrack || {}, ctPct = ct.max ? Math.round(100 * ct.count / ct.max) : 0;
  return `<dt>CPU</dt><dd>${temp(h.cpu)}</dd>
    ${(h.wifi || []).map(w => `<dt>Wi-Fi ${esc(w.band)}</dt><dd>${temp(w.temp)}</dd>`).join('')}
    <dt>RAM</dt><dd>${bar(ramPct)} ${ramPct}% e ${ramMB} MB</dd>
    ${h.storage ? `<dt>Hapësira</dt><dd>${bar(stPct)} ${(st.used / 1024).toFixed(1)} / ${(st.total / 1024).toFixed(1)} MB</dd>` : ''}
    ${h.storage ? `<dt>Lidhjet</dt><dd>${bar(ctPct)} ${ct.count || 0} / ${ct.max || 0}</dd>` : ''}`;
}
async function portsSummary() {
  let g; try { g = await vlanGet(); } catch (e) { return ''; }
  const inV = p => g.vlans.filter(v => v.ports[p.name]).map(v => `${v.vid}${v.ports[p.name] === 't' ? ' (tag)' : ''}`);
  return `<h3>Portat dhe VLAN-et</h3><div class="ports">${g.ports.map(p => `<div class="port${p.up ? '' : ' down'}"><b>${esc(p.label)}</b><span class="led"></span>${esc(p.speed || (p.up ? 'lidhur' : 'pa kabllo'))}<div class="note" style="margin-top:4px">VLAN ${esc(inV(p).join(', ') || '–')}</div></div>`).join('')}</div>
    <div class="row"><button class="btn ghost" data-sub-go="vlan">Ndrysho VLAN-et dhe portat</button></div>`;
}
async function pStatus() {
  const [info, ifs, hostsR, about, health, gVlan, wl, net, iwDevsR] = await Promise.all([
    K.call('system', 'info'), K.call('network.interface', 'dump'),
    K.plugin('hosts').catch(() => ({})), K.plugin('about').catch(() => ({})),
    K.plugin('health').catch(() => ({})), vlanGet().catch(() => null),
    K.get('wireless').catch(() => ({})), K.get('network').catch(() => ({})),
    K.call('iwinfo', 'devices').catch(() => ({}))
  ]);
  const I = n => (ifs.interface || []).find(i => i.interface === n) || {};
  const wan = I('wan'), lan = I('lan');
  const a4 = i => (i['ipv4-address'] || [])[0]; const gw = i => ((i.route || []).find(r => r.target === '0.0.0.0') || {}).nexthop;
  const mem = info.memory || {}; const used = mem.total ? Math.round(100 * (mem.total - mem.available) / mem.total) : 0;
  const hosts = hostsR.hosts || {};
  window.__hostsCnt = Object.keys(hosts).length;
  const inV = p => gVlan ? gVlan.vlans.filter(v => v.ports[p.name]).map(v => `${v.vid}${v.ports[p.name] === 't' ? ' tag' : ''}`) : [];
  if (gVlan) window.__portVlans = Object.fromEntries(PANEL_PORTS.map(n => { const p = gVlan.ports.find(x => x.name === n) || { name: n }; return [n, inV(p).join(' · ')]; }));
  const initPorts = gVlan ? Object.fromEntries(PANEL_PORTS.map(n => { const p = gVlan.ports.find(x => x.name === n) || { name: n }; return [n, { up: !!p.up, speed: p.speed || '', rxErr: 0, txErr: 0 }]; })) : {};
  const rtTraffic = RT.includes(mode);
  window.__trafficHist = window.__trafficHist || [];
  let prevSample = null;
  const runDashTick = async () => {
    const svg = document.querySelector('#tspark');
    if (!svg) { clearInterval(window.__dashT); return; }
    if (document.hidden) return;
    try {
      const tick = await K.plugin('dashboardTick');
      if (tick.ports) panelPaintFromTick(tick.ports);
      if (tick.sys) oledPaint(tick.sys);
      const src = rtTraffic ? (tick.wan || {}) : ((tick.wifi && (tick.wifi.rx || tick.wifi.tx)) ? tick.wifi : (tick.brlan || {}));
      const rx = +(src.rx || 0), tx = +(src.tx || 0), now = Date.now();
      if (prevSample && now > prevSample.t) {
        const dt = Math.max(0.5, (now - prevSample.t) / 1000);
        const dn = Math.max(0, (rx - prevSample.rx) * 8 / dt / 1e6);
        const upv = Math.max(0, (tx - prevSample.tx) * 8 / dt / 1e6);
        window.__trafficHist.push([dn, upv]);
        if (window.__trafficHist.length > 36) window.__trafficHist.shift();
        const dlEl = document.querySelector('#tdn'), ulEl = document.querySelector('#tup');
        if (dlEl) dlEl.textContent = `↓ ${dn.toFixed(2)} Mbps`;
        if (ulEl) ulEl.textContent = `↑ ${upv.toFixed(2)} Mbps`;
      }
      prevSample = { rx, tx, t: now };
      const pts = window.__trafficHist;
      if (pts.length >= 2) {
        const maxV = Math.max(1, ...pts.flat());
        const mk = idx => pts.map((p, i) => `${(i / (pts.length - 1) * 600).toFixed(1)},${(74 - (p[idx] / maxV) * 64).toFixed(1)}`).join(' ');
        svg.innerHTML = `<line x1="0" y1="20" x2="600" y2="20" class="sp-grid"/><line x1="0" y1="47" x2="600" y2="47" class="sp-grid"/><polyline fill="none" stroke="#3b82f6" stroke-width="2.2" points="${mk(0)}"/><polyline fill="none" stroke="#ff3d00" stroke-width="2.2" points="${mk(1)}"/>`;
      }
    } catch (e) { /* keep */ }
  };
  const paintTopTalkers = async () => {
    const body = document.querySelector('#talkbody'), rst = document.querySelector('#talkrst');
    if (!body) return;
    if (rst) rst.onclick = () => run(async () => { await K.plugin('topTalkersReset'); await paintTopTalkers(); }, null);
    try {
      const [tt, kb] = await Promise.all([K.plugin('topTalkers'), K.get('kullabox').catch(() => ({}))]);
      const names = kb.names || {}, items = (tt.items || []).slice(0, 5);
      const mb = b => b >= 1073741824 ? `${(b / 1073741824).toFixed(2)} GB` : b >= 1048576 ? `${(b / 1048576).toFixed(1)} MB` : `${Math.round((b || 0) / 1024)} KB`;
      if (!items.length) { body.innerHTML = `<p class="note">${esc(tr('Asnjë hyrje ende.'))}</p>`; return; }
      const topMax = Math.max(1, items[0].total || 1);
      body.innerHTML = items.map(x => {
        const nm = names[macKey(x.mac)] || (hosts[x.mac] || {}).name || macVendor(x.mac);
        const pct = Math.max(4, Math.round(100 * (x.total || 0) / topMax));
        return `<div class="talk-row"><div style="min-width:110px"><b>${esc(nm !== '–' ? nm : x.mac)}</b><br><small class="note">${esc(x.band || '')}</small></div><div class="talk-bar"><i style="width:${pct}%"></i></div><div style="font:600 11.5px var(--f-mono)">${mb(x.total)}</div></div>`;
      }).join('');
    } catch (e) { body.innerHTML = `<p class="note">${esc(tr('Asnjë hyrje ende.'))}</p>`; }
  };
  const paintUplink = async (fresh = false, attempt = 0) => {
    const el = document.querySelector('#upstrip'); if (!el) return;
    if (window.__upT) { clearTimeout(window.__upT); window.__upT = null; }
    try {
      const u = await K.plugin('uplinkPing', fresh ? { fresh: true } : {});
      if (!document.querySelector('#upstrip')) return;
      const fmtP = (lbl, s) => {
        if (!s || s.avg == null) return `<span class="upitem"><span class="pill ${u.pending ? 'offp' : 'bad'}">${esc(lbl)}: ${esc(tr(u.pending ? 'Po kontrollohet…' : 'Shkëputur'))}</span></span>`;
        const cls = s.loss > 0 || s.avg >= 80 ? 'warnp' : 'ok';
        return `<span class="upitem"><span class="pill ${cls}">${esc(lbl)}: ${s.avg.toFixed(1)} ms${s.jitter != null ? ` (±${s.jitter.toFixed(1)} ms)` : ''}</span></span>`;
      };
      el.innerHTML = `${u.gw ? fmtP(`Gateway (${u.gw})`, u.gwStats) : ''}${fmtP(`${tr('Interneti')} (1.1.1.1)`, u.inetStats)}<button class="btn ghost sm" type="button" id="upref">${esc(tr('Rifresko ping-un'))}</button>`;
      const rb = document.querySelector('#upref'); if (rb) rb.onclick = () => paintUplink(true, 0);
      if (u.pending && attempt < 3) window.__upT = setTimeout(() => paintUplink(false, attempt + 1), 1300);
    } catch (e) { el.innerHTML = ''; }
  };
  const modeShort = { router: 'ROUTER', ap: 'AP MODE', ext: 'EXTENDER', wisp: 'WISP', client: 'CLIENT' }[mode] || mode.toUpperCase();
  const wf = health.wifi || [];
  const w2t = (wf.find(w => /2\.4/.test(w.band)) || {}).temp ?? null;
  const w5t = (wf.find(w => /5/.test(w.band)) || {}).temp ?? null;
  const stH = health.storage || {}, ctH = health.conntrack || {};
  const html = `<h2>Gjendja e sistemit</h2><div class="card devpanel">${panelSvg()}<div class="pinfos">${PANEL_PORTS.map(n => `<div class="pinfo" data-port="${n}"></div>`).join('')}</div></div>
  <div class="card" style="margin-bottom:14px"><div class="row" style="justify-content:space-between;margin-bottom:8px"><h4>${esc(tr(rtTraffic ? 'Trafiku në kohë reale (WAN)' : 'Trafiku në kohë reale (Wi-Fi)'))}</h4><div class="row" style="gap:12px;font-family:var(--f-mono);font-size:12.5px;font-weight:700"><span id="tdn" style="color:#3b82f6">↓ –</span><span id="tup" style="color:#ff3d00">↑ –</span></div></div>
  <svg id="tspark" viewBox="0 0 600 80" class="spark" preserveAspectRatio="none"><text x="300" y="44" text-anchor="middle" fill="currentColor" opacity="0.45" font-size="12">…</text></svg>
  <div id="upstrip" class="upstrip"><span class="note">${esc(tr('Po kontrollohet…'))}</span></div></div>
  <div class="grid">
  ${RT.includes(mode) ? `<div class="card"><h4>Interneti (WAN)</h4><dl class="kv"><dt>Gjendja</dt><dd><span class="pill ${wan.up ? 'ok' : 'offp'}">${wan.up ? 'Lidhur' : 'Pa lidhje'}</span></dd>
    <dt>Lloji</dt><dd>${esc(wan.proto || '–')}</dd><dt>IP</dt><dd>${a4(wan) ? `${a4(wan).address}/${a4(wan).mask}` : '–'}</dd><dt>Gateway</dt><dd>${esc(gw(wan) || '–')}</dd>
    <dt>DNS</dt><dd>${esc((wan['dns-server'] || []).join(', ') || '–')}</dd></dl></div>` : ''}
  <div class="card"><h4>LAN</h4><dl class="kv"><dt>IP</dt><dd>${a4(lan) ? `${a4(lan).address}/${a4(lan).mask}` : '–'}</dd><dt>Pajisje të njohura</dt><dd>${window.__hostsCnt}</dd></dl></div></div>
  ${await statusMore(ifs, hosts, wl, net, iwDevsR)}`;
  return { html, bind: () => {
    if (gVlan) panelPaintFromTick(initPorts);
    oledPaint({
      cpu: health.cpu ?? null, w2: w2t, w5: w5t,
      load: ((info.load || [0])[0] / 65536).toFixed(2), ramPct: used,
      os: about.version || 'KullaOS', modeLabel: modeShort, uptime: info.uptime || 0,
      stUsed: stH.used || 0, stTotal: stH.total || 0,
      ctCount: ctH.count ?? 0, hostsCount: window.__hostsCnt
    });
    runDashTick();
    paintUplink();
    paintTopTalkers();
    window.__dashT = setInterval(runDashTick, 4000);
  } };
}
async function pForm(key, fields, opts = {}) {
  const f = await uciForm(fields, opts);
  return { html: `<h2>${TITLE[key] || key}</h2><div class="card">${f.html}</div>`, bind: () => { $('#save').onclick = () => run(() => f.save(), opts.risky ? 'U zbatua dhe u konfirmua' : 'U ruajt dhe u zbatua'); } };
}
async function pWireless() {
  const [kb, wlRaw, iwDevsR, surv, cronR] = await Promise.all([K.get('kullabox').catch(() => ({})), K.get('wireless').catch(() => ({})), K.call('iwinfo', 'devices').catch(() => ({})), K.plugin('wifiSurvey').catch(() => ({})), K.plugin('cronGet').catch(() => ({ jobs: {} }))]);
  const acJob = (cronR.jobs || {}).autoch || '', acM = /^(\d+)\s+(\d+)\s/.exec(acJob);
  const acTime = acM ? `${acM[2].padStart(2, '0')}:${acM[1].padStart(2, '0')}` : ((kb.wifi || {}).autoch_time || '04:00');
  const acOn = !!acJob;
  const smart = (kb.wifi || {}).smart === '1';
  const iwDevs = iwDevsR.devices || [];
  const radioStat = async (bandKey, label, rIdx) => {
    const dev = iwDevs.find(d => d.startsWith(bandKey === '2.4G' ? 'phy0' : 'phy1'));
    let inf = {}, nCli = 0;
    if (dev) {
      inf = await K.call('iwinfo', 'info', { device: dev }).catch(() => ({}));
      nCli = ((await K.call('iwinfo', 'assoclist', { device: dev }).catch(() => ({}))).results || []).length;
    }
    const sv = surv[`radio${rIdx}`] || {};
    const on = (wlRaw[`default_radio${rIdx}`] || {}).disabled !== '1' && (wlRaw[`radio${rIdx}`] || {}).disabled !== '1';
    const chTxt = inf.channel ? `CH ${inf.channel}${inf.frequency ? ` (${inf.frequency} MHz)` : ''}` : `CH ${(wlRaw[`radio${rIdx}`] || {}).channel || 'auto'}`;
    return `<div class="card rfcard"><div class="row" style="justify-content:space-between"><b>${label} · ${esc(inf.ssid || (wlRaw[`default_radio${rIdx}`] || {}).ssid || '–')}</b><div class="row" style="gap:6px"><button class="btn ghost sm" type="button" data-wqr="${rIdx}">QR Code</button><span class="pill ${on ? 'ok' : 'offp'}">${on ? tr('Ndezur') : tr('Fikur')}</span></div></div>
      <div class="rfmeta"><span>${esc(chTxt)}</span><span>${esc(inf.htmode || (wlRaw[`radio${rIdx}`] || {}).htmode || '–')}</span><span>${inf.txpower != null ? `${inf.txpower} dBm` : 'Auto dBm'}</span>${sv.busyPct != null ? `<span class="${sv.busyPct >= 50 ? 'warn' : ''}">Airtime: ${sv.busyPct}%</span>` : ''}${inf.noise != null ? `<span>${esc(tr('Zhurma'))}: ${inf.noise} dBm</span>` : ''}<span>${nCli} ${esc(tr('Klientët Wi-Fi'))}</span></div></div>`;
  };
  const [rs0, rs1, a, b, aAdv, bAdv] = await Promise.all([
    radioStat('2.4G', 'Wi-Fi 2.4G', 0),
    radioStat('5G', 'Wi-Fi 5G', 1),
    uciForm(wifiFields(0, '2.4G', smart)),
    uciForm(wifiFields(1, '5G', smart), { prefix: 'g', saveId: 'save2' }),
    uciForm(wifiAdvFields(0, '2.4G', smart), { prefix: 'aa', noBtn: true }),
    uciForm(wifiAdvFields(1, '5G', smart), { prefix: 'ba', noBtn: true })
  ]);
  const liveStrip = `<div class="rfgrid">${rs0}${rs1}</div>`;
  const r0 = wlRaw.default_radio0 || {};
  const roamOn = r0.ieee80211r === '1' && r0.ieee80211k === '1';
  const normalizeWifiIface = async sName => {
    const w = await K.get('wireless'), s = w[sName] || {};
    if (s.encryption && s.encryption !== 'none' && (!s.key || s.key.length < 8)) throw new Error('Shkruaj fjalëkalimin Wi-Fi (8–63 shenja)');
    const patch = { ...encExtras(s.encryption) };
    if (s.ieee80211r === '1') Object.assign(patch, { mobility_domain: s.mobility_domain || '4b4f', ft_over_ds: s.ft_over_ds === '1' ? '1' : '0', ft_psk_generate_local: '1' });
    if (Object.keys(patch).length) await K.set('wireless', sName, patch);
    if (s.encryption === 'none') { for (const k of ['key', 'ieee80211w', 'sae_pwe']) await K.del('wireless', sName, k).catch(() => {}); }
  };
  return { html: `<h2>Wi-Fi</h2>${liveStrip}
    <div class="card" style="margin-bottom:14px;padding:10px 14px"><label class="row" style="gap:8px;font-size:13px"><input id="wsafe" type="checkbox" checked> <span>${esc(tr('Zbatim i sigurt (kthim automatik pas 60 s nëse humbet lidhja Wi-Fi)'))}</span></label></div>
    <div class="grid" style="margin-bottom:14px">
      <div class="card"><div class="form"><label>Smart Connect</label><div><label class="row" style="gap:8px"><input id="sc" type="checkbox" ${smart ? 'checked' : ''}> <span>${smart ? 'Ndezur' : 'Fikur'}</span></label><div class="note">Një emër dhe një fjalëkalim për të dy brezat; pajisjet zgjedhin vetë brezin (802.11k/v). Emri dhe fjalëkalimi merren nga 2.4G.</div></div><span></span><div><button class="btn" id="scs">Zbato</button></div></div></div>
      <div class="card"><h4 style="margin-top:0">${esc(tr('Roaming Multi-AP (802.11k / v / r)'))}</h4><div class="form">
        <label>${esc(tr('Fast Roaming (802.11r/k/v)'))}</label><div><label class="row" style="gap:8px"><input id="rm_on" type="checkbox" ${roamOn ? 'checked' : ''}> <span>${roamOn ? 'Ndezur' : 'Fikur'}</span></label></div>
        <label for="rm_md">Mobility Domain (Hex)</label><div><input id="rm_md" value="${esc(r0.mobility_domain || '4b4f')}" maxlength="4" placeholder="4b4f"><div class="note">${esc(tr('Vendos të njëjtin ID (4 shifra hex) në të gjitha AP-të pas MikroTik-ut për kalim pa shkëputje.'))}</div></div>
        <label>${esc(tr('FT over DS'))}</label><div><label class="row" style="gap:8px"><input id="rm_ds" type="checkbox" ${r0.ft_over_ds === '1' ? 'checked' : ''}> <span>${r0.ft_over_ds === '1' ? 'Ndezur' : 'Fikur'}</span></label></div>
        <span></span><div><button class="btn" id="roams">Zbato</button></div></div></div>
    </div>
    <div class="grid"><div class="card"><h4>${smart ? 'Rrjeti Wi-Fi (2.4G + 5G) · radio 2.4G' : 'Wi-Fi 2.4G'}</h4>${a.html}<details class="wadv"><summary>${esc(tr('Cilësime të avancuara Wi-Fi 6 & Roaming'))}</summary>${aAdv.html}</details></div>
      <div class="card"><h4>${smart ? 'Radio 5G' : 'Wi-Fi 5G'}</h4>${smart ? '<p class="note">Smart Connect është ndezur: emri, fjalëkalimi dhe cilësimet e rrjetit merren nga 2.4G. Këtu ndryshon vetëm radioja 5G.</p>' : ''}${b.html}<details class="wadv"><summary>${esc(tr('Cilësime të avancuara Wi-Fi 6 & Roaming'))}</summary>${bAdv.html}</details></div></div>
    <div class="card" style="margin-top:14px"><div class="row" style="justify-content:space-between;margin-bottom:10px"><h4 style="margin:0">${esc(tr('Analizuesi i kanaleve RF'))}</h4><div class="row" style="gap:8px"><button class="btn ghost sm" id="rf24">${esc(tr('Skano 2.4 GHz'))}</button><button class="btn ghost sm" id="rf5">${esc(tr('Skano 5 GHz'))}</button></div></div><div id="rfres"><p class="note">${esc(tr('Skano'))}…</p></div>
      <div style="margin-top:14px;padding-top:12px;border-top:1px solid var(--line)" class="row"><label class="row" style="gap:8px;font-size:13px"><input id="ac_on" type="checkbox" ${acOn ? 'checked' : ''}> <b>${esc(tr('Optimizim automatik i kanalit me orar'))}</b></label><input id="ac_tm" value="${esc(acTime)}" placeholder="04:00" style="max-width:90px"><button class="btn ghost sm" id="ac_save">${esc(tr('Ruaj'))}</button></div></div>`,
    bind: () => {
      document.querySelectorAll('[data-wqr]').forEach(btn => btn.onclick = () => {
        const idx = +btn.dataset.wqr, w = wlRaw[`default_radio${idx}`] || {};
        showQrModal(`Wi-Fi ${idx === 0 ? '2.4 GHz' : '5 GHz'} · ${w.ssid || ''}`, tr('Skano me kamerën e telefonit për t\'u lidhur menjëherë.'), wifiQrString(w.ssid, w.encryption, w.key, w.hidden === '1'), w.key || '');
      });
      const syncShared = async () => {
        const w = await K.get('wireless'), s0 = w.default_radio0 || {};
        const vals = Object.fromEntries(SHARED.filter(k => s0[k] !== undefined && !(k === 'key' && s0.encryption === 'none')).map(k => [k, s0[k]]));
        await K.set('wireless', 'default_radio1', vals);
        if (s0.encryption === 'none') { for (const k of ['key', 'ieee80211w', 'sae_pwe']) await K.del('wireless', 'default_radio1', k).catch(() => {}); }
      };
      $('#scs').onclick = () => run(async () => {
        const on = $('#sc').checked;
        await kbSet('wifi', { smart: on ? '1' : '0' });
        for (const s of ['default_radio0', 'default_radio1']) await K.set('wireless', s, { ieee80211k: on ? '1' : '0', bss_transition: on ? '1' : '0' });
        if (on) { await normalizeWifiIface('default_radio0'); await syncShared(); }
        await K.apply(); setTimeout(render, 600);
      }, 'Smart Connect u zbatua');
      $('#sc').onchange = () => { $('#sc').nextElementSibling.textContent = tr($('#sc').checked ? 'Ndezur' : 'Fikur'); };
      $('#roams').onclick = () => run(async () => {
        const on = $('#rm_on').checked, md = $('#rm_md').value.trim().toLowerCase() || '4b4f', ds = $('#rm_ds').checked;
        if (!/^[0-9a-f]{4}$/.test(md)) throw new Error('Mobility Domain duhet 4 shifra hex (p.sh. 4b4f)');
        for (const s of ['default_radio0', 'default_radio1']) {
          if (!wlRaw[s]) continue;
          await K.set('wireless', s, on ? { ieee80211r: '1', ieee80211k: '1', bss_transition: '1', mobility_domain: md, ft_over_ds: ds ? '1' : '0', ft_psk_generate_local: '1' } : { ieee80211r: '0' });
        }
        await K.apply($('#wsafe').checked, 60);
      }, 'Roaming u ruajt');
      $('#save').onclick = () => run(async () => {
        await aAdv.save();
        await a.save();
        await normalizeWifiIface('default_radio0');
        if (smart) await syncShared();
        await K.apply($('#wsafe').checked, 60);
      }, smart ? 'Wi-Fi u ruajt për të dy brezat' : 'Wi-Fi 2.4G u ruajt');
      $('#save2').onclick = () => run(async () => {
        await bAdv.save();
        await b.save();
        if (!smart) await normalizeWifiIface('default_radio1');
        await K.apply($('#wsafe').checked, 60);
      }, 'Wi-Fi 5G u ruajt');
      $('#ac_save').onclick = () => run(async () => {
        const on = $('#ac_on').checked, tm = $('#ac_tm').value.trim();
        if (!/^([01]\d|2[0-3]):[0-5]\d$/.test(tm)) throw new Error('Ora duhet HH:MM');
        const [h, m] = tm.split(':').map(Number);
        await kbSet('wifi', { autoch_time: tm }); await K.apply();
        const r = await K.plugin('cronSet', { name: 'autoch', lines: on ? [`${m} ${h} * * * /usr/libexec/kullabox-autoch`] : [] });
        if (!r.result) throw new Error(r.error);
      }, 'Orari u ruajt');
      const analyze = band => run(async () => {
        $('#rfres').innerHTML = `<p class="note">${esc(tr('Duke lexuar…'))}</p>`;
        const raw = await scan(band);
        const candidates = band === '2.4' ? [1, 6, 11] : [36, 40, 44, 48, 52, 100];
        const map = {}; candidates.forEach(c => map[c] = { count: 0, maxSig: -100 });
        for (const ap of raw) {
          const ch0 = +ap.channel;
          if (!ch0) continue;
          if (!map[ch0]) map[ch0] = { count: 0, maxSig: -100 };
          map[ch0].count++; map[ch0].maxSig = Math.max(map[ch0].maxSig, ap.signal || -95);
        }
        const score = ch0 => {
          const m = map[ch0] || { count: 0, maxSig: -100 };
          const overlap = band === '2.4' ? raw.filter(ap => Math.abs((+ap.channel) - ch0) > 0 && Math.abs((+ap.channel) - ch0) <= 2).length * 0.5 : 0;
          return (m.count + overlap) * 35 + Math.max(0, 100 + m.maxSig);
        };
        const best = candidates.slice().sort((x, y) => score(x) - score(y))[0];
        const rows = Object.keys(map).map(Number).sort((x, y) => x - y);
        $('#rfres').innerHTML = `<div class="row" style="justify-content:space-between;margin-bottom:10px"><div><b>${esc(tr('Kanali më i pastër'))}: CH ${best}</b> (${band === '2.4' ? '2.4 GHz' : '5 GHz'})</div><button class="btn sm" id="rfapply" data-b="${band}" data-ch="${best}">${esc(tr('Zbato kanalin më të mirë'))}</button></div>
          <div class="scroll"><table><tr><th>${esc(tr('Kanali'))}</th><th>${esc(tr('Fqinjë'))}</th><th>${esc(tr('Sinjali më i fortë'))}</th><th>${esc(tr('Ngarkesa e kanalit'))}</th></tr>
          ${rows.map(c => { const info = map[c], load = Math.min(100, info.count * 25 + (info.count ? Math.max(0, 100 + info.maxSig) : 0)); return `<tr><td><b>CH ${c}</b></td><td>${info.count}</td><td>${info.count ? `${info.maxSig} dBm` : '–'}</td><td><span class="chbar"><i style="width:${load}%" class="${load >= 60 ? 'busy' : ''}"></i></span>${load}%</td></tr>`; }).join('')}</table></div>`;
        $('#rfapply').onclick = () => run(async () => {
          const b0 = $('#rfapply').dataset.b, chBest = $('#rfapply').dataset.ch;
          await K.set('wireless', b0 === '2.4' ? 'radio0' : 'radio1', { channel: String(chBest) });
          await K.apply();
        }, 'U ruajt dhe u zbatua');
      }, null);
      $('#rf24').onclick = () => analyze('2.4');
      $('#rf5').onclick = () => analyze('5');
    } };
}
async function pList(key) {
  const L = LISTS[key];
  let { rows } = await uciList(L.config, L.type, L.cols, L.fields);
  if (L.filter) rows = rows.filter(L.filter);
  const html = `<h2>${TITLE[key]}</h2><div class="card"><div class="scroll"><table><tr>${L.cols.map(c => `<th>${c[1]}</th>`).join('')}<th></th></tr>
    ${rows.length ? rows.map(r => `<tr>${L.cols.map(c => `<td>${esc(Array.isArray(r[c[0]]) ? r[c[0]].join(' ') : r[c[0]] ?? '')}</td>`).join('')}<td><button class="btn ghost" data-rm="${r['.name']}">Hiq</button></td></tr>`).join('')
    : `<tr><td colspan="${L.cols.length + 1}" class="note">Asnjë ${L.title} ende.</td></tr>`}</table></div>
    <h4 style="margin-top:18px">Shto ${L.title}</h4><div class="form">${L.fields.map((f, i) => `<label for="n${i}">${f.l}</label><div>${f.t === 'sel' ? `<select id="n${i}">${f.o2.map(o => `<option value="${o[0]}">${o[1]}</option>`).join('')}</select>` : `<input id="n${i}">`}</div>`).join('')}
    <span></span><div><button class="btn" id="addrow">Shto dhe zbato</button></div></div></div>`;
  return { html, bind: () => {
    document.querySelectorAll('[data-rm]').forEach(b => b.onclick = () => run(async () => { await K.del(L.config, b.dataset.rm); await K.apply(); }, 'U hoq'));
    $('#addrow').onclick = () => run(async () => {
      const v = { ...(L.defaults || {}) };
      L.fields.forEach((f, i) => { const x = $(`#n${i}`).value.trim(); if (x) v[f.o] = f.o === 'proto' ? x.split(' ') : x; });
      for (const f of L.fields) if (f.check && v[f.o]) { const e = f.check(v[f.o]); if (e) throw new Error(`${f.l}: ${e}`); }
      if (L.prefix) v.name = L.prefix + (v.name || '');
      await K.add(L.config, L.type, v); await K.apply();
    }, 'U shtua');
  } };
}
async function pVlan() {
  const [r, wl] = await Promise.all([vlanGet(), K.get('wireless').catch(() => ({}))]);
  const P = r.ports || [], V = r.vlans || [];
  const wanLocked = RT.includes(mode);
  const cell = (v, p) => { if (p === 'wan' && wanLocked) return '<span class="note">interneti</span>'; const s = (v.ports || {})[p] || ''; return `<button class="cell ${s}" data-v="${v.vid}" data-p="${p}">${s === 'u' ? 'pa tag' : s === 't' ? 'me tag' : '–'}</button>`; };
  window._vl = V;
  const apIfs = Object.values(wl).filter(s => s && s['.type'] === 'wifi-iface' && (s.mode === 'ap' || !s.mode));
  const vlanOfNet = netName => V.find(v => v.name === netName || (!v.name && netName === 'lan') || `vlan${v.vid}` === netName);
  const taggedPorts = v => v ? P.filter(p => !p.wifi && v.ports[p.name] === 't').map(p => `${p.label} (tag)`).join(', ') || '–' : '–';
  const renderRows = () => {
    const tb = document.querySelector('.mx');
    if (!tb) return;
    tb.innerHTML = `<tr><th>VLAN</th>${P.map(p => `<th>${esc(p.label)}</th>`).join('')}</tr>${V.map(v => `<tr><td><b>${v.vid}</b> · ${esc(v.name || '')}</td>${P.map(p => `<td>${cell(v, p.name)}</td>`).join('')}</tr>`).join('')}`;
    tb.querySelectorAll('[data-v]').forEach(b => b.onclick = () => {
      const v = window._vl.find(x => String(x.vid) === b.dataset.v), p = b.dataset.p, wifi = p.startsWith('default_radio') || WIFI.some(w => w[0] === p);
      const s = (v.ports[p] || ''), n = s === '' ? 'u' : (s === 'u' && !wifi ? 't' : '');
      if (n === 'u') window._vl.forEach(o => { if (o !== v && o.ports[p] === 'u') o.ports[p] = ''; });
      v.ports[p] = n;
      document.querySelectorAll(`[data-p="${p}"]`).forEach(o => { const ov = window._vl.find(x => String(x.vid) === o.dataset.v); const os = ov.ports[p] || ''; o.className = `cell ${os}`; o.textContent = tr(os === 'u' ? 'pa tag' : os === 't' ? 'me tag' : '–'); });
    });
  };
  return { html: `<h2>VLAN dhe portat <span class="pill newp">e re</span></h2>
    <div class="ports">${P.map(p => `<div class="port${p.up ? '' : ' down'}"><b>${esc(p.label)}</b><span class="led"></span>${esc(p.speed || (p.up ? 'lidhur' : '–'))}</div>`).join('')}</div>
    <div class="card"><div class="scroll"><table class="mx"></table></div>
    <div class="row" style="margin-top:14px"><input id="nid" type="number" min="2" max="4094" placeholder="ID p.sh. 30" style="max-width:130px"><input id="nname" placeholder="Emri" style="max-width:200px"><button class="btn ghost" id="addv">Shto VLAN</button><button class="btn" id="savev">Ruaj dhe zbato</button></div>
    <p class="note">– → pa tag → me tag. Wi-Fi s'mund të jetë „me tag".${wanLocked ? ' Në mënyrën ruter porta WAN është për internetin dhe nuk hyn në VLAN.' : ''} Zbatohet me kthim automatik pas 90 s nëse faqja s'e konfirmon.</p></div>
    <div class="card" style="margin-top:14px"><h4 style="margin-top:0">${esc(tr('Përmbledhja VLAN ↔ SSID (MikroTik Trunk)'))}</h4><div class="scroll"><table><tr><th>SSID</th><th>Brezi</th><th>Rrjeti</th><th>VLAN ID</th><th>Portat Trunk (Tagged)</th></tr>
    ${apIfs.map(s => { const netName = asList(s.network)[0] || 'lan', vo = vlanOfNet(netName); return `<tr><td><b>${esc(s.ssid || '–')}</b></td><td>${s.device === 'radio0' ? '2.4 GHz' : '5 GHz'}</td><td>${esc(netName)}</td><td>${vo ? `<span class="pill ok">VLAN ${vo.vid}</span>` : '–'}</td><td>${esc(taggedPorts(vo))}</td></tr>`; }).join('')}</table></div></div>`,
    bind: () => {
      renderRows();
      $('#addv').onclick = () => { const id = +$('#nid').value; if (!(id >= 2 && id <= 4094) || window._vl.some(v => v.vid === id)) { toast('Jep një ID 2–4094 që s\'ekziston'); return; } window._vl.push({ vid: id, name: $('#nname').value.trim(), ports: {} }); $('#nid').value = ''; $('#nname').value = ''; renderRows(); };
      $('#savev').onclick = () => run(async () => { await vlanSet(window._vl); await K.apply(true); }, 'VLAN-et u zbatuan dhe u konfirmuan');
    } };
}
async function pScan(key) {
  const st = await uplinkGet().catch(() => ({}));
  return { html: `<h2>${TITLE[key]}</h2><div class="card"><dl class="kv"><dt>Lidhur me</dt><dd>${esc(st.ssid || '–')}</dd><dt>Brezi</dt><dd>${esc(st.band || '–')}</dd></dl>
    <div class="row" style="margin:14px 0 10px"><select id="band"><option value="5">5 GHz</option><option value="2.4">2.4 GHz</option></select><button class="btn ghost" id="scan">Skano</button></div>
    <div id="scanres" class="scroll"></div><div class="row" style="margin-top:10px"><input id="upass" type="password" placeholder="Fjalëkalimi i rrjetit" style="max-width:240px"></div></div>`,
    bind: () => {
      $('#scan').onclick = () => run(async () => {
        const list = await scan($('#band').value);
        $('#scanres').innerHTML = list.length ? `<table><tr><th>SSID</th><th>BSSID</th><th>Kanali</th><th>Sinjali</th><th>Siguria</th><th></th></tr>${list.map((n, i) => `<tr><td>${esc(n.ssid)}</td><td>${esc(n.bssid)}</td><td>${n.channel}</td><td>${n.signal} dBm</td><td>${esc(n.encName)}</td><td><button class="btn ghost" data-join="${i}">Lidhu</button></td></tr>`).join('')}</table>` : '<p class="note">S\'u gjet asnjë rrjet.</p>';
        document.querySelectorAll('[data-join]').forEach(b => b.onclick = () => run(async () => {
          const n = list[+b.dataset.join];
          await uplinkSet(n, $('#band').value, $('#upass').value);
          await K.apply(true);
        }, 'U lidh me rrjetin'));
      }, null);
    } };
}
async function pAcct() {
  return { html: `<h2>Fjalëkalimi i admin-it</h2><div class="card"><div class="form"><label for="p1">Fjalëkalimi i ri (8–64)</label><div><input id="p1" type="password"></div>
    <label for="p2">Konfirmo</label><div><input id="p2" type="password"></div><span></span><div><button class="btn" id="setpw">Ndrysho</button></div></div></div>`,
    bind: () => { $('#setpw').onclick = () => run(async () => {
      const a = $('#p1').value, b = $('#p2').value;
      if (a.length < 8 || a.length > 64) throw new Error('Fjalëkalimi duhet 8–64 shenja'); if (a !== b) throw new Error('Fjalëkalimet s\'përputhen');
      const r = await K.plugin('setPassword', { password: a }); if (!r.result) throw new Error('Fjalëkalimi nuk u ndryshua');
    }, 'Fjalëkalimi u ndryshua'); } };
}
async function pAction(key) {
  const T = { reboot: ['Rinis pajisjen tani', 'Rinis', () => K.call('system', 'reboot'), 'Pajisja po riniset'],
    reset: ['Fshi të gjitha cilësimet dhe kthe gjendjen e fabrikës', 'Rikthe', () => exec('/sbin/jffs2reset', ['-y', '-r']), 'Pajisja po kthehet në fabrikë'],
  }[key];
  return { html: `<h2>${TITLE[key]}</h2><div class="card"><p>${T[0]}</p>${key === 'reset' ? '<label class="row" style="gap:8px;margin-bottom:10px"><input id="sure" type="checkbox"> E kuptoj që fshihen të gjitha cilësimet</label>' : ''}<button class="btn" id="act">${T[1]}</button></div>`,
    bind: () => { $('#act').onclick = () => { if (key === 'reset' && !$('#sure').checked) { toast('Shëno konfirmimin së pari'); return; } run(T[2], T[3]); }; } };
}
async function pDiag(key) {
  if (key === 'syslog') { const log = await exec('/sbin/logread', ['-l', '200']); return { html: `<h2>Regjistri i sistemit</h2><div class="card"><div class="row" style="margin-bottom:8px"><button class="btn ghost" onclick="downloadReport()">Shkarko</button></div><pre>${esc(log)}</pre></div>` }; }
  return { html: `<h2>${TITLE[key]}</h2><div class="card"><div class="row"><input id="host" value="${key === 'nslookup' ? 'google.com' : '8.8.8.8'}" style="max-width:240px"><button class="btn" id="go">Nise</button></div><pre id="out">…</pre></div>`,
    bind: () => { $('#go').onclick = () => run(async () => { $('#out').textContent = tr('Duke punuar…'); const h = $('#host').value.trim(); if (!/^[A-Za-z0-9.:-]+$/.test(h)) throw new Error('Adresë e pavlefshme'); $('#out').textContent = await exec({ ping: '/bin/ping', traceroute: '/usr/bin/traceroute', nslookup: '/usr/bin/nslookup' }[key], key === 'ping' ? ['-c', '4', '-W', '2', h] : key === 'traceroute' ? ['-w', '2', '-q', '1', '-m', '15', h] : [h]); }, null); } };
}
// Quick Setup pictures: what each mode connects to what (24x24 grid, drawn with the tile stroke style)
const MP = (body) => `<svg viewBox="0 0 64 40" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${body}</svg>`;
const GLOBE = '<circle cx="8" cy="20" r="6"/><path d="M2 20h12M8 14c2.5 2 2.5 10 0 12M8 14c-2.5 2-2.5 10 0 12"/>';
const BOX = (x) => `<rect x="${x}" y="22" width="16" height="9" rx="2.5"/><path d="M${x + 4} 22l-2-7M${x + 12} 22l2-7"/><circle cx="${x + 5}" cy="26.5" r="1"/>`;
const WAVES = (x) => `<path d="M${x} 13a6 6 0 0 1 8 0M${x - 2} 9.5a10 10 0 0 1 12 0"/>`;
const PHONE = '<rect x="52" y="17" width="9" height="15" rx="2"/><path d="M55.5 29h2"/>';
const PC = '<rect x="50" y="16" width="13" height="10" rx="1.5"/><path d="M56.5 26v4M53 31h7"/>';
const CABLE = (a, b) => `<path d="M${a} 26.5H${b}"/>`;
const AIR = (a, b) => `<path d="M${a} 26.5H${b}" stroke-dasharray="2 3"/>`;
const MODEPIC = {
  router: MP(GLOBE + CABLE(14, 24) + BOX(24) + WAVES(28) + AIR(40, 50) + PHONE),
  ap: MP(BOX(2) + CABLE(18, 24) + BOX(24) + WAVES(28) + AIR(40, 50) + PHONE),
  ext: MP(BOX(2) + WAVES(6) + AIR(18, 24) + BOX(24) + WAVES(28) + AIR(40, 50) + PHONE),
  wisp: MP(GLOBE + AIR(14, 24) + BOX(24) + WAVES(28) + AIR(40, 50) + PHONE),
  client: MP(BOX(2) + WAVES(6) + AIR(18, 24) + BOX(24) + CABLE(40, 50) + PC),
};
const MODEDESC = {
  router: 'Interneti vjen me kabllo te WAN; pajisja bën rrjetin e vet.',
  ap: 'Lidhet me kabllo te ruteri kryesor dhe jep Wi-Fi.',
  ext: 'Merr Wi-Fi nga ruteri kryesor dhe e zgjeron.',
  wisp: 'Interneti vjen me Wi-Fi nga ofruesi; pajisja bën rrjetin e vet.',
  client: 'Merr Wi-Fi dhe e jep me kabllo te pajisjet.',
};
async function pMode() {
  return { html: `<h2>Konfigurimi i shpejtë</h2><div class="card"><div class="modes">${Object.entries(MODES).map(([k, v]) => `<label class="mode${k === mode ? ' sel cur' : ''}">${k === mode ? '<span class="curtag">Aktuale</span>' : ''}<input type="radio" name="m" value="${k}" ${k === mode ? 'checked' : ''}><span class="mpic">${MODEPIC[k]}</span><b>${v}</b><small>${MODEDESC[k]}</small></label>`).join('')}</div>
    <div class="row" style="margin-top:14px"><button class="btn" id="setmode">Ndrysho mënyrën</button></div>
    <p class="note">Ndryshimi i mënyrës ndryshon rrjetin: zbatohet me kthim automatik pas 90 s nëse faqja s'e konfirmon. Në AP/Zgjerues/Klient adresa e pajisjes merret nga ruteri kryesor.</p></div>`,
    bind: () => { $('#setmode').onclick = () => run(async () => { const m = document.querySelector('input[name=m]:checked').value; await modeSet(m); await K.apply(true); mode = m; }, 'Mënyra u ndryshua'); } };
}
const sel = (id, opts, v) => `<select id="${id}">${opts.map(o => { const [ov, ol] = Array.isArray(o) ? o : [o, o]; return `<option value="${esc(ov)}"${String(ov) === String(v) ? ' selected' : ''}>${esc(ol)}</option>`; }).join('')}</select>`;
const chk = (id, on, t = 'Ndezur') => `<label class="row" style="gap:8px"><input id="${id}" type="checkbox" ${on ? 'checked' : ''}> ${t}</label>`;
async function pGuest() {
  const g = await guestGet();
  return { html: `<h2>Rrjeti i mysafirëve</h2><div class="card"><div class="form">
    <label>Mysafirët 2.4G</label><div>${chk('g24', g.on24)}</div><label>Mysafirët 5G</label><div>${chk('g5', g.on5)}</div>
    <label for="gs">SSID</label><div><input id="gs" value="${esc(g.ssid)}"></div>
    <label for="ge">Enkriptimi</label><div>${sel('ge', ENC, g.enc)}</div>
    <label for="gk">Fjalëkalimi</label><div><input id="gk" type="password" value="${esc(g.key)}"></div>
    <label>Rrjet i fshehur</label><div>${chk('gh', g.hidden, 'Po')}</div>
    <label for="gi">Adresa e rrjetit</label><div><input id="gi" value="${esc(g.ip)}"><div class="note">Mysafirët marrin adresa këtu, kanë vetëm internet dhe s'shohin pajisjet e shtëpisë as njëri-tjetrin.</div></div>
    <span></span><div class="row" style="gap:8px"><button class="btn" id="save">Ruaj dhe zbato</button><button class="btn ghost" type="button" id="gqr">QR Code</button></div></div></div>`,
    bind: () => {
      $('#gqr').onclick = () => showQrModal(`${tr('Rrjeti i mysafirëve')} · ${$('#gs').value.trim()}`, tr('Skano me kamerën e telefonit për t\'u lidhur menjëherë.'), wifiQrString($('#gs').value.trim(), $('#ge').value, $('#gk').value, $('#gh').checked), $('#gk').value);
      $('#save').onclick = () => run(async () => {
      const ip = $('#gi').value.trim(); if (ip4(ip)) throw new Error(ip4(ip));
      await guestSet({ on24: $('#g24').checked, on5: $('#g5').checked, ssid: $('#gs').value.trim(), enc: $('#ge').value, key: $('#gk').value, hidden: $('#gh').checked, ip });
      await K.apply(true); }, 'Rrjeti i mysafirëve u ruajt'); } };
}
async function pSsids() {
  const { nets, list } = await ssidList();
  return { html: `<h2>SSID shtesë me VLAN <span class="pill newp">e re</span></h2><div class="card"><div class="scroll"><table><tr><th>SSID</th><th>Brezi</th><th>Rrjeti / VLAN</th><th>Gjendja</th><th></th></tr>
    ${list.length ? list.map(x => `<tr><td>${esc(x.ssid)}</td><td>${x.band}</td><td>${esc(x.network)}</td><td><span class="pill ${x.on ? 'ok' : 'offp'}">${x.on ? 'Ndezur' : 'Fikur'}</span></td>
      <td class="row" style="gap:6px"><button class="btn ghost sm" type="button" data-sqr="${x.id}">QR Code</button><button class="btn ghost sm" data-tog="${x.id}" data-on="${x.on ? 1 : 0}">${x.on ? 'Fik' : 'Ndiz'}</button><button class="btn ghost sm" data-rm="${x.id}">Hiq</button></td></tr>`).join('')
    : '<tr><td colspan="5" class="note">Asnjë SSID shtesë ende.</td></tr>'}</table></div>
    <h4 style="margin-top:18px">Shto SSID</h4><div class="form">
    <label for="sn">Emri</label><div><input id="sn" placeholder="KullaNet-IoT"></div>
    <label for="sb">Brezi</label><div>${sel('sb', [['both', '2.4 + 5 GHz'], ['radio0', '2.4 GHz'], ['radio1', '5 GHz']], 'both')}</div>
    <label for="sv">Rrjeti / VLAN</label><div>${sel('sv', nets, nets[0])}<div class="note">VLAN-et e reja krijohen te „VLAN dhe portat".</div></div>
    <label for="se">Enkriptimi</label><div>${sel('se', ENC, 'sae-mixed')}</div><label for="sk">Fjalëkalimi</label><div><input id="sk" type="password"></div>
    <label>Ndaj klientët</label><div>${chk('si', false, 'Po')}</div>
    <span></span><div><button class="btn" id="sadd">Shto dhe zbato</button></div></div></div>`,
    bind: () => {
      document.querySelectorAll('[data-sqr]').forEach(b => b.onclick = () => { const it = list.find(x => x.id === b.dataset.sqr); if (it) showQrModal(`${it.ssid} (${it.band})`, tr('Skano me kamerën e telefonit për t\'u lidhur menjëherë.'), wifiQrString(it.ssid, it.enc, it.key, it.hidden), it.key || ''); });
      document.querySelectorAll('[data-tog]').forEach(b => b.onclick = () => run(async () => { await K.set('wireless', b.dataset.tog, { disabled: b.dataset.on === '1' ? '1' : '0' }); await K.apply(); }, 'U ndryshua'));
      document.querySelectorAll('[data-rm]').forEach(b => b.onclick = () => run(async () => { await K.del('wireless', b.dataset.rm); await K.apply(); }, 'U hoq'));
      $('#sadd').onclick = () => run(async () => { await ssidAdd({ ssid: $('#sn').value.trim(), band: $('#sb').value, network: $('#sv').value, enc: $('#se').value, key: $('#sk').value, isolate: $('#si').checked }); await K.apply(); }, 'SSID u shtua');
    } };
}
async function pVpn() {
  const [sv, cl, wgSt] = await Promise.all([wgServerGet(), wgClientGet(), K.plugin('wgStatus').catch(() => ({ peers: [], now: 0 }))]);
  const liveMap = Object.fromEntries((wgSt.peers || []).map(x => [x.pub, x]));
  const mb = b => b >= 1073741824 ? `${(b / 1073741824).toFixed(2)} GB` : b >= 1048576 ? `${(b / 1048576).toFixed(1)} MB` : `${Math.round((b || 0) / 1024)} KB`;
  const ago = hs => { if (!hs || !wgSt.now) return '–'; const s = Math.max(0, wgSt.now - hs); return s < 60 ? `${s}s` : s < 3600 ? `${Math.floor(s / 60)}m` : `${Math.floor(s / 3600)}h`; };
  let ep = ''; try { const d = await K.call('network.interface', 'dump'); const w = (d.interface || []).find(i => i.interface === 'wan'); ep = ((w || {})['ipv4-address'] || [{}])[0].address || ''; } catch (e) { /* no wan */ }
  return { html: `<h2>VPN</h2><div class="grid">
    <div class="card"><h4>Serveri WireGuard</h4><div class="form">
      <label>Ndezur</label><div>${chk('wo', sv.on)}</div><label for="wp">Porta</label><div><input id="wp" type="number" value="${esc(sv.port)}"></div>
      <label for="wi">Adresa e VPN-it</label><div><input id="wi" value="${esc(sv.ip)}"></div>
      <span></span><div><button class="btn" id="wsave">Ruaj dhe zbato</button></div></div>
      <h4 style="margin-top:18px">Klientët</h4><div class="scroll"><table><tr><th>Emri</th><th>IP</th><th>Gjendja</th><th>Handshake</th><th>Trafiku</th><th></th></tr>${sv.peers.length ? sv.peers.map(p => { const lp = liveMap[p.pub]; const online = lp && lp.handshake && wgSt.now && (wgSt.now - lp.handshake) < 180; return `<tr><td>${esc(p.name)}</td><td>${esc(p.ip)}</td><td><span class="pill ${online ? 'ok' : 'offp'}">${online ? 'Online' : 'Offline'}</span></td><td>${lp ? ago(lp.handshake) : '–'}</td><td>${lp ? `↓ ${mb(lp.tx)} · ↑ ${mb(lp.rx)}` : '–'}</td><td><button class="btn ghost sm" data-rm="${p.id}">Hiq</button></td></tr>`; }).join('') : '<tr><td colspan="6" class="note">Asnjë klient ende.</td></tr>'}</table></div>
      <div class="row" style="margin-top:10px"><input id="pn" placeholder="Emri p.sh. Telefoni" style="max-width:180px"><input id="pe" value="${esc(ep)}" placeholder="IP publike ose domeni DDNS" style="max-width:220px"><button class="btn ghost" id="padd">Shto klient</button></div>
      <div id="pqrbox" class="wg-added" hidden><pre id="pconf" style="margin:0;flex:1"></pre><div id="pqr" class="qrbox" style="margin:0;padding:10px"></div></div><p class="note" id="pnote" hidden>Ruaje tani: çelësi privat i klientit s'ruhet në pajisje dhe s'shfaqet më. Fute te aplikacioni WireGuard (Import from file / tekst).</p></div>
    <div class="card"><h4>Klienti WireGuard</h4><div class="form">
      <label>Ndezur</label><div>${chk('co', cl.on)}</div><label for="cpriv">Çelësi privat</label><div><input id="cpriv" type="password" placeholder="bosh = mbaje të vjetrin"></div>
      <label for="caddr">Adresa</label><div><input id="caddr" value="${esc(cl.address)}" placeholder="10.8.0.2/32"></div><label for="cpub">Çelësi publik i serverit</label><div><input id="cpub" value="${esc(cl.pub)}"></div>
      <label for="cep">Serveri</label><div><input id="cep" value="${esc(cl.endpoint)}" placeholder="vpn.example.com:51820"></div>
      <label>Gjithë trafiku përmes VPN</label><div>${chk('call', cl.all, 'Po')}</div>
      <label>VPN kill switch</label><div>${chk('ckill', cl.kill, 'Po')}<div class="note">Kur VPN-i bie, pajisjet e LAN-it mbeten pa internet në vend që të dalin pa VPN.</div></div>
      <span></span><div><button class="btn" id="csave">Ruaj dhe zbato</button></div></div>
      <p class="note">OpenVPN, L2TP, PPTP, ZeroTier dhe IPSec: te „Serverët VPN", „Klientët VPN", „ZeroTier" dhe „IPSec".</p></div></div>`,
    bind: () => {
      $('#wsave').onclick = () => run(async () => { const ip = $('#wi').value.trim(); if (ip4(ip)) throw new Error(ip4(ip)); await wgServerSet({ on: $('#wo').checked, port: $('#wp').value, ip }); await K.apply(); }, 'Serveri VPN u ruajt');
      document.querySelectorAll('[data-rm]').forEach(b => b.onclick = () => run(async () => { await K.del('network', b.dataset.rm); await K.apply(); }, 'Klienti u hoq'));
      $('#padd').onclick = async () => { try {
        const ep = $('#pe').value.trim(); if (!ep) throw new Error('Shkruaj IP-në publike ose domenin');
        const conf = await wgPeerAdd($('#pn').value.trim(), ep); await K.apply();
        render().then(() => { const c = $('#pconf'), q = $('#pqr'), bx = $('#pqrbox'); if (c && q && bx) { c.textContent = conf; q.innerHTML = qrSvg(conf, 190); bx.hidden = false; $('#pnote').hidden = false; } }); toast('Klienti u shtua');
      } catch (e) { toast(e.message); } };
      $('#csave').onclick = () => run(async () => { await wgClientSet({ on: $('#co').checked, priv: $('#cpriv').value.trim(), address: $('#caddr').value.trim(), pub: $('#cpub').value.trim(), endpoint: $('#cep').value.trim(), all: $('#call').checked, kill: $('#ckill').checked }); await K.apply(true); }, 'Klienti VPN u ruajt');
    } };
}
// files to and from the device through cgi-io (upload / backup), with the session's rights
async function upload(file, path) {
  const fd = new FormData(); fd.append('sessionid', K.sid); fd.append('filename', path); fd.append('filedata', file);
  const r = await fetch('/cgi-bin/cgi-upload', { method: 'POST', body: fd });
  if (!r.ok) throw new Error(`Ngarkimi dështoi (${r.status})`);
}
async function pBackup() {
  return { html: `<h2>Backup / Rikthim</h2><div class="grid"><div class="card"><h4>Backup</h4><p class="note">Ruan të gjitha cilësimet në një skedar në këtë kompjuter (përmban edhe fjalëkalimet e Wi-Fi: ruaje në vend të sigurt).</p><button class="btn" id="bk">Shkarko backup-in</button></div>
    <div class="card"><h4>Rikthim</h4><p class="note">Zgjidh një backup të KullaOS-it; pajisja i merr cilësimet dhe riniset.</p><input id="rf" type="file" accept=".tar.gz,.tgz"><div class="row" style="margin-top:10px"><button class="btn" id="rs">Rikthe dhe rinis</button></div></div></div>`,
    bind: () => {
      $('#bk').onclick = () => run(async () => {
        // cgi-backup reads a urlencoded body (as LuCI sends it), not multipart
        const r = await fetch('/cgi-bin/cgi-backup', { method: 'POST', headers: { 'Content-Type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ sessionid: K.sid }) });
        if (!r.ok) throw new Error(`Backup-i dështoi (${r.status})`);
        const a = document.createElement('a'); a.href = URL.createObjectURL(await r.blob());
        a.download = `kullaos-backup-${new Date().toISOString().slice(0, 10)}.tar.gz`; a.click();
      }, 'Backup-i u shkarkua');
      $('#rs').onclick = () => run(async () => {
        const f = $('#rf').files[0]; if (!f) throw new Error('Zgjidh skedarin e backup-it');
        await upload(f, '/tmp/backup.tar.gz');
        const r = await K.plugin('restore'); if (!r.result) throw new Error('Backup-i s\'u pranua: ' + (r.error || ''));
      }, 'Cilësimet u rikthyen; pajisja po riniset');
    } };
}
function verNewer(latest, current) {
  const p = s => (String(s || '').match(/\d+/g) || []).map(Number);
  const a = p(latest), b = p(current), n = Math.max(a.length, b.length);
  if (!a.length) return false;
  for (let i = 0; i < n; i++) { const d = (a[i] || 0) - (b[i] || 0); if (d !== 0) return d > 0; }
  return false;
}
function renderReleaseNotes(raw, verName) {
  let s = String(raw || '').replace(/\r\n/g, '\n').trim();
  if (!s) return '';
  if (verName) {
    const vp = verName.trim().replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    s = s.replace(new RegExp('^' + vp + '\\s*(?:[—–:-]+\\s*)?', 'i'), '').trim();
  }
  const fmtInline = t => esc(t).replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  let lead = '', items = [];
  const lines = s.split('\n').map(x => x.trim()).filter(Boolean);
  const bulletRe = /^[-*•]\s+/;
  if (lines.length > 1 || lines.some(l => bulletRe.test(l)) || s.includes(';')) {
    if (lines.length > 1 && !bulletRe.test(lines[0]) && lines.slice(1).some(l => bulletRe.test(l))) {
      lead = lines[0];
      items = lines.slice(1).map(l => l.replace(bulletRe, '').trim()).filter(Boolean);
    } else if (lines.some(l => bulletRe.test(l))) {
      items = lines.map(l => l.replace(bulletRe, '').trim()).filter(Boolean);
    } else {
      items = s.split(/\n|;\s*/).map(x => x.trim().replace(/\.$/, '')).filter(Boolean);
    }
  } else {
    const wm = /^(.+?)\s+with\s+(.+?)\.?$/i.exec(s);
    if (wm) {
      lead = wm[1].trim();
      items = wm[2].split(/,\s*(?:and\s+)?|\s+and\s+/i).map(x => x.trim().replace(/\.$/, '')).filter(Boolean);
    } else if ((s.match(/,/g) || []).length >= 2) {
      items = s.split(/,\s*(?:and\s+)?|\s+and\s+/i).map(x => x.trim().replace(/\.$/, '')).filter(Boolean);
    } else {
      lead = s;
    }
  }
  return `${lead ? `<p class="rn-lead">${fmtInline(lead)}</p>` : ''}${items.length ? `<div class="rn-grid">${items.map(it => `<div class="rn-item"><span class="rn-dot"></span><span class="rn-txt">${fmtInline(it)}</span></div>`).join('')}</div>` : ''}`;
}
async function pFirmware() {
  const ab = await K.plugin('about').catch(() => ({}));
  return { html: `<h2>Firmware</h2><div class="card"><dl class="kv"><dt>Versioni</dt><dd>${esc(ab.version || 'KullaOS')}</dd></dl>
    <label class="row" style="gap:8px;margin:14px 0 4px"><input id="fk" type="checkbox" checked> Mbaj cilësimet</label>
    <div id="fkp" class="row" style="gap:8px" hidden><input id="fkpw" type="password" placeholder="Fjalëkalimi i root" autocomplete="current-password"><button class="btn ghost" id="fkok">Konfirmo</button></div>
    <p class="note">Pa këtë, pajisja kthehet në cilësimet e fabrikës. Për ta fikur kërkohet fjalëkalimi i root.</p>
    <div class="row" style="margin-top:10px"><button class="btn ghost" id="uc">Kontrollo online</button><button class="btn" id="ud" hidden>Shkarko përditësimin</button></div>
    <div id="wn" class="whatsnew" hidden></div>
    <h3>Nga skedari</h3><div class="row"><input id="ff" type="file" accept=".bin"></div>
    <div class="row" style="margin-top:10px"><button class="btn ghost" id="fc">Ngarko dhe kontrollo</button><button class="btn" id="fi" disabled>Instalo</button></div>
    <div id="fprog" class="fwprog" hidden><div class="fwprog-top"><span class="fwprog-dot"></span><span class="fwprog-title" id="fpt"></span><span class="fwprog-pct" id="fpp">0%</span></div><div class="fwprog-bar"><i id="fpb"></i></div><div class="fwprog-sub" id="fps"></div></div>
    <pre id="fo" hidden></pre><p class="note">Mos e fik pajisjen gjatë instalimit (3–4 minuta); pastaj kjo faqe lidhet vetë.</p></div>
    <div class="card"><h3 style="margin-top:0">${tr('Ndryshimet')} · ${tr('Versioni aktual')}</h3><div id="cl"><p class="note">Duke lexuar…</p></div></div>`,
    bind: () => {
      let keepOff = false;
      $('#fk').onchange = () => { if (!$('#fk').checked && !keepOff) { $('#fk').checked = true; $('#fkp').hidden = false; $('#fkpw').focus(); } else if ($('#fk').checked) keepOff = false; };
      $('#fkok').onclick = () => run(async () => {
        const r = await fetch('/ubus', { method: 'POST', headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'call', params: ['00000000000000000000000000000000', 'session', 'login', { username: 'root', password: $('#fkpw').value, timeout: 1 }] }) }).then(x => x.json());
        $('#fkpw').value = '';
        if (r.result?.[0] !== 0) throw new Error('Fjalëkalimi është gabim');
        keepOff = true; $('#fk').checked = false; $('#fkp').hidden = true;
      }, null);
      K.plugin('changelog').then(c => {
        const cur = c.releases?.find(x => x.name === ab.version) || c.releases?.[0];
        $('#cl').innerHTML = cur
          ? `<div class="rn-wrap"><div class="rn-head"><div class="rn-title-row"><span class="rn-ver">${esc(cur.name)}</span><span class="pill ok">${esc(tr('Aktuale'))}</span></div>${cur.date ? `<span class="rn-date">${esc(cur.date)}</span>` : ''}</div>${renderReleaseNotes(cur.notes, cur.name)}</div>`
          : `<p class="note">${esc(tr("Ndryshimet s'u lexuan") + (c.error ? ': ' + c.error : ''))}</p>`;
      }).catch(e => { $('#cl').innerHTML = `<p class="note">${esc(e.message)}</p>`; });
      $('#uc').onclick = () => run(async () => {
        $('#fo').hidden = false; $('#fo').textContent = tr('Po kontrollohet…');
        let r; try { r = await K.plugin('updateCheck'); } catch (e) { r = { error: e.message || String(e) }; }
        if (r.error || !r.latest) {
          $('#fo').textContent = tr('Kontrolli online dështoi: ' + (r.error || 'no answer')) + '\n\nDiagnosis…';
          const d = await K.plugin('updateDiag').catch(e => ({ error: e.message }));
          $('#fo').textContent = $('#fo').textContent.replace('Diagnosis…', 'Diagnosis:\n' + Object.entries(d).map(([k, v]) => `${k}: ${v}`).join('\n'));
          return; }
        const newer = verNewer(r.latest, r.current);
        $('#wn').hidden = !newer; $('#fo').hidden = newer;
        if (newer) $('#wn').innerHTML = `<div class="wn-tag">${esc(tr('Çfarë ka të re'))}</div><div class="wn-title">${esc(r.latest)}</div>${renderReleaseNotes(r.notes, r.latest)}`;
        else $('#fo').textContent = tr(`Je në versionin më të ri (${r.current}).`);
        $('#ud').hidden = !newer;
      }, null);
      $('#ud').onclick = () => run(async () => {
        $('#fo').hidden = false; $('#fo').textContent = tr('Po shkarkohet…');
        const r = await K.plugin('updateDownload');
        $('#fo').textContent = tr(r.valid ? `${r.version} u shkarkua dhe u kontrollua (${(r.size / 1048576).toFixed(1)} MB). Shtyp Instalo.` : `Shkarkimi dështoi: ${r.error || r.output || ''}`);
        $('#fi').disabled = !r.valid;
      }, null);
      $('#fc').onclick = () => run(async () => {
        const f = $('#ff').files[0]; if (!f) throw new Error('Zgjidh skedarin e firmware-it');
        $('#fo').hidden = false; $('#fo').textContent = tr(`Po ngarkohet ${(f.size / 1048576).toFixed(1)} MB…`);
        await upload(f, '/tmp/firmware.bin');
        const r = await K.plugin('firmwareCheck');
        $('#fo').textContent = tr(r.valid ? `Imazhi është i vlefshëm për këtë pajisje (${(r.size / 1048576).toFixed(1)} MB).` : `Imazhi u refuzua:\n${r.output || r.error || ''}`);
        $('#fi').disabled = !r.valid;
      }, null);
      $('#fi').onclick = () => run(async () => {
        if (!$('#fk').checked && !keepOff) throw new Error('Fjalëkalimi i root kërkohet');
        sessionStorageSet('kb_upd', '');
        const r = await K.plugin('upgrade', { keep: $('#fk').checked }); if (!r.result) throw new Error(r.error || 'Instalimi dështoi');
        ['#uc', '#ud', '#fc', '#fi', '#ff'].forEach(s => { const e = $(s); if (e) e.disabled = true; });
        $('#fo').hidden = true; $('#wn').hidden = true; $('#fprog').hidden = false;
        $('#fpt').textContent = tr('Po instalohet… mos e fik pajisjen.');
        let sec = 0;
        let tm;
        const step = () => {
          const bar = $('#fpb'), pctEl = $('#fpp'), subEl = $('#fps');
          if (!bar || !pctEl || !subEl) { if (tm) clearInterval(tm); return; }
          sec++;
          const pct = Math.min(96, Math.round(sec < 25 ? (sec / 25) * 45 : sec < 90 ? 45 + ((sec - 25) / 65) * 40 : 85 + ((sec - 90) / 90) * 11));
          bar.style.width = `${pct}%`; pctEl.textContent = `${pct}%`;
          subEl.textContent = tr(sec < 25 ? 'Duke shkruar firmware-in…' : sec < 90 ? 'Pajisja po riniset…' : 'Duke pritur rilidhjen e KullaOS…');
        };
        step();
        tm = setInterval(step, 1000);
        try {
          await sleep(90000);
          for (let i = 0; i < 60; i++) {
            try {
              await fetch('/', { cache: 'no-store' });
              clearInterval(tm);
              if ($('#fpb')) { $('#fpb').style.width = '100%'; $('#fpp').textContent = '100%'; $('#fps').textContent = tr('KullaOS u rikthye — po rifreskohet…'); }
              await sleep(700);
              location.href = '/';
              return;
            } catch (e) { await sleep(5000); }
          }
        } finally { clearInterval(tm); }
      }, null);
    } };
}
const WIP = key => ({ html: `<h2>${TITLE[key] || key}</h2><div class="card"><span class="pill offp wip">Lidhet në hapin tjetër</span><p class="note">Kjo faqe s'është lidhur ende me sistemin.</p></div>` });

async function pageFor(p, s) {
  if (p === 'gjendja') return pStatus();
  if (p === 'shpejt') return pMode();
  if (p === 'diagnostike') return s ? pDiag(s) : { html: `<h2>Mjetet e diagnostikës</h2>${tiles(DIAG.map(d => [...d, ALL]))}` };
  if (!s) return { html: p === 'cilesimet' ? `<h2>Cilësimet e përgjithshme</h2>${tiles(GEN)}` : `<h2>Cilësimet e avancuara</h2>${Object.entries(ADV).map(([g, l]) => `<h3>${g}</h3>${tiles(l)}`).join('')}` };
  if (s === 'wireless') return pWireless();
  if (s === 'guest') return pGuest();
  if (s === 'ssids') return pSsids();
  if (s === 'vpn') return pVpn();
  if (s === 'vlan') return pVlan();
  if (s === 'wisp' || s === 'uplink') return pScan(s);
  if (s === 'acct') return pAcct();
  if (s === 'lan') {
    const net = await K.get('network'); const a = lanAddr(net.lan || {});
    return { html: `<h2>LAN</h2><div class="card"><div class="form"><label for="li">Adresa IP</label><div><input id="li" value="${esc(a.ip)}"></div>
      <label for="lm">Maska</label><div><input id="lm" value="${esc(a.mask)}"><div class="note">Pas ndryshimit hape faqen te adresa e re; ndryshimi kthehet vetë pas 90 s nëse s'konfirmohet.</div></div>
      <span></span><div><button class="btn" id="save">Ruaj dhe zbato</button></div></div></div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const ip = $('#li').value.trim(), m = $('#lm').value.trim(); if (ip4(ip)) throw new Error(ip4(ip)); if (ip4(m)) throw new Error('Maska: ' + ip4(m));
        await K.set('network', 'lan', { ipaddr: [`${ip}/${maskToPfx(m)}`] }); await K.del('network', 'lan', 'netmask').catch(() => {}); await K.apply(true); }, 'LAN u ruajt'); } }; }
  if (s === 'dmz') { const ip = await dmzGet(); return { html: `<h2>DMZ</h2><div class="card"><div class="form"><label for="dmz">IP e hostit DMZ</label><div><input id="dmz" value="${esc(ip)}" placeholder="bosh = fikur"><div class="note">Të gjitha portat nga interneti shkojnë te kjo pajisje.</div></div><span></span><div><button class="btn" id="save">Ruaj dhe zbato</button></div></div></div>`,
    bind: () => { $('#save').onclick = () => run(async () => { const v = $('#dmz').value.trim(); if (v && ip4(v)) throw new Error(ip4(v)); await dmzSet(v); await K.apply(); }, 'DMZ u ruajt'); } }; }
  if (s === 'backup') return pBackup();
  if (s === 'firmware') return pFirmware();
  if (['reboot', 'reset'].includes(s)) return pAction(s);
  if (LISTS[s]) return pList(s);
  if (FORMS[s]) return pForm(s, FORMS[s](), { risky: ['lan'].includes(s), create: s === 'ddns' ? { ddns: 'service' } : undefined });
  return WIP(s);
}
async function run(fn, ok) {
  try { await fn(); if (ok) toast(ok); if (ok) render(); }
  catch (e) { toast(e.message || String(e)); }
}
async function render() {
  const seq = ++renderSeq;
  clearPageTimers();
  $('#tabs').innerHTML = tabsFor().map(([p, l]) => `<button class="tab" role="tab" aria-selected="${p === page}" data-p="${p}">${l}</button>`).join('');
  document.querySelectorAll('.tab').forEach(b => b.onclick = () => go(b.dataset.p));
  $('#modename').textContent = `Mënyra: ${MODES[mode]}`;
  const m = $('#main'), bar = $('#topprog');
  const slowT = setTimeout(() => {
    if (seq !== renderSeq) return;
    if (bar) bar.hidden = false;
    m.classList.add('loading');
  }, 150);
  try {
    const r = await pageFor(page, sub);
    clearTimeout(slowT);
    if (seq !== renderSeq) return;
    if (bar) bar.hidden = true;
    m.classList.remove('loading');
    m.classList.toggle('wide', sub === 'clients');
    m.innerHTML = (sub ? back(page, (window.GROUP_OF || {})[sub]) : '') + r.html;
    m.querySelectorAll('[data-sub]').forEach(b => b.onclick = () => go(page, b.dataset.sub));
    m.querySelectorAll('[data-needmode]').forEach(b => b.onclick = () => toast(`Kjo faqe është vetëm në mënyrën ${MODES[b.dataset.needmode]}. Mënyra ndryshohet te Konfigurimi i shpejtë.`));
    m.querySelectorAll('[data-sub-go]').forEach(b => b.onclick = () => go(b.dataset.goP || 'avancuara', b.dataset.subGo));
    m.querySelectorAll('[data-back]').forEach(b => b.onclick = () => go(b.dataset.back, b.dataset.backsub || null));
    m.querySelectorAll('input[type=checkbox]').forEach(c => c.addEventListener('change', () => { const s = c.parentElement.querySelector('span'); if (s) s.textContent = tr(c.checked ? 'Ndezur' : 'Fikur'); }));
    m.querySelectorAll('.pwtog').forEach(b => b.onclick = () => { const i = document.getElementById(b.dataset.pw); if (!i) return; i.type = i.type === 'password' ? 'text' : 'password'; b.textContent = tr(i.type === 'password' ? 'SHOW' : 'HIDE'); });
    if (r.bind) r.bind();
    if (pendingScrollTop) { pendingScrollTop = false; window.scrollTo(0, 0); }
  } catch (e) {
    clearTimeout(slowT);
    if (seq !== renderSeq) return;
    if (bar) bar.hidden = true;
    m.classList.remove('loading');
    m.innerHTML = `<div class="card"><p>S'u lexua: ${esc(e.message)}</p></div>`;
  }
}
function applyTheme(t) {
  const dark = t === 'dark';
  document.documentElement.classList.toggle('dark', dark);
  try { localStorage.setItem('kb_theme', dark ? 'dark' : 'light'); } catch (e) {}
  const b = $('#themebtn'); if (b) b.textContent = dark ? 'LIGHT' : 'DARK';
}
applyTheme((() => { try { return localStorage.getItem('kb_theme') || 'light'; } catch (e) { return 'light'; } })());
const tb = $('#themebtn'); if (tb) tb.onclick = () => applyTheme(document.documentElement.classList.contains('dark') ? 'light' : 'dark');

window.showLogin = function () {
  clearPageTimers();
  document.body.classList.remove('boot'); $('#updwrap').hidden = true; sessionStorageSet('kb_upd', '');
  $('#tabs').innerHTML = ''; $('#logout').hidden = true; const cb = $('#cmdbtn'); if (cb) cb.hidden = true;
  $('#main').innerHTML = `<div class="card login"><div class="login-head"><span class="ldot"></span><span>CONNECT // KULLAOS</span></div><div class="row" style="gap:12px;margin-bottom:16px"><img src="kulla.svg" alt="" width="38" height="38" style="border-radius:10px"><div><h2 style="margin:0;font-size:20px">Hyrja</h2><div class="note" style="margin:2px 0 0">KullaOS Web Console</div></div></div><div class="form" style="grid-template-columns:1fr"><label for="u">Përdoruesi</label><input id="u" value="root"><label for="pw">Fjalëkalimi</label><input id="pw" type="password" autocomplete="current-password"><button class="btn" id="go" style="margin-top:6px">Hyr</button><div class="err" id="lerr"></div></div></div>`;
  const doLogin = async () => { try { await K.login($('#u').value, $('#pw').value); await start(); } catch (e) { $('#lerr').textContent = e.message; } };
  $('#go').onclick = doLogin; $('#pw').onkeydown = e => { if (e.key === 'Enter') doLogin(); };
};
async function openCmdPalette() {
  let ov = document.getElementById('cmdmod');
  if (ov) { ov.remove(); return; }
  const items = [];
  const addItems = (cat, p, arr) => arr.forEach(x => {
    const allowed = !x[3] || x[3].includes(mode);
    if (allowed && !x[5]) items.push({ label: tr(x[1]), cat: tr(cat), p, s: x[0] });
  });
  addItems('Cilësimet e përgjithshme', 'cilesimet', GEN);
  Object.entries(ADV).forEach(([g, l]) => addItems(g, 'avancuara', l));
  Object.entries(window.GROUPS || {}).forEach(([, [gt, l]]) => addItems(gt, 'cilesimet', l));
  DIAG.forEach(x => items.push({ label: tr(x[1]), cat: tr('Mjetet e diagnostikës'), p: 'diagnostike', s: x[0] }));
  const [hR, kb] = await Promise.all([K.plugin('hosts').catch(() => ({})), K.get('kullabox').catch(() => ({}))]);
  const names = kb.names || {};
  for (const [m, h] of Object.entries(hR.hosts || {})) {
    const nm = names[macKey(m)] || h.name || macVendor(m);
    items.push({ label: `${nm !== '–' ? nm : m} (${h.ip || m})`, cat: tr('Pajisjet'), p: 'cilesimet', s: 'devices' });
  }
  ov = document.createElement('div'); ov.id = 'cmdmod'; ov.className = 'cmd-bg';
  ov.innerHTML = `<div class="card cmd-box"><input id="cmdq" placeholder="${esc(tr('Kërko faqe ose pajisje…'))}" autocomplete="off"><div class="cmd-list" id="cmdl"></div></div>`;
  document.body.appendChild(ov);
  let idx = 0, shown = [];
  const draw = () => {
    const q = ($('#cmdq').value || '').trim().toLowerCase();
    shown = (q ? items.filter(x => `${x.label} ${x.cat}`.toLowerCase().includes(q)) : items).slice(0, 12);
    if (idx >= shown.length) idx = 0;
    $('#cmdl').innerHTML = shown.map((x, i) => `<button type="button" class="cmd-row${i === idx ? ' act' : ''}" data-ci="${i}"><span>${esc(x.label)}</span><span class="cmd-cat">${esc(x.cat)}</span></button>`).join('') || `<p class="note" style="margin:6px 4px">${esc(tr('Asnjë rezultat.'))}</p>`;
    document.querySelectorAll('[data-ci]').forEach(b => b.onclick = () => { const it = shown[+b.dataset.ci]; close(); go(it.p, it.s); });
  };
  const close = () => { ov.remove(); document.removeEventListener('keydown', onK); };
  const onK = e => {
    if (e.key === 'Escape') { close(); }
    else if (e.key === 'ArrowDown') { e.preventDefault(); if (shown.length) { idx = (idx + 1) % shown.length; draw(); } }
    else if (e.key === 'ArrowUp') { e.preventDefault(); if (shown.length) { idx = (idx - 1 + shown.length) % shown.length; draw(); } }
    else if (e.key === 'Enter' && shown[idx]) { e.preventDefault(); const it = shown[idx]; close(); go(it.p, it.s); }
  };
  document.addEventListener('keydown', onK);
  ov.onclick = e => { if (e.target === ov) close(); };
  $('#cmdq').oninput = () => { idx = 0; draw(); };
  draw(); $('#cmdq').focus();
}
async function start() {
  if (K.sid === NULL_SID) { window.showLogin(); return; }
  try { const kb = await K.get('kullabox').catch(e => { if (/Seanca|Access/.test(e.message)) throw e; return {}; }); await K.call('system', 'board'); mode = (kb.main && kb.main.mode) || 'router'; } catch (e) { window.showLogin(); return; }
  $('#logout').hidden = false; $('#logout').onclick = async () => { try { await K.call('session', 'destroy', {}); } catch (e) { /* gone */ } K.logout(); };
  const cbtn = $('#cmdbtn'); if (cbtn) { cbtn.hidden = false; cbtn.onclick = openCmdPalette; }
  if (!window.__cmdKeyBound) {
    window.__cmdKeyBound = true;
    document.addEventListener('keydown', e => { if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k' && K.sid !== NULL_SID) { e.preventDefault(); openCmdPalette(); } });
  }
  await render(); document.body.classList.remove('boot');
  updateBanner();
  // deep-link to a specific page (#s=key)
  const hs = /^#s=(\w+)/.exec(location.hash); if (hs) go(DIAG.some(d => d[0] === hs[1]) ? 'diagnostike' : hs[1] === 'mode' ? 'shpejt' : 'cilesimet', hs[1] === 'mode' ? null : hs[1]);
}
// "New update available" at the top, once per login session; its button goes straight to the download
async function updateBanner() {
  let r = null;
  try { r = JSON.parse(sessionStorageGet('kb_upd') || 'null'); } catch (e) { r = null; }
  if (!r) { try { r = await K.plugin('updateCheck'); sessionStorageSet('kb_upd', JSON.stringify(r)); } catch (e) { return; } }
  if (!r || r.error || !verNewer(r.latest, r.current)) { $('#updwrap').hidden = true; return; }
  $('#updbar').innerHTML = `<span class="upd-dot"></span><div class="upd-txt"><b>${esc(tr('Ka përditësim të ri'))}</b> <span>${esc(r.latest)}</span><small>${esc(tr('Versioni yt'))}: ${esc(r.current)}</small></div>
    <button class="btn" id="updgo">${esc(tr('Përditëso tani'))}</button><button class="upd-x" id="updx" aria-label="${esc(tr('Mbyll'))}">×</button>`;
  $('#updwrap').hidden = false;
  $('#updx').onclick = () => { $('#updwrap').hidden = true; };
  $('#updgo').onclick = async () => {
    $('#updwrap').hidden = true; go('cilesimet', 'firmware');
    for (let i = 0; i < 40 && !document.querySelector('#uc'); i++) await sleep(100);
    const uc = document.querySelector('#uc'); if (!uc) return;
    uc.click();
    for (let i = 0; i < 120 && document.querySelector('#ud')?.hidden; i++) await sleep(250);
    const ud = document.querySelector('#ud'); if (ud && !ud.hidden) ud.click();
  };
}
start();
