// KullaBox UI: what is more than one setting - VLANs, the operation mode, the uplink Wi-Fi, DMZ - as staged uci
// changes, so that K.apply(true) can roll all of it back. Nothing here needs code of its own on the device.
'use strict';
const ETH = [['wan', 'WAN'], ['lan1', 'LAN 1'], ['lan2', 'LAN 2'], ['lan3', 'LAN 3']];
const WIFI = [['default_radio0', 'Wi-Fi 2.4'], ['default_radio1', 'Wi-Fi 5']];
const BR = 'br-lan';
const byType = (all, t) => Object.values(all).filter(s => s['.type'] === t).sort((a, b) => a['.index'] - b['.index']);
// OpenWrt 25.12 keeps the LAN address as a list of CIDR ("192.168.1.1/24"); older configs as ipaddr + netmask
const pfxToMask = n => { const m = n <= 0 ? 0 : (0xffffffff << (32 - Math.min(32, n))) >>> 0; return [24, 16, 8, 0].map(sh => (m >>> sh) & 255).join('.'); };
function lanAddr(s) {
  const v = Array.isArray(s.ipaddr) ? s.ipaddr[0] : s.ipaddr || '';
  if (v.includes('/')) { const [ip, n] = v.split('/'); return { ip, mask: pfxToMask(+n), prefix: +n }; }
  const mask = s.netmask || '255.255.255.0';
  return { ip: v, mask, prefix: mask.split('.').reduce((a, o) => a + (+o).toString(2).split('1').length - 1, 0) };
}
const maskToPfx = m => m.split('.').reduce((a, o) => a + (+o).toString(2).split('1').length - 1, 0);
const asList = v => Array.isArray(v) ? v : (v ? String(v).split(/\s+/) : []);

async function brDevice(net) { return byType(net, 'device').find(d => d.name === BR); }

// ports with their link state, VLANs with each port's membership ("u", "t" or "")
async function vlanGet() {
  const [net, wl] = await Promise.all([K.get('network'), K.get('wireless')]);
  const ports = [];
  for (const [n, l] of ETH) {
    let st = {}; try { st = await K.call('network.device', 'status', { name: n }); } catch (e) { /* no such port */ }
    ports.push({ name: n, label: l, up: !!st.carrier, speed: st.speed && st.speed !== '-1F' ? st.speed.replace(/F$/, ' full').replace(/H$/, ' half') + ' Mbps' : '' });
  }
  for (const [s, l] of WIFI) ports.push({ name: s, label: l, up: wl[s] && wl[s].disabled !== '1', wifi: true });
  const br = await brDevice(net);
  const ifOf = dev => Object.values(net).find(s => s['.type'] === 'interface' && s.device === dev);
  let vlans = byType(net, 'bridge-vlan').filter(v => v.device === BR).map(v => {
    const p = {};
    asList(v.ports).forEach(x => { const [n, f = ''] = x.split(':'); p[n] = f.includes('t') ? 't' : 'u'; });
    const itf = ifOf(`${BR}.${v.vlan}`);
    for (const [s] of WIFI) if (itf && wl[s] && asList(wl[s].network).includes(itf['.name'])) p[s] = 'u';
    return { vid: +v.vlan, name: itf ? itf['.name'] : '', ports: p };
  });
  if (!vlans.length) {
    // no VLAN filtering yet: everything in the bridge is one untagged network
    const p = {}; asList(br && br.ports).forEach(n => p[n] = 'u');
    for (const [s] of WIFI) if (wl[s] && asList(wl[s].network).includes('lan')) p[s] = 'u';
    vlans = [{ vid: 1, name: 'lan', ports: p }];
  }
  return { ports, vlans };
}
// stages the bridge, its VLANs, an interface per VLAN and the Wi-Fi networks
async function vlanSet(vlans) {
  const net = await K.get('network');
  for (const v of vlans) {
    if (!(v.vid >= 1 && v.vid <= 4094)) throw new Error(`VLAN ${v.vid} s'është i vlefshëm`);
    if (!Object.values(v.ports).some(Boolean)) throw new Error(`VLAN ${v.vid} s'ka asnjë portë`);
  }
  for (const [n] of ETH) if (vlans.filter(v => v.ports[n] === 'u').length > 1) throw new Error(`${n} është „pa tag" në më shumë se një VLAN`);
  const kb = await K.get('kullabox').catch(() => ({}));
  if (['router', 'wisp'].includes((kb.main || {}).mode || 'router')) vlans.forEach(v => { delete v.ports.wan; });
  const br = await brDevice(net);
  const used = ETH.map(e => e[0]).filter(n => vlans.some(v => v.ports[n]));
  if (br) await K.set('network', br['.name'], { ports: used, vlan_filtering: '1' });
  for (const s of byType(net, 'bridge-vlan').filter(v => v.device === BR)) await K.del('network', s['.name']);
  const lanVid = (vlans.find(v => v.name === 'lan') || vlans[0]).vid;
  for (const v of vlans) {
    const ports = ETH.map(e => e[0]).filter(n => v.ports[n]).map(n => v.ports[n] === 'u' ? `${n}:u*` : `${n}:t`);
    await K.add('network', 'bridge-vlan', { device: BR, vlan: String(v.vid), ports });
    // the interface of this VLAN: "lan" for the management VLAN, otherwise an unmanaged one (L2 only)
    const name = v.vid === lanVid ? 'lan' : (v.name && v.name !== 'lan' ? v.name.replace(/[^a-z0-9_]/gi, '_').toLowerCase() : `vlan${v.vid}`);
    if (net[name]) await K.set('network', name, { device: `${BR}.${v.vid}` });
    else await K.add('network', 'interface', { device: `${BR}.${v.vid}`, proto: 'none' }, name);
    for (const [s] of WIFI) if (v.ports[s] === 'u') await K.set('wireless', s, { network: name });
  }
}
function encExtras(enc) {
  if (enc === 'sae') return { ieee80211w: '2', sae_pwe: '2' };
  if (enc === 'sae-mixed') return { ieee80211w: '1', sae_pwe: '2' };
  if (enc === 'psk2') return { ieee80211w: '0' };
  return {};
}
// the operation mode as Cudy names them; stored in kullabox.main.mode
async function modeSet(m) {
  const [net, wl] = await Promise.all([K.get('network'), K.get('wireless')]);
  const br = await brDevice(net);
  const ports = asList(br && br.ports).filter(p => p !== 'wan');
  const sta = Object.values(wl).find(s => s['.name'] === 'kb_sta');
  const relay = net.stabridge;
  const kb = await K.get('kullabox').catch(() => ({}));
  if (!kb.main) await K.add('kullabox', 'kullabox', { mode: m }, 'main'); else await K.set('kullabox', 'main', { mode: m });
  const router = m === 'router' || m === 'wisp';
  if (br) await K.set('network', br['.name'], { ports: m === 'ap' ? [...ports, 'wan'] : ports });
  await K.set('network', 'wan', { disabled: m === 'router' ? '0' : '1' });
  await K.set('network', 'wan6', { disabled: m === 'router' ? '0' : '1' });
  await K.set('network', 'lan', m === 'ap' || m === 'client' || m === 'ext'
    ? { proto: 'dhcp' } : { proto: 'static', ipaddr: [`${(net.lan && lanAddr(net.lan).ip) || '192.168.10.1'}/${(net.lan && lanAddr(net.lan).prefix) || 24}`] });
  if (router) await K.del('network', 'lan', 'netmask').catch(() => {});
  await K.set('dhcp', 'lan', { ignore: router ? '0' : '1' });
  if (!router && sta && m === 'ap') await K.del('wireless', 'kb_sta');
  if (m === 'router' && sta) await K.del('wireless', 'kb_sta');
  if (m !== 'ext' && m !== 'client' && relay) await K.del('network', 'stabridge');
  if (m === 'ext' || m === 'client') {
    if (!net.wwan) await K.add('network', 'interface', { proto: 'dhcp' }, 'wwan');
    if (!relay) await K.add('network', 'interface', { proto: 'relay', network: ['lan', 'wwan'] }, 'stabridge');
  }
  if (m === 'wisp' && !net.wwan) await K.add('network', 'interface', { proto: 'dhcp' }, 'wwan');
  for (const [s] of WIFI) if (wl[s]) await K.set('wireless', s, { disabled: m === 'client' ? '1' : '0' });
  // in WISP the Wi-Fi uplink is the internet: it joins the wan zone of the firewall
  const fw = await K.get('firewall');
  const wz = byType(fw, 'zone').find(z => z.name === 'wan');
  if (wz) { const n = asList(wz.network).filter(x => x !== 'wwan'); if (m === 'wisp') n.push('wwan'); await K.setList('firewall', wz['.name'], 'network', n); }
}
async function uplinkGet() {
  const wl = await K.get('wireless');
  const s = wl.kb_sta; if (!s) return {};
  return { ssid: s.ssid, band: s.device === 'radio0' ? '2.4 GHz' : '5 GHz' };
}
async function uplinkSet(n, band, key) {
  const v = { device: band === '2.4' ? 'radio0' : 'radio1', mode: 'sta', network: 'wwan', ssid: n.ssid, bssid: n.bssid, encryption: n.enc, key };
  if (n.enc === 'none') delete v.key;
  const wl = await K.get('wireless');
  if (wl.kb_sta) await K.set('wireless', 'kb_sta', v); else await K.add('wireless', 'wifi-iface', v, 'kb_sta');
}
// the Wi-Fi networks around, from iwinfo of the radio's first interface
async function scan(band) {
  const d = await K.call('iwinfo', 'devices');
  const devs = (d.devices || []);
  const dev = devs.find(x => band === '2.4' ? /phy0|radio0/.test(x) : /phy1|radio1/.test(x)) || devs[0];
  if (!dev) throw new Error('S\'u gjet radio Wi-Fi');
  const r = await K.call('iwinfo', 'scan', { device: dev });
  return (r.results || []).map(x => {
    const e = x.encryption || {}; const wpa = (e.wpa || []), auth = (e.authentication || []);
    const enc = !e.enabled ? 'none' : auth.includes('sae') && auth.includes('psk') ? 'sae-mixed' : auth.includes('sae') ? 'sae' : wpa.includes(2) ? 'psk2' : 'psk';
    return { ssid: x.ssid || '(i fshehur)', bssid: x.bssid, channel: x.channel, signal: x.signal, enc, encName: enc === 'none' ? 'E hapur' : enc.toUpperCase() };
  }).sort((a, b) => b.signal - a.signal);
}
// DMZ: one firewall redirect named KullaBox-DMZ to the given host (none = removed)
async function dmzSet(ip) {
  const fw = await K.get('firewall');
  for (const r of byType(fw, 'redirect').filter(r => r.name === 'KullaBox-DMZ')) await K.del('firewall', r['.name']);
  if (ip) await K.add('firewall', 'redirect', { name: 'KullaBox-DMZ', src: 'wan', dest: 'lan', dest_ip: ip, target: 'DNAT', proto: ['tcp', 'udp', 'icmp'] });
}
async function dmzGet() {
  const fw = await K.get('firewall');
  const r = byType(fw, 'redirect').find(r => r.name === 'KullaBox-DMZ');
  return r ? r.dest_ip : '';
}
// commands through rpcd's file plugin (allowed one by one in the ACL)
async function exec(cmd, params) {
  const r = await K.call('file', 'exec', { command: cmd, params });
  return (r.stdout || '') + (r.stderr || '');
}

/* ---------- guest network: its own bridge, subnet, DHCP and firewall zone (internet only) ---------- */
async function guestGet() {
  const [net, wl] = await Promise.all([K.get('network'), K.get('wireless')]);
  const g0 = wl.kb_guest0 || {}, g1 = wl.kb_guest1 || {}, g = g0.ssid ? g0 : g1;
  const gip = asList((net.guest || {}).ipaddr)[0] || '192.168.20.1';
  return { on24: !!wl.kb_guest0 && g0.disabled !== '1', on5: !!wl.kb_guest1 && g1.disabled !== '1', ssid: g.ssid || 'KullaOS-Guest',
    enc: g.encryption || 'sae-mixed', key: g.key || '', hidden: g.hidden === '1', ip: gip.split('/')[0] };
}
async function guestSet(o) {
  if (o.enc !== 'none' && (o.key.length < 8 || o.key.length > 63)) throw new Error('Fjalëkalimi duhet 8–63 shenja');
  const [net, dh, fw, wl] = await Promise.all([K.get('network'), K.get('dhcp'), K.get('firewall'), K.get('wireless')]);
  if (!byType(net, 'device').some(d => d.name === 'br-guest')) await K.add('network', 'device', { name: 'br-guest', type: 'bridge', bridge_empty: '1' });
  const nv = { device: 'br-guest', proto: 'static', ipaddr: [`${o.ip}/24`] };
  if (net.guest) { await K.set('network', 'guest', nv); await K.del('network', 'guest', 'netmask').catch(() => {}); }
  else await K.add('network', 'interface', nv, 'guest');
  if (!dh.guest) await K.add('dhcp', 'dhcp', { interface: 'guest', start: '100', limit: '100', leasetime: '2h' }, 'guest');
  if (!byType(fw, 'zone').some(z => z.name === 'guest')) {
    await K.add('firewall', 'zone', { name: 'guest', network: ['guest'], input: 'REJECT', output: 'ACCEPT', forward: 'REJECT' });
    await K.add('firewall', 'forwarding', { src: 'guest', dest: 'wan' });
    await K.add('firewall', 'rule', { name: 'KB-Guest-DHCP-DNS', src: 'guest', dest_port: ['53', '67'], proto: ['tcp', 'udp'], target: 'ACCEPT' });
  }
  for (const [s, r, on] of [['kb_guest0', 'radio0', o.on24], ['kb_guest1', 'radio1', o.on5]]) {
    const v = { device: r, mode: 'ap', network: 'guest', ssid: o.ssid, encryption: o.enc, key: o.key, hidden: o.hidden ? '1' : '0', isolate: '1', disabled: on ? '0' : '1', ...encExtras(o.enc) };
    if (o.enc === 'none') { delete v.key; delete v.ieee80211w; delete v.sae_pwe; }
    if (wl[s]) {
      await K.set('wireless', s, v);
      if (o.enc === 'none') { for (const k of ['key', 'ieee80211w', 'sae_pwe']) await K.del('wireless', s, k).catch(() => {}); }
    } else await K.add('wireless', 'wifi-iface', v, s);
  }
}

/* ---------- extra SSIDs, each in a network (VLAN interface) of its own choice ---------- */
async function ssidList() {
  const [wl, net] = await Promise.all([K.get('wireless'), K.get('network')]);
  const nets = Object.values(net).filter(s => s['.type'] === 'interface' && !['loopback', 'wan', 'wan6', 'wwan', 'stabridge'].includes(s['.name']) && !/^wg/.test(s['.name'])).map(s => s['.name']);
  const list = Object.values(wl).filter(s => s['.type'] === 'wifi-iface' && /^kb_ssid_/.test(s['.name']));
  return { nets, list: list.map(s => ({ id: s['.name'], ssid: s.ssid, band: s.device === 'radio0' ? '2.4 GHz' : '5 GHz', network: s.network, on: s.disabled !== '1', enc: s.encryption, key: s.key || '', hidden: s.hidden === '1' })) };
}
async function ssidAdd(o) {
  if (!o.ssid) throw new Error('Shkruaj emrin e SSID-it');
  if (o.enc !== 'none' && (o.key.length < 8 || o.key.length > 63)) throw new Error('Fjalëkalimi duhet 8–63 shenja');
  const n = Date.now().toString(36);
  for (const r of o.band === 'both' ? ['radio0', 'radio1'] : [o.band]) {
    const v = { device: r, mode: 'ap', network: o.network, ssid: o.ssid, encryption: o.enc, key: o.key, isolate: o.isolate ? '1' : '0', ...encExtras(o.enc) };
    if (o.enc === 'none') { delete v.key; delete v.ieee80211w; delete v.sae_pwe; }
    await K.add('wireless', 'wifi-iface', v, `kb_ssid_${n}_${r.slice(-1)}`);
  }
}

/* ---------- WireGuard server (wg0) and client (wgc); keys made in the browser (X25519) ---------- */
const b64 = u8 => btoa(String.fromCharCode(...u8));
async function wgKeys() {
  if (!crypto.subtle) throw new Error('Shfletuesi s\'lejon krijimin e çelësave (duhet HTTPS ose localhost)');
  const k = await crypto.subtle.generateKey({ name: 'X25519' }, true, ['deriveBits']);
  const priv = new Uint8Array(await crypto.subtle.exportKey('pkcs8', k.privateKey)).slice(-32);
  const pub = new Uint8Array(await crypto.subtle.exportKey('raw', k.publicKey));
  return { priv: b64(priv), pub: b64(pub) };
}
async function wgPub(privB64) {
  // the public key of a stored private key: import it back through PKCS#8
  const head = [48, 46, 2, 1, 0, 48, 5, 6, 3, 43, 101, 110, 4, 34, 4, 32];
  const raw = Uint8Array.from(atob(privB64), c => c.charCodeAt(0));
  const k = await crypto.subtle.importKey('pkcs8', new Uint8Array([...head, ...raw]), { name: 'X25519' }, true, ['deriveBits']);
  const jwk = await crypto.subtle.exportKey('jwk', k);
  return btoa(atob(jwk.x.replace(/-/g, '+').replace(/_/g, '/')));
}
async function wgServerGet() {
  const net = await K.get('network');
  const s = net.wg0; if (!s) return { on: false, port: '51820', ip: '10.10.10.1', peers: [] };
  const peers = byType(net, 'wireguard_wg0').map(p => ({ id: p['.name'], name: p.description || '', ip: asList(p.allowed_ips)[0] || '', pub: p.public_key }));
  return { on: s.disabled !== '1', port: s.listen_port || '51820', ip: (asList(s.addresses)[0] || '10.10.10.1/24').split('/')[0], peers, priv: s.private_key };
}
async function wgServerSet(o) {
  const [net, fw] = await Promise.all([K.get('network'), K.get('firewall')]);
  if (!(+o.port >= 1 && +o.port <= 65535)) throw new Error('Porta duhet 1–65535');
  if (!net.wg0) { const k = await wgKeys(); await K.add('network', 'interface', { proto: 'wireguard', private_key: k.priv }, 'wg0'); }
  await K.set('network', 'wg0', { listen_port: String(o.port), addresses: [`${o.ip}/24`], disabled: o.on ? '0' : '1' });
  const lz = byType(fw, 'zone').find(z => z.name === 'lan');
  if (lz && !asList(lz.network).includes('wg0')) await K.set('firewall', lz['.name'], { network: [...asList(lz.network), 'wg0'] });
  const r = byType(fw, 'rule').find(x => x.name === 'KB-WireGuard');
  const rv = { name: 'KB-WireGuard', src: 'wan', proto: ['udp'], dest_port: String(o.port), target: 'ACCEPT', enabled: o.on ? '1' : '0' };
  if (r) await K.set('firewall', r['.name'], rv); else await K.add('firewall', 'rule', rv);
}
// a new client: its keys, its address, and the configuration for the phone or PC
async function wgPeerAdd(name, endpoint) {
  const sv = await wgServerGet();
  if (!sv.priv) throw new Error('Ndize dhe ruaje serverin së pari');
  const used = sv.peers.map(p => +p.ip.split('/')[0].split('.')[3]);
  let n = 2; while (used.includes(n)) n++;
  const base = sv.ip.split('.').slice(0, 3).join('.');
  const k = await wgKeys();
  await K.add('network', 'wireguard_wg0', { description: name || `klienti-${n}`, public_key: k.pub, allowed_ips: [`${base}.${n}/32`] });
  const conf = `[Interface]\nPrivateKey = ${k.priv}\nAddress = ${base}.${n}/24\nDNS = ${sv.ip}\n\n[Peer]\nPublicKey = ${await wgPub(sv.priv)}\nEndpoint = ${endpoint}:${sv.port}\nAllowedIPs = 0.0.0.0/0\nPersistentKeepalive = 25\n`;
  return conf;
}
async function wgClientGet() {
  const [net, fw] = await Promise.all([K.get('network'), K.get('firewall')]);
  const c = net.wgc || {}, p = byType(net, 'wireguard_wgc')[0] || {};
  const f = byType(fw, 'forwarding').find(x => x.src === 'lan' && x.dest === 'wan');
  const ep = p.endpoint_host ? (p.endpoint_port ? `${p.endpoint_host}:${p.endpoint_port}` : p.endpoint_host) : '';
  return { on: !!net.wgc && c.disabled !== '1', address: asList(c.addresses)[0] || '', pub: p.public_key || '', endpoint: ep, all: p.route_allowed_ips !== '0', kill: !!(f && f.enabled === '0') };
}
async function wgClientSet(o) {
  const net = await K.get('network');
  const priv = o.priv || (net.wgc && net.wgc.private_key) || '';
  if (!priv || !o.pub || !o.endpoint || !o.address) throw new Error('Plotëso të gjitha fushat e klientit');
  const iv = { proto: 'wireguard', private_key: priv, addresses: [o.address], disabled: o.on ? '0' : '1' };
  if (net.wgc) await K.set('network', 'wgc', iv); else await K.add('network', 'interface', iv, 'wgc');
  for (const p of byType(net, 'wireguard_wgc')) await K.del('network', p['.name']);
  const ep = String(o.endpoint || '').trim();
  let host = ep, port = '51820';
  if (ep.startsWith('[')) { const m = /^\[([^\]]+)\](?::(\d+))?$/.exec(ep); if (m) { host = m[1]; if (m[2]) port = m[2]; } }
  else { const ci = ep.lastIndexOf(':'); if (ci > 0 && ep.indexOf(':') === ci) { host = ep.slice(0, ci); port = ep.slice(ci + 1) || '51820'; } }
  await K.add('network', 'wireguard_wgc', { public_key: o.pub, endpoint_host: host, endpoint_port: port, allowed_ips: ['0.0.0.0/0'], route_allowed_ips: o.all ? '1' : '0', persistent_keepalive: '25' });
  await vpnZone('wgc', o.kill);
}
// the VPN clients' own firewall zone (masquerade); with the kill switch the LAN reaches the internet only through it
async function vpnZone(itf, kill) {
  const fw = await K.get('firewall');
  const wz = byType(fw, 'zone').find(z => z.name === 'wan');
  if (wz && asList(wz.network).includes(itf)) await K.setList('firewall', wz['.name'], 'network', asList(wz.network).filter(x => x !== itf));
  const vz = byType(fw, 'zone').find(z => z.name === 'vpn');
  if (vz) { if (!asList(vz.network).includes(itf)) await K.set('firewall', vz['.name'], { network: [...asList(vz.network), itf] }); }
  else { await K.add('firewall', 'zone', { name: 'vpn', network: [itf], input: 'REJECT', output: 'ACCEPT', forward: 'REJECT', masq: '1', mtu_fix: '1' }); await K.add('firewall', 'forwarding', { src: 'lan', dest: 'vpn' }); }
  if (kill !== undefined) {
    const f = byType(fw, 'forwarding').find(x => x.src === 'lan' && x.dest === 'wan');
    if (f) await K.set('firewall', f['.name'], { enabled: kill ? '0' : '1' });
  }
}
