// KullaBox: the rest of Cudy's factory pages, each wired to OpenWrt (uci, firewall, cron, nftables) through the
// kullabox plugin. Loaded after pages.js: it fills the menus in Cudy's order and adds its pages to pageFor.
'use strict';
const NOPKG = 'Kjo veçori s\'është ende në KullaBox (kërkon një paketë që s\'është në imazh).';
const DAYS = [['mon', 'Hën'], ['tue', 'Mar'], ['wed', 'Mër'], ['thu', 'Enj'], ['fri', 'Pre'], ['sat', 'Sht'], ['sun', 'Die']];
const DOW = { mon: 1, tue: 2, wed: 3, thu: 4, fri: 5, sat: 6, sun: 0 };
const hhmm = v => /^([01]\d|2[0-3]):[0-5]\d$/.test(v) ? '' : 'ora duhet HH:MM';
const days = (id, on) => `<div class="row" style="gap:8px">${DAYS.map(([k, l]) => `<label class="row" style="gap:4px;font-size:13px"><input id="${id}_${k}" type="checkbox" ${on.includes(k) ? 'checked' : ''} aria-label="${l}"> ${l}</label>`).join('')}</div>`;
const daysOf = id => DAYS.map(d => d[0]).filter(k => $(`#${id}_${k}`).checked);
const dowList = ds => ds.length === 7 ? '*' : ds.map(d => DOW[d]).join(',');
const field = (l, html, help) => `<label>${l}</label><div>${html}${help ? `<div class="note">${help}</div>` : ''}</div>`;
const form = (rows, btn = 'Ruaj dhe zbato', id = 'save') => `<div class="form">${rows.join('')}<span></span><div class="row"><button class="btn" id="${id}">${btn}</button></div></div>`;
const inp = (id, v, ph = '', t = 'text') => `<input id="${id}" type="${t}" value="${esc(v ?? '')}" placeholder="${esc(ph)}">`;
const cb = (id, on) => `<label class="row" style="gap:8px"><input id="${id}" type="checkbox" ${on ? 'checked' : ''}> <span>${on ? 'Ndezur' : 'Fikur'}</span></label>`;
async function kbSection(name) { const kb = await K.get('kullabox').catch(() => ({})); return kb[name] || null; }
async function kbSet(name, values) { if (await kbSection(name)) await K.set('kullabox', name, values); else await K.add('kullabox', 'kullabox', values, name); }
const card = (t, body) => ({ html: `<h2>${t}</h2><div class="card">${body}</div>` });

const FEAT = {
  // ---------------- Parental control (Cudy: profile -> devices -> online time -> web filter) ----------------
  async parental() {
    const fw = await K.get('firewall');
    const rules = byType(fw, 'rule').filter(r => (r.name || '').startsWith('KB-PC '));
    const kb = await kbSection('parental');
    const words = asList(kb && kb.words);
    return { html: `<h2>Kontrolli prindëror</h2><div class="grid">
      <div class="card"><h4>Profilet</h4><div class="scroll"><table><tr><th>Profili</th><th>Pajisja (MAC)</th><th>Interneti lejohet</th><th>Ditët</th><th></th></tr>
      ${rules.length ? rules.map(r => `<tr><td>${esc(r.name.slice(6))}</td><td>${esc(r.src_mac)}</td><td>${esc(r.stop_time || '')}–${esc(r.start_time || '')}</td><td>${esc(asList(r.weekdays).join(' ') || 'çdo ditë')}</td><td><button class="btn ghost" data-rm="${r['.name']}">Hiq</button></td></tr>`).join('') : '<tr><td colspan="5" class="note">Asnjë profil ende.</td></tr>'}</table></div>
      <h4 style="margin-top:16px">Shto profil</h4>${form([field('Emri', inp('pn', '', 'Fëmijët')), field('MAC e pajisjes', inp('pm', '', 'aa:bb:cc:dd:ee:ff')),
        field('Interneti lejohet nga', inp('pf', '08:00')), field('deri', inp('pt', '22:00')), field('Ditët', days('pd', DAYS.map(d => d[0])))], 'Shto dhe zbato', 'padd')}</div>
      <div class="card"><h4>Filtri i uebit</h4><p class="note">Domenet e bllokuara për të gjithë rrjetin (fjalë kyçe ose domene, p.sh. tiktok.com).</p>
      ${form([field('Domenet', `<textarea id="pw" rows="5" style="max-width:360px">${esc(words.join('\n'))}</textarea>`)], 'Ruaj filtrin', 'pws')}</div></div>`,
      bind: () => {
        document.querySelectorAll('[data-rm]').forEach(b => b.onclick = () => run(async () => { await K.del('firewall', b.dataset.rm); await K.apply(); }, 'Profili u hoq'));
        $('#padd').onclick = () => run(async () => {
          const m = $('#pm').value.trim(), f = $('#pf').value.trim(), t = $('#pt').value.trim(), ds = daysOf('pd');
          if (!/^([0-9a-f]{2}:){5}[0-9a-f]{2}$/i.test(m)) throw new Error('MAC e pavlefshme');
          if (hhmm(f) || hhmm(t)) throw new Error('Ora duhet HH:MM');
          if (!ds.length) throw new Error('Zgjidh të paktën një ditë');
          // blocked outside the allowed hours: from "deri" until "nga" (fw4 handles the wrap past midnight)
          await K.add('firewall', 'rule', { name: `KB-PC ${$('#pn').value.trim() || m}`, src: 'lan', dest: 'wan', src_mac: m, start_time: `${t}:00`, stop_time: `${f}:00`, weekdays: ds.length === 7 ? [] : ds, target: 'REJECT' });
          await K.apply();
        }, 'Profili u shtua');
        $('#pws').onclick = () => run(async () => { const w = $('#pw').value.split(/[\s,]+/).map(x => x.trim().toLowerCase()).filter(x => /^[a-z0-9.-]+$/.test(x)); await kbSet('parental', { words: w }); await domainsApply(); await K.apply(); }, 'Filtri u ruajt');
      } };
  },
  // ---------------- Domain filter (Cudy: Security > Domain Filter) ----------------
  async domf() {
    const kb = await kbSection('domains');
    return { html: `<h2>Filtri i domeneve</h2><div class="card">${form([field('Ndezur', cb('de', kb && kb.enabled === '1')),
      field('Domenet e bllokuara', `<textarea id="dl" rows="7" style="max-width:360px">${esc(asList(kb && kb.list).join('\n'))}</textarea>`, 'Një për rresht. Bllokohen edhe nëndomenet (p.sh. example.com bllokon www.example.com).')])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => { const l = $('#dl').value.split(/[\s,]+/).map(x => x.trim().toLowerCase()).filter(x => /^[a-z0-9.-]+$/.test(x)); await kbSet('domains', { enabled: $('#de').checked ? '1' : '0', list: l }); await domainsApply(); await K.apply(); }, 'Filtri i domeneve u ruajt'); } };
  },
  // ---------------- Wi-Fi schedule ----------------
  async wsch() {
    const j = (await K.plugin('cronGet')).jobs || {}; const kb = await kbSection('wsch') || {};
    return { html: `<h2>Orari i Wi-Fi</h2><div class="card">${form([field('Ndezur', cb('we', kb.enabled === '1')), field('Fik Wi-Fi në', inp('wf', kb.off || '00:00')), field('Ndize në', inp('wo', kb.on || '06:00')), field('Ditët', days('wd', asList(kb.days).length ? asList(kb.days) : DAYS.map(d => d[0])))])}
      <p class="note">${Object.keys(j).includes('wsch') ? 'Orari është aktiv.' : 'Orari s\'është aktiv.'}</p></div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const f = $('#wf').value.trim(), o = $('#wo').value.trim(), ds = daysOf('wd'); if (hhmm(f) || hhmm(o)) throw new Error('Ora duhet HH:MM'); if (!ds.length) throw new Error('Zgjidh ditët');
        const on = $('#we').checked; await kbSet('wsch', { enabled: on ? '1' : '0', off: f, on: o, days: ds }); await K.apply();
        const [fh, fm] = f.split(':').map(Number), [oh, om] = o.split(':').map(Number), dw = dowList(ds);
        const r = await K.plugin('cronSet', { name: 'wsch', lines: on ? [`${fm} ${fh} * * ${dw} wifi down`, `${om} ${oh} * * * wifi up`] : [] }); if (!r.result) throw new Error(r.error);
      }, 'Orari i Wi-Fi u ruajt'); } };
  },
  // ---------------- Timed reboot ----------------
  async treboot() {
    const kb = await kbSection('treboot') || {};
    return { html: `<h2>Rinisja me orar</h2><div class="card">${form([field('Ndezur', cb('re', kb.enabled === '1')), field('Ora', inp('rt', kb.time || '04:00')), field('Ditët', days('rd', asList(kb.days).length ? asList(kb.days) : ['sun']))])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const t = $('#rt').value.trim(), ds = daysOf('rd'); if (hhmm(t)) throw new Error('Ora duhet HH:MM'); if (!ds.length) throw new Error('Zgjidh ditët');
        const on = $('#re').checked; await kbSet('treboot', { enabled: on ? '1' : '0', time: t, days: ds }); await K.apply();
        const [h, m] = t.split(':').map(Number); const r = await K.plugin('cronSet', { name: 'treboot', lines: on ? [`${m} ${h} * * ${dowList(ds)} reboot`] : [] }); if (!r.result) throw new Error(r.error);
      }, 'Rinisja me orar u ruajt'); } };
  },
  // ---------------- Online detection ----------------
  async online() {
    const kb = await kbSection('online') || {}; const log = (await K.plugin('online')).log || '';
    return { html: `<h2>Kontrolli i internetit</h2><div class="card">${form([field('Ndezur', cb('oe', kb.enabled === '1')), field('Hosti', inp('oh', kb.host || '1.1.1.1')), field('Çdo (minuta)', inp('op', kb.period || '5', '', 'number'))])}
      <h4 style="margin-top:16px">Rezultatet e fundit</h4><pre>${esc(log.trim().split('\n').slice(-10).join('\n') || 'Asnjë ende.')}</pre></div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const h = $('#oh').value.trim(), p = Math.max(1, Math.min(59, +$('#op').value || 5)); if (!/^[A-Za-z0-9.:-]+$/.test(h)) throw new Error('Host i pavlefshëm');
        const on = $('#oe').checked; await kbSet('online', { enabled: on ? '1' : '0', host: h, period: String(p) }); await K.apply();
        const r = await K.plugin('cronSet', { name: 'online', lines: on ? [`*/${p} * * * * /usr/libexec/kullabox-online`] : [] }); if (!r.result) throw new Error(r.error);
      }, 'Kontrolli i internetit u ruajt'); } };
  },
  // ---------------- TTL (Cudy: Disabled / Extend / Spoof LAN / Custom) ----------------
  async ttl() {
    const kb = await kbSection('ttl') || {};
    return { html: `<h2>TTL</h2><div class="card">${form([field('TTL', sel('tm', [['off', 'Fikur'], ['extend', 'Zgjat (+1)'], ['spoof', 'Spoof LAN (64)'], ['custom', 'Custom']], kb.mode || 'off')), field('Vlera (Custom)', inp('tv', kb.value || '65', '', 'number'))])}
      <p class="note">Vendos TTL-në e paketave që dalin në internet (disa ofrues numërojnë pajisjet me TTL).</p></div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const m = $('#tm').value, v = Math.max(1, Math.min(255, +$('#tv').value || 65));
        const set = m === 'extend' ? 'ip ttl set ip ttl + 1' : m === 'spoof' ? 'ip ttl set 64' : `ip ttl set ${v}`;
        const rules = m === 'off' ? '' : `chain kb_ttl {\n\ttype filter hook postrouting priority mangle; policy accept;\n\toifname "wan" ${set}\n}`;
        const r = await K.plugin('nftSet', { name: 'ttl', rules }); if (!r.result) throw new Error(r.error);
        await kbSet('ttl', { mode: m, value: String(v) }); await K.apply();
      }, 'TTL u ruajt'); } };
  },
  // ---------------- QoS (Cudy: MAC/IP + download + upload) ----------------
  async qos() {
    const kb = await kbSection('qos') || {}; const list = asList(kb.rules).map(x => { const [ip, d, u, c] = x.split('|'); return { ip, d, u, c }; });
    return { html: `<h2>QoS</h2><div class="card"><div class="scroll"><table><tr><th>IP e pajisjes</th><th>Shkarkimi</th><th>Ngarkimi</th><th>Komenti</th><th></th></tr>
      ${list.length ? list.map((x, i) => `<tr><td>${esc(x.ip)}</td><td>${esc(x.d)} Mbps</td><td>${esc(x.u)} Mbps</td><td>${esc(x.c || '')}</td><td><button class="btn ghost" data-q="${i}">Hiq</button></td></tr>`).join('') : '<tr><td colspan="5" class="note">Asnjë kufi ende.</td></tr>'}</table></div>
      <h4 style="margin-top:16px">Shto kufi</h4>${form([field('IP e pajisjes', inp('qi', '', '192.168.10.50'), 'Jepi pajisjes IP fikse te IP/MAC Binding.'), field('Shkarkimi (Mbps)', inp('qd', '', '20', 'number')), field('Ngarkimi (Mbps)', inp('qu', '', '5', 'number')), field('Komenti', inp('qc', '', 'TV'))], 'Shto dhe zbato', 'qadd')}</div>`,
      bind: () => {
        const save = async l => {
          const rules = l.length ? `chain kb_qos {\n\ttype filter hook forward priority filter - 5; policy accept;\n${l.map(x => `\tip daddr ${x.ip} limit rate over ${Math.round(x.d * 125)} kbytes/second drop\n\tip saddr ${x.ip} limit rate over ${Math.round(x.u * 125)} kbytes/second drop`).join('\n')}\n}` : '';
          const r = await K.plugin('nftSet', { name: 'qos', rules }); if (!r.result) throw new Error(r.error);
          await kbSet('qos', { rules: l.map(x => [x.ip, x.d, x.u, x.c || ''].join('|')) }); await K.apply();
        };
        document.querySelectorAll('[data-q]').forEach(b => b.onclick = () => run(() => save(list.filter((_, i) => i !== +b.dataset.q)), 'Kufiri u hoq'));
        $('#qadd').onclick = () => run(async () => { const ip = $('#qi').value.trim(), d = +$('#qd').value, u = +$('#qu').value; if (ip4(ip)) throw new Error(ip4(ip)); if (!(d > 0 && u > 0)) throw new Error('Shpejtësitë duhet > 0'); await save([...list, { ip, d, u, c: $('#qc').value.trim().replace(/\|/g, '') }]); }, 'Kufiri u shtua');
      } };
  },
  // ---------------- ALG (protocol helpers) ----------------
  async alg() {
    const fw = await K.get('firewall'); const d = byType(fw, 'defaults')[0] || {};
    return { html: `<h2>ALG</h2><div class="card">${form([field('Ndihmësit e protokolleve (SIP, FTP, PPTP, …)', cb('ah', d.auto_helper !== '0'), 'Lejon protokollet që hapin lidhje shtesë të kalojnë NAT-in.')])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => { await K.set('firewall', d['.name'], { auto_helper: $('#ah').checked ? '1' : '0' }); await K.apply(); }, 'ALG u ruajt'); } };
  },
  // ---------------- IPv6 ----------------
  async ipv6() {
    const [net, dh] = await Promise.all([K.get('network'), K.get('dhcp')]);
    const w6 = net.wan6 || {}, l = dh.lan || {};
    const mode = w6.disabled === '1' ? 'off' : w6.proto === 'static' ? 'static' : l.ra === 'relay' ? (w6.kb_pass === '1' ? 'pass' : 'relay') : 'dynamic';
    return { html: `<h2>IPv6</h2><div class="card">${form([field('Lloji', sel('v6', [['dynamic', 'Dinamik (SLAAC/DHCPv6)'], ['relay', 'Relay'], ['pass', 'Passthrough'], ['static', 'Statik'], ['off', 'Fikur']], mode), 'Dinamik: ruteri merr një prefiks nga ofruesi dhe ua ndan pajisjeve. Relay/Passthrough: e kalon IPv6 të ofruesit te LAN-i. 464XLAT, MAP-E dhe DS-Lite duan paketa që s\'janë në imazh.'),
      field('Adresa (Statik)', inp('v6a', asList(w6.ip6addr)[0] || '', '2001:db8::2/64')), field('Gateway (Statik)', inp('v6g', w6.ip6gw || '', '2001:db8::1')), field('Prefiksi për LAN (Statik)', inp('v6p', w6.ip6prefix || '', '2001:db8:1::/56'))])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        let m = $('#v6').value; const pass = m === 'pass'; if (pass) m = 'relay';
        if (m === 'static') { const a = $('#v6a').value.trim(), g = $('#v6g').value.trim(); if (!/^[0-9a-f:]+\/\d+$/i.test(a) || !/^[0-9a-f:]+$/i.test(g)) throw new Error('Adresa dhe gateway IPv6 duhen'); await K.set('network', 'wan6', { disabled: '0', proto: 'static', ip6addr: [a], ip6gw: g, ip6prefix: $('#v6p').value.trim() ? [$('#v6p').value.trim()] : [] }); }
        else await K.set('network', 'wan6', { disabled: m === 'off' ? '1' : '0', proto: 'dhcpv6', kb_pass: pass ? '1' : '0' });
        await K.set('dhcp', 'lan', m === 'relay' ? { ra: 'relay', dhcpv6: 'relay', ndp: 'relay' } : m === 'off' ? { ra: 'disabled', dhcpv6: 'disabled' } : { ra: 'server', dhcpv6: 'server' });
        if (m === 'relay') { if (!dh.wan6) await K.add('dhcp', 'dhcp', { interface: 'wan6', master: '1', ra: 'relay', dhcpv6: 'relay', ndp: 'relay' }, 'wan6'); else await K.set('dhcp', 'wan6', { master: '1', ra: 'relay', dhcpv6: 'relay', ndp: 'relay' }); }
        else if (dh.wan6) await K.del('dhcp', 'wan6');
        await K.apply(true);
      }, 'IPv6 u ruajt'); } };
  },
  // ---------------- IGMP (snooping on the bridge, proxy from the internet to the LAN) ----------------
  async igmp() {
    const [net, ip] = await Promise.all([K.get('network'), K.get('igmpproxy').catch(() => ({}))]);
    const br = byType(net, 'device').find(d => d.name === 'br-lan') || {}; const px = byType(ip, 'igmpproxy')[0];
    return { html: `<h2>IGMP</h2><div class="card">${form([field('IGMP snooping', cb('is', br.igmp_snooping === '1'), 'Multicast-i (p.sh. IPTV) shkon vetëm te portat që e kërkojnë.'), field('IGMP proxy', cb('ip', !!px && byType(ip, 'phyint').length > 0 && (px.kb_on !== '0')), 'Kalon multicast-in e ofruesit (IPTV) nga interneti te LAN-i.'), field('Versioni', sel('iv', [['', 'Pa kufizim'], ['2', 'v2'], ['3', 'v3']], br.multicast_querier || ''))])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        await K.set('network', br['.name'], { igmp_snooping: $('#is').checked ? '1' : '0', ...($('#iv').value ? { multicast_igmp_version: $('#iv').value } : {}) });
        for (const s of Object.values(ip).filter(x => x['.type'] === 'phyint' || x['.type'] === 'igmpproxy')) await K.del('igmpproxy', s['.name']);
        if ($('#ip').checked) { await K.add('igmpproxy', 'igmpproxy', { quickleave: '1', kb_on: '1' }); await K.add('igmpproxy', 'phyint', { network: 'wan', zone: 'wan', direction: 'upstream', altnet: ['0.0.0.0/0'] }); await K.add('igmpproxy', 'phyint', { network: 'lan', zone: 'lan', direction: 'downstream' }); }
        await K.apply();
      }, 'IGMP u ruajt'); } };
  },
  // ---------------- Wake on LAN: wake now, or on a schedule ----------------
  async wol() {
    const ew = await K.get('etherwake').catch(() => ({})); const t = byType(ew, 'target'); const j = (await K.plugin('cronGet')).jobs || {};
    return { html: `<h2>Wake on LAN</h2><div class="card"><div class="scroll"><table><tr><th>Emri</th><th>MAC</th><th>Orari</th><th></th></tr>${t.length ? t.map(x => `<tr><td>${esc(x.name || '')}</td><td>${esc(x.mac)}</td><td>${esc(j['wol_' + x['.name']] ? j['wol_' + x['.name']].split(' ').slice(0, 5).join(' ') : '–')}</td><td class="row" style="gap:6px"><button class="btn ghost" data-wake="${esc(x.mac)}">Zgjoje tani</button><button class="btn ghost" data-rm="${x['.name']}">Hiq</button></td></tr>`).join('') : '<tr><td colspan="4" class="note">Asnjë pajisje.</td></tr>'}</table></div>
      <h4 style="margin-top:16px">Shto pajisje</h4>${form([field('Emri', inp('wn', '', 'PC i zyrës')), field('MAC', inp('wm', '', 'aa:bb:cc:dd:ee:ff')), field('Zgjoje me orar në', inp('wt', '', 'bosh = pa orar, p.sh. 07:30')), field('Ditët', days('wd', ['mon', 'tue', 'wed', 'thu', 'fri']))], 'Shto', 'wadd')}</div>`,
      bind: () => {
        document.querySelectorAll('[data-wake]').forEach(b => b.onclick = () => run(async () => { await exec('/usr/bin/etherwake', ['-b', '-i', 'br-lan', b.dataset.wake]); }, 'Paketa e zgjimit u dërgua'));
        document.querySelectorAll('[data-rm]').forEach(b => b.onclick = () => run(async () => { await K.plugin('cronSet', { name: 'wol_' + b.dataset.rm, lines: [] }); await K.del('etherwake', b.dataset.rm); await K.apply(); }, 'U hoq'));
        $('#wadd').onclick = () => run(async () => {
          const m = $('#wm').value.trim().toLowerCase(), t = $('#wt').value.trim(), ds = daysOf('wd');
          if (!/^([0-9a-f]{2}:){5}[0-9a-f]{2}$/.test(m)) throw new Error('MAC e pavlefshme'); if (t && hhmm(t)) throw new Error('Ora duhet HH:MM');
          const n = `kbwol${Date.now().toString(36)}`; await K.add('etherwake', 'target', { name: $('#wn').value.trim() || m, mac: m, enabled: '1' }, n); await K.apply();
          if (t) { const [h, mi] = t.split(':').map(Number); const r = await K.plugin('cronSet', { name: 'wol_' + n, lines: [`${mi} ${h} * * ${dowList(ds.length ? ds : DAYS.map(d => d[0]))} etherwake -b -i br-lan ${m}`] }); if (!r.result) throw new Error(r.error); }
        }, 'Pajisja u shtua');
      } };
  },
  // ---------------- IPTV/VLAN (Cudy: the ISP's VLAN on the internet port) ----------------
  async iptv() {
    const net = await K.get('network'); const dev = (net.wan || {}).device || 'wan'; const vid = /^wan\.(\d+)$/.exec(dev);
    return { html: `<h2>IPTV/VLAN</h2><div class="card">${form([field('VLAN i internetit', cb('ie', !!vid)), field('VLAN ID', inp('iv', vid ? vid[1] : '', '10', 'number'), 'Disa ofrues e dërgojnë internetin me VLAN (p.sh. 10, 35). Për portat IPTV përdor „VLAN dhe portat".')])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => { const on = $('#ie').checked, v = +$('#iv').value; if (on && !(v >= 1 && v <= 4094)) throw new Error('VLAN ID 1–4094'); const d = on ? `wan.${v}` : 'wan'; await K.set('network', 'wan', { device: d }); await K.set('network', 'wan6', { device: d }); await K.apply(true); }, 'VLAN i internetit u ruajt'); } };
  },
  // ---------------- LAN/WAN switch ----------------
  async lanwan() {
    const net = await K.get('network'); const br = byType(net, 'device').find(d => d.name === 'br-lan') || {}; const inLan = asList(br.ports).includes('wan');
    return { html: `<h2>LAN/WAN switch</h2><div class="card">${form([field('Porta WAN si LAN', cb('lw', inLan), 'P.sh. në WISP ose kur interneti vjen me Wi-Fi: porta WAN bëhet porta e katërt LAN.')])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => { const on = $('#lw').checked, p = asList(br.ports).filter(x => x !== 'wan'); if (on) p.push('wan'); await K.set('network', br['.name'], { ports: p }); await K.set('network', 'wan', { disabled: on ? '1' : '0' }); await K.apply(true); }, 'Porta u ndryshua'); } };
  },
  // ---------------- WPS ----------------
  async wps() {
    const wl = await K.get('wireless'); const on = ['default_radio0', 'default_radio1'].some(s => wl[s] && wl[s].wps_pushbutton === '1');
    return { html: `<h2>WPS</h2><div class="card">${form([field('WPS (butoni)', cb('wp', on), 'Vetëm me WPA2-PSK.')])}<div class="row" style="margin-top:14px"><button class="btn ghost" id="wgo">Nis lidhjen WPS (2 min)</button></div></div>`,
      bind: () => {
        $('#save').onclick = () => run(async () => { for (const s of ['default_radio0', 'default_radio1']) if (wl[s]) await K.set('wireless', s, { wps_pushbutton: $('#wp').checked ? '1' : '0' }); await K.apply(); }, 'WPS u ruajt');
        $('#wgo').onclick = () => run(async () => { const r = await K.plugin('wps'); if (!r.result) throw new Error('WPS s\'është ndezur te asnjë Wi-Fi'); }, 'Shtyp WPS te pajisja brenda 2 minutave');
      } };
  },
  // ---------------- LEDs ----------------
  async led() {
    const kb = await kbSection('led') || {};
    return { html: `<h2>LED</h2><div class="card">${form([field('Dritat e pajisjes', cb('lo', kb.off !== '1'))])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => { const on = $('#lo').checked; const r = await K.plugin('ledSet', { on }); if (!r.result) throw new Error('LED-et s\'u ndryshuan'); await kbSet('led', { off: on ? '0' : '1' }); await K.apply(); }, 'LED-et u ndryshuan'); } };
  },
  // ---------------- Administration (Cudy: local HTTPS only, remote management) ----------------
  async admin() {
    const [uh, fw] = await Promise.all([K.get('uhttpd'), K.get('firewall')]); const r = byType(fw, 'rule').find(x => x.name === 'KB-Remote-Admin');
    return { html: `<h2>Administrimi</h2><div class="card">${form([field('Vetëm HTTPS', cb('ah', (uh.main || {}).redirect_https === '1')),
      field('Menaxherët lokalë', `<textarea id="am" rows="3" style="max-width:360px" placeholder="bosh = të gjitha pajisjet">${esc(byType(fw, 'rule').filter(x => x.name === 'KB-Admin-MAC').map(x => x.src_mac).join('\n'))}</textarea>`, 'Vetëm këto MAC (një për rresht) hapin KullaBox-in dhe SSH-në. Shto patjetër MAC-un e kësaj pajisjeje.'),
      field('Qasja nga interneti', cb('ar', r && r.enabled !== '0'), 'Lejon hapjen e KullaBox-it nga jashtë (HTTPS). Mbaje fikur nëse s\'të duhet.'), field('Porta e jashtme', inp('ap', r ? r.src_dport : '8443', '', 'number')), field('Vetëm nga IP', inp('ai', r ? r.src_ip || '' : '', 'bosh = nga kudo'))])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        await K.set('uhttpd', 'main', { redirect_https: $('#ah').checked ? '1' : '0' });
        const on = $('#ar').checked, p = +$('#ap').value, ip = $('#ai').value.trim(); if (!(p >= 1024 && p <= 65535)) throw new Error('Porta 1024–65535'); if (ip && ip4(ip)) throw new Error(ip4(ip));
        for (const x of byType(fw, 'redirect').filter(x => x.name === 'KB-Remote-Admin')) await K.del('firewall', x['.name']);
        if (r) await K.del('firewall', r['.name']);
        if (on) { const v = { name: 'KB-Remote-Admin', src: 'wan', proto: ['tcp'], src_dport: String(p), dest_port: '443', target: 'DNAT' }; if (ip) v.src_ip = ip; await K.add('firewall', 'redirect', v); await K.add('firewall', 'rule', { name: 'KB-Remote-Admin', src: 'wan', proto: ['tcp'], dest_port: '443', target: 'ACCEPT', ...(ip ? { src_ip: ip } : {}) }); }
        for (const x of byType(fw, 'rule').filter(x => x.name === 'KB-Admin-MAC' || x.name === 'KB-Admin-Other')) await K.del('firewall', x['.name']);
        const macs = $('#am').value.split(/[\s,]+/).map(x => x.trim().toLowerCase()).filter(Boolean);
        for (const m of macs) if (!/^([0-9a-f]{2}:){5}[0-9a-f]{2}$/.test(m)) throw new Error(`MAC e pavlefshme: ${m}`);
        if (macs.length) { for (const m of macs) await K.add('firewall', 'rule', { name: 'KB-Admin-MAC', src: 'lan', src_mac: m, proto: ['tcp'], dest_port: '22 80 443', target: 'ACCEPT' }); await K.add('firewall', 'rule', { name: 'KB-Admin-Other', src: 'lan', proto: ['tcp'], dest_port: '22 80 443', target: 'REJECT' }); }
        await K.apply(macs.length > 0);
      }, 'Administrimi u ruajt'); } };
  },
  // ---------------- System time (zone, NTP, by hand) ----------------
  async time() {
    const sys = await K.get('system'); const s = byType(sys, 'system')[0] || {}; const ntp = sys.ntp || {};
    const zones = [['Europe/Belgrade', 'Europe/Belgrade (UTC+1)', 'CET-1CEST,M3.5.0,M10.5.0/3'], ['Europe/Tirane', 'Europe/Tirane (UTC+1)', 'CET-1CEST,M3.5.0,M10.5.0/3'], ['Europe/Berlin', 'Europe/Berlin (UTC+1)', 'CET-1CEST,M3.5.0,M10.5.0/3'], ['Europe/London', 'Europe/London', 'GMT0BST,M3.5.0/1,M10.5.0'], ['UTC', 'UTC', 'UTC']];
    return { html: `<h2>Ora e sistemit</h2><div class="card">${form([field('Ora tani', `<b>${new Date().toLocaleString('sq')}</b> <span class="note">(e këtij kompjuteri)</span>`), field('Zona kohore', sel('tz', zones.map(z => [z[0], z[1]]), s.zonename || 'UTC')), field('Ora nga interneti (NTP)', cb('tn', ntp.enabled !== '0')), field('Vendose me dorë', inp('tm', '', 'YYYY-MM-DD HH:MM'), 'Vetëm kur s\'ka internet; bosh = mos e ndrysho.')])}
      <div class="row" style="margin-top:12px"><button class="btn ghost" id="tsync">Merr orën nga ky kompjuter</button></div></div>`,
      bind: () => {
        $('#save').onclick = () => run(async () => {
          const z = zones.find(x => x[0] === $('#tz').value); await K.set('system', s['.name'], { zonename: z[0], timezone: z[2] }); await K.set('system', 'ntp', { enabled: $('#tn').checked ? '1' : '0' });
          const m = $('#tm').value.trim(); if (m) { const r = await K.plugin('setTime', { time: m }); if (!r.result) throw new Error('Ora duhet YYYY-MM-DD HH:MM'); }
          await K.apply();
        }, 'Ora u ruajt');
        $('#tsync').onclick = () => run(async () => { const d = new Date(), p = n => String(n).padStart(2, '0'); const r = await K.plugin('setTime', { time: `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}` }); if (!r.result) throw new Error('Ora s\'u vendos'); }, 'Ora u vendos');
      } };
  },
  // ---------------- Devices (Cudy: System Status > Devices) ----------------
  async devices() {
    const h = (await K.plugin('hosts')).hosts || {};
    return card('Pajisjet e lidhura', `<div class="scroll"><table><tr><th>Emri</th><th>IP</th><th>MAC</th><th>Ndërfaqja</th></tr>${Object.entries(h).map(([m, x]) => `<tr><td>${esc(x.name || '–')}</td><td>${esc(x.ip || '')}</td><td>${esc(m)}</td><td>${esc(x.dev || '')}</td></tr>`).join('') || '<tr><td colspan="4" class="note">Asnjë pajisje.</td></tr>'}</table></div>`);
  },
  // ---------------- Diagnosis (Cudy: status of Internet, Wireless, Devices, Services, System) ----------------
  async diagnosis() {
    const [ifs, wl, h] = await Promise.all([K.call('network.interface', 'dump'), K.get('wireless'), K.plugin('hosts').catch(() => ({}))]);
    const wan = (ifs.interface || []).find(i => i.interface === 'wan'), lan = (ifs.interface || []).find(i => i.interface === 'lan');
    let net = false; try { net = /bytes from/.test(await exec('/bin/ping', ['-c', '2', '-W', '2', '1.1.1.1'])); } catch (e) { /* no ping */ }
    const wifiOn = ['default_radio0', 'default_radio1'].filter(s => wl[s] && wl[s].disabled !== '1').length;
    const row = (l, ok, t) => `<dt>${l}</dt><dd><span class="pill ${ok ? 'ok' : 'offp'}">${t}</span></dd>`;
    window._diag = { time: new Date().toISOString(), internet: net, wan: wan && wan.up, lan: lan && lan.up, wifi: wifiOn, hosts: Object.keys(h.hosts || {}).length };
    return card('Diagnoza', `<div class="row" style="margin-bottom:12px"><button class="btn ghost" onclick="downloadReport()">Shkarko raportin</button></div><dl class="kv">${row('Interneti', net, net ? 'Në rregull' : 'Pa lidhje')}${row('WAN', !RT.includes(mode) || (wan && wan.up), RT.includes(mode) ? (wan && wan.up ? 'Lidhur' : 'Shkëputur') : 'S\'përdoret në këtë mënyrë')}${row('LAN', lan && lan.up, lan && lan.up ? 'Në rregull' : 'Problem')}${row('Wi-Fi', wifiOn > 0, `${wifiOn} rrjete të ndezura`)}${row('Pajisjet', true, `${Object.keys(h.hosts || {}).length} të njohura`)}</dl>`);
  },
  // ---------------- other VPN types: L2TP / PPTP client; OpenVPN client from a .ovpn file ----------------
  async vpn2() {
    const net = await K.get('network'); const v = net.vpnc || {};
    return { html: `<h2>VPN të tjera</h2><div class="grid"><div class="card"><h4>Klienti L2TP / PPTP</h4>${form([field('Ndezur', cb('ve', net.vpnc && v.disabled !== '1')), field('Lloji', sel('vt', [['l2tp', 'L2TP'], ['pptp', 'PPTP']], v.proto || 'l2tp')), field('Serveri', inp('vs', v.server || '', 'vpn.shembull.com')), field('Përdoruesi', inp('vu', v.username || '')), field('Fjalëkalimi', inp('vp', '', '', 'password'))], 'Ruaj dhe zbato', 'vsave')}</div>
      <div class="card"><h4>Klienti OpenVPN</h4><p class="note">Ngarko skedarin .ovpn nga ofruesi yt i VPN-it.</p><input id="of" type="file" accept=".ovpn,.conf"><div class="row" style="margin-top:10px"><button class="btn" id="osave">Ngarko dhe ndiz</button><button class="btn ghost" id="ooff">Fik</button></div></div>
      <div class="card"><h4>S'janë ende</h4><p class="note">Serveri OpenVPN, serverët L2TP/PPTP, ZeroTier dhe IPSec. ${NOPKG}</p></div></div>`,
      bind: () => {
        $('#vsave').onclick = () => run(async () => {
          const on = $('#ve').checked, val = { proto: $('#vt').value, server: $('#vs').value.trim(), username: $('#vu').value.trim(), disabled: on ? '0' : '1', defaultroute: '0', peerdns: '0' };
          if (on && (!val.server || !val.username)) throw new Error('Plotëso serverin dhe përdoruesin'); if ($('#vp').value) val.password = $('#vp').value;
          if (net.vpnc) await K.set('network', 'vpnc', val); else await K.add('network', 'interface', val, 'vpnc');
          await vpnZone('vpnc');
          await K.apply();
        }, 'Klienti VPN u ruajt');
        $('#osave').onclick = () => run(async () => { const f = $('#of').files[0]; if (!f) throw new Error('Zgjidh skedarin .ovpn'); await upload(f, '/etc/openvpn/kullabox.ovpn'); const ov = await K.get('openvpn').catch(() => ({})); const val = { enabled: '1', config: '/etc/openvpn/kullabox.ovpn' }; if (ov.kullabox) await K.set('openvpn', 'kullabox', val); else await K.add('openvpn', 'openvpn', val, 'kullabox'); await K.apply(); }, 'OpenVPN u ndez');
        $('#ooff').onclick = () => run(async () => { await K.set('openvpn', 'kullabox', { enabled: '0' }); await K.apply(); }, 'OpenVPN u fik');
      } };
  },
  // ---------------- Firewall (Cudy: SPI, WAN ping, protection) ----------------
  async fw() {
    const fw = await K.get('firewall'); const d = byType(fw, 'defaults')[0] || {}; const ping = byType(fw, 'rule').find(r => r.name === 'Allow-Ping');
    const wz = byType(fw, 'zone').find(z => z.name === 'wan') || {};
    return { html: `<h2>Firewall</h2><div class="card">${form([field('Firewall (SPI)', cb('fs', wz.input !== 'ACCEPT'), 'Bllokon lidhjet e paftuara nga interneti.'), field('Mbrojtja nga SYN flood', cb('ff', d.synflood_protect !== '0')),
      field('Përgjigju ping-ut nga interneti', cb('fp', ping && ping.enabled !== '0'))])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        await K.set('firewall', d['.name'], { synflood_protect: $('#ff').checked ? '1' : '0' });
        if (wz['.name']) await K.set('firewall', wz['.name'], { input: $('#fs').checked ? 'REJECT' : 'ACCEPT', forward: $('#fs').checked ? 'REJECT' : 'ACCEPT' });
        if (ping) await K.set('firewall', ping['.name'], { enabled: $('#fp').checked ? '1' : '0' });
        else if ($('#fp').checked) await K.add('firewall', 'rule', { name: 'Allow-Ping', src: 'wan', proto: ['icmp'], icmp_type: ['echo-request'], family: 'ipv4', target: 'ACCEPT' });
        await K.apply();
      }, 'Firewall u ruajt'); } };
  },
  // ---------------- not (yet) possible ----------------
  trig: async () => card('Port trigger', `<span class="pill offp">S'është ende</span><p class="note">Port trigger kërkon një modul të veçantë të kernelit që s'është në OpenWrt 25.12. Përdor Port forwards ose UPnP.</p>`),
  tr069: async () => card('TR069', `<span class="pill offp">S'është ende</span><p class="note">${NOPKG} Përdoret vetëm nga ofruesit për menaxhim në distancë.</p>`),
  portal: async () => card('Captive Portal', `<span class="pill offp">S'është ende</span><p class="note">${NOPKG}</p>`),
  lang: async () => card('Gjuha', `<p>Shqip</p><p class="note">KullaBox është tash vetëm në shqip.</p>`),
};
// a report for support: the diagnosis, the system and the log, as one text file
async function downloadReport() {
  try {
    const [b, i, log] = await Promise.all([K.call('system', 'board'), K.call('system', 'info'), exec('/sbin/logread', ['-l', '500'])]);
    const txt = `KullaBox - raporti\n${new Date().toString()}\n\nDiagnoza: ${JSON.stringify(window._diag || {})}\nPajisja: ${JSON.stringify(b)}\nSistemi: ${JSON.stringify(i)}\n\nRegjistri:\n${log}`;
    const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([txt], { type: 'text/plain' })); a.download = `kullabox-raporti-${new Date().toISOString().slice(0, 10)}.txt`; a.click();
  } catch (e) { toast(e.message); }
}
// dnsmasq: the domains of the domain filter and of the parental web filter, blocked for the whole network
async function domainsApply() {
  const kb = await K.get('kullabox').catch(() => ({}));
  const d = kb.domains || {}, p = kb.parental || {};
  const list = [...new Set([...(d.enabled === '1' ? asList(d.list) : []), ...asList(p.words)])];
  const dh = await K.get('dhcp'); const dm = byType(dh, 'dnsmasq')[0];
  const keep = asList(dm.address).filter(a => !/\/0\.0\.0\.0$|\/::$/.test(a) || !a.startsWith('/'));
  await K.set('dhcp', dm['.name'], { address: [...keep, ...list.flatMap(x => [`/${x}/0.0.0.0`, `/${x}/::`])] });
}
// menus in Cudy's order, with the new pages
(function () {
  const put = (arr, items) => { arr.length = 0; items.forEach(i => arr.push(i)); };
  put(ADV['Rrjeti'], [['vlan', 'VLAN dhe portat', 'net', ALL, 1], ['lanwan', 'LAN/WAN switch', 'sw', ['router', 'wisp']], ['lan', 'LAN', 'lan', ALL], ['guest', 'Rrjeti i mysafirëve', 'guest', RT], ['dhcp', 'Serveri DHCP', 'dhcp', ALL],
    ['ipv6', 'IPv6', 'v6', RT], ['igmp', 'IGMP', 'igmp', ALL], ['iptv', 'IPTV/VLAN', 'tv', ['router']], ['qos', 'QoS', 'qos', RT], ['dns', 'DNS i personalizuar', 'dns', RT], ['ddns', 'DDNS', 'ddns', RT],
    ['route', 'Rrugët statike', 'route', RT], ['fwd', 'Port forwards', 'fwd', RT], ['trig', 'Port trigger', 'trig', RT], ['dmz', 'DMZ', 'dmz', RT], ['online', 'Kontrolli i internetit', 'check', RT], ['ttl', 'TTL', 'ttl', RT], ['wol', 'Wake on LAN', 'wol', ALL], ['upnp', 'UPnP', 'upnp', RT]]);
  put(ADV['Siguria'], [['fw', 'Firewall', 'fw', RT], ['macf', 'Filtri MAC', 'mac', RT], ['ipf', 'Filtri IP', 'ipf', RT], ['domf', 'Filtri i domeneve', 'dom', RT], ['bind', 'IP/MAC Binding', 'bind', RT], ['wps', 'WPS', 'wifi', ALL], ['wsch', 'Orari i Wi-Fi', 'sched', ALL], ['alg', 'ALG', 'alg', RT]]);
  put(ADV['Sistemi'], [['time', 'Ora e sistemit', 'time', ALL], ['firmware', 'Firmware', 'fwup', ALL], ['backup', 'Backup / Rikthim', 'backup', ALL], ['admin', 'Administrimi', 'admin', ALL], ['acct', 'Llogaria e admin-it', 'acct', ALL],
    ['lang', 'Gjuha', 'lang', ALL], ['hostname', 'Emri i pajisjes', 'admin', ALL], ['treboot', 'Rinisja me orar', 'sched', ALL], ['reboot', 'Rinisja', 'reboot', ALL], ['reset', 'Rikthim në fabrikë', 'reset', ALL], ['led', 'LED', 'led', ALL], ['tr069', 'TR069', 'tr', ['router']]]);
  GEN.splice(0, GEN.length, ['wanmode', 'Mënyra e WAN', 'wan', ['router']], ['wisp', 'WISP', 'scan', ['wisp']], ['uplink', 'Rrjeti burim', 'scan', ['ext', 'client']], ['wireless', 'Wi-Fi', 'wifi', ALL], ['ssids', 'SSID shtesë me VLAN', 'ssid', ALL, 1],
    ['devices', 'Pajisjet', 'dev', ALL], ['vpn', 'VPN (WireGuard)', 'vpn', RT], ['vpn2', 'VPN të tjera', 'vpn', RT], ['parental', 'Kontrolli prindëror', 'guest', ['router']], ['portal', 'Captive Portal', 'portal', RT], ['firmware', 'Firmware', 'fwup', ALL]);
  DIAG.splice(0, DIAG.length, ['diagnosis', 'Diagnoza', 'diag'], ['ping', 'Ping', 'check'], ['traceroute', 'Traceroute', 'route'], ['nslookup', 'Nslookup', 'dns'], ['syslog', 'Regjistri i sistemit', 'log']);
  [...GEN, ...Object.values(ADV).flat(), ...DIAG].forEach(x => { TITLE[x[0]] = x[1]; });
  ['trig', 'tr069', 'portal'].forEach(k => { const t = [...GEN, ...Object.values(ADV).flat()].find(x => x[0] === k); if (t) t[5] = 'no'; });
  const base = pageFor;
  // eslint-disable-next-line no-global-assign
  pageFor = async (p, s) => (s && FEAT[s] && !(s === 'admin' && false)) ? FEAT[s]() : base(p, s);
})();
