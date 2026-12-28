// KullaBox: the rest of Cudy's factory pages, each wired to OpenWrt (uci, firewall, cron, nftables) through the
// kullabox plugin. Loaded after pages.js: it fills the menus in Cudy's order and adds its pages to pageFor.
'use strict';
const NOPKG = 'Kjo veçori s\'është ende në KullaOS (kërkon një paketë që s\'është në imazh).';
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
          const rv = { name: `KB-PC ${$('#pn').value.trim() || m}`, src: 'lan', dest: 'wan', src_mac: m, start_time: `${t}:00`, stop_time: `${f}:00`, target: 'REJECT' };
          if (ds.length < 7) rv.weekdays = ds;
          await K.add('firewall', 'rule', rv);
          await K.apply();
        }, 'Profili u shtua');
        $('#pws').onclick = () => run(async () => {
          const w = $('#pw').value.split(/[\s,]+/).map(x => x.trim().toLowerCase()).filter(x => /^[a-z0-9.-]+$/.test(x));
          if (!(await kbSection('parental'))) await K.add('kullabox', 'kullabox', {}, 'parental');
          await K.setList('kullabox', 'parental', 'words', w);
          await domainsApply(); await K.apply();
        }, 'Filtri u ruajt');
      } };
  },
  // ---------------- Domain filter (Cudy: Security > Domain Filter) ----------------
  async domf() {
    const kb = await kbSection('domains');
    return { html: `<h2>Filtri i domeneve</h2><div class="card">${form([field('Ndezur', cb('de', kb && kb.enabled === '1')),
      field('Domenet e bllokuara', `<textarea id="dl" rows="7" style="max-width:360px">${esc(asList(kb && kb.list).join('\n'))}</textarea>`, 'Një për rresht. Bllokohen edhe nëndomenet (p.sh. example.com bllokon www.example.com).')])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const l = $('#dl').value.split(/[\s,]+/).map(x => x.trim().toLowerCase()).filter(x => /^[a-z0-9.-]+$/.test(x));
        await kbSet('domains', { enabled: $('#de').checked ? '1' : '0' });
        await K.setList('kullabox', 'domains', 'list', l);
        await domainsApply(); await K.apply();
      }, 'Filtri i domeneve u ruajt'); } };
  },
  // ---------------- Wi-Fi schedule ----------------
  async wsch() {
    const [jR, kbR, stR] = await Promise.all([K.plugin('cronGet'), kbSection('wsch'), K.plugin('wschStatus').catch(() => ({}))]);
    const j = jR.jobs || {}, kb = kbR || {}, st = stR || {};
    const drift = st.routerEpoch ? Math.abs(Math.floor(Date.now() / 1000) - st.routerEpoch) > 120 : false;
    return { html: `<h2>Orari i Wi-Fi</h2><div class="card">
      <div class="row" style="gap:8px;flex-wrap:wrap;margin-bottom:14px;padding-bottom:12px;border-bottom:1px solid var(--line)">
        <span class="pill ${drift ? 'warnp' : 'ok'}">${esc(tr('Ora e ruterit'))}: ${esc(st.routerTime || '–')}</span>
        <span class="pill ${st.wifiUp === false ? 'warnp' : 'ok'}">Wi-Fi: ${st.wifiUp === false ? esc(tr('Fikur')) : esc(tr('Ndezur'))}</span>
        <span class="pill ${st.cronRunning ? 'ok' : 'offp'}">${esc(tr('Planifikuesi (cron)'))}: ${st.cronRunning ? esc(tr('Aktiv')) : esc(tr('Fikur'))}</span>
        ${drift ? `<button class="btn ghost sm" type="button" id="wsync">${esc(tr('Sinkronizo me këtë kompjuter'))}</button>` : ''}
      </div>
      ${form([field('Ndezur', cb('we', kb.enabled === '1')), field('Fik Wi-Fi në', inp('wf', kb.off || '00:00')), field('Ndize në', inp('wo', kb.on || '06:00')), field('Ditët', days('wd', asList(kb.days).length ? asList(kb.days) : DAYS.map(d => d[0])))])}
      <p class="note">${Object.keys(j).includes('wsch') ? tr('Orari është aktiv.') : tr("Orari s'është aktiv.")} ${esc(tr('Zbatohet menjëherë (brenda 2 sekondave) nëse jeni brenda orarit të fikjes.'))}</p>
      ${st.log ? `<h4 style="margin-top:16px">${esc(tr('Regjistri i orarit'))}</h4><pre id="wschlog">${esc(st.log.trim().split('\n').slice(-10).join('\n'))}</pre>` : ''}</div>`,
      bind: () => {
        const sb = $('#wsync');
        if (sb) sb.onclick = () => run(async () => {
          const d = new Date(), p = n => String(n).padStart(2, '0');
          const r = await K.plugin('setTime', { time: `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}` });
          if (!r.result) throw new Error("Ora s'u vendos");
        }, 'Ora u vendos');
        $('#save').onclick = () => run(async () => {
          const f = $('#wf').value.trim(), o = $('#wo').value.trim(), ds = daysOf('wd');
          if (hhmm(f) || hhmm(o)) throw new Error('Ora duhet HH:MM');
          if (!ds.length) throw new Error('Zgjidh ditët');
          const on = $('#we').checked;
          await kbSet('wsch', { enabled: on ? '1' : '0', off: f, on: o, days: ds });
          await K.apply();
          const r = await K.plugin('cronSet', { name: 'wsch', lines: on ? ['* * * * * /usr/libexec/kullabox-wsch'] : [] });
          if (!r.result) throw new Error(r.error);
          await K.plugin('wschApply').catch(() => {});
        }, 'Orari i Wi-Fi u ruajt');
      } };
  },
  // ---------------- Timed reboot ----------------
  async treboot() {
    const kb = await kbSection('treboot') || {};
    return { html: `<h2>Rinisja me orar</h2><div class="card">${form([field('Ndezur', cb('re', kb.enabled === '1')), field('Ora', inp('rt', kb.time || '04:00')), field('Ditët', days('rd', asList(kb.days).length ? asList(kb.days) : ['sun']))])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const t = $('#rt').value.trim(), ds = daysOf('rd'); if (hhmm(t)) throw new Error('Ora duhet HH:MM'); if (!ds.length) throw new Error('Zgjidh ditët');
        const on = $('#re').checked; await kbSet('treboot', { enabled: on ? '1' : '0', time: t, days: ds }); await K.apply();
        const [h, m] = t.split(':').map(Number); const r = await K.plugin('cronSet', { name: 'treboot', lines: on ? [`${m} ${h} * * ${dowList(ds)} /sbin/reboot`] : [] }); if (!r.result) throw new Error(r.error);
      }, 'Rinisja me orar u ruajt'); } };
  },
  // ---------------- Online detection + AP/Router Uplink Watchdog ----------------
  async online() {
    const [kb, log, wdLog, cronR] = await Promise.all([
      K.get('kullabox').catch(() => ({})), K.plugin('online').catch(() => ({ log: '' })), K.plugin('watchdogLog').catch(() => ({ log: '' })), K.plugin('cronGet').catch(() => ({ jobs: {} }))
    ]);
    const ol = kb.online || {}, wd = kb.watchdog || {}, wdOn = !!((cronR.jobs || {}).watchdog);
    return { html: `<h2>Kontrolli i internetit</h2><div class="grid">
      <div class="card"><h4 style="margin-top:0">${esc(tr('Kontrolli i internetit'))}</h4>${form([field('Ndezur', cb('oe', ol.enabled === '1')), field('Hosti', inp('oh', ol.host || '1.1.1.1')), field('Çdo (minuta)', inp('op', ol.period || '5', '', 'number'))])}
      <h4 style="margin-top:16px">Rezultatet e fundit</h4><pre>${esc((log.log || '').trim().split('\n').slice(-10).join('\n') || 'Asnjë ende.')}</pre></div>
      <div class="card"><h4 style="margin-top:0">${esc(tr('Uplink Watchdog (Vetë-rikuperim)'))}</h4><p class="note" style="margin-top:0">${esc(tr('Monitoron gateway-n (MikroTik) ose internetin; pas 3 humbjeve rresht rifreskon lidhjen automatikisht.'))}</p>
      ${form([field('Ndezur', cb('wde', wdOn)), field('IP e synuar (bosh = gateway)', inp('wdt', wd.target || '', 'auto')), field('Çdo (minuta)', inp('wdp', wd.period || '5', '', 'number'))], 'Ruaj dhe zbato', 'wdsave')}
      <h4 style="margin-top:16px">${esc(tr('Regjistri i Watchdog'))}</h4><pre>${esc((wdLog.log || '').trim().split('\n').slice(-10).join('\n') || 'Asnjë ende.')}</pre></div></div>`,
      bind: () => {
        $('#save').onclick = () => run(async () => {
          const h = $('#oh').value.trim(), p = Math.max(1, Math.min(59, +$('#op').value || 5)); if (!/^[A-Za-z0-9.:-]+$/.test(h)) throw new Error('Host i pavlefshëm');
          const on = $('#oe').checked; await kbSet('online', { enabled: on ? '1' : '0', host: h, period: String(p) }); await K.apply();
          const r = await K.plugin('cronSet', { name: 'online', lines: on ? [`*/${p} * * * * /usr/libexec/kullabox-online`] : [] }); if (!r.result) throw new Error(r.error);
        }, 'Kontrolli i internetit u ruajt');
        $('#wdsave').onclick = () => run(async () => {
          const t = $('#wdt').value.trim(), p = Math.max(1, Math.min(59, +$('#wdp').value || 5)), on = $('#wde').checked;
          if (t && !/^[A-Za-z0-9.:-]+$/.test(t)) throw new Error('Host i pavlefshëm');
          await kbSet('watchdog', { enabled: on ? '1' : '0', target: t, period: String(p) }); await K.apply();
          const r = await K.plugin('cronSet', { name: 'watchdog', lines: on ? [`*/${p} * * * * /usr/libexec/kullabox-watchdog`] : [] }); if (!r.result) throw new Error(r.error);
        }, 'Watchdog u ruajt');
      } };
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
  // ---------------- QoS (Per-SSID Bridge QoS in AP/Router + Per-IP NAT QoS + SQM CAKE) ----------------
  async qos() {
    const [kb, iwR, sqmRaw] = await Promise.all([K.get('kullabox').catch(() => ({})), K.call('iwinfo', 'devices').catch(() => ({})), K.get('sqm').catch(() => ({}))]);
    const apIfs = [];
    for (const d of (iwR.devices || []).filter(x => !/sta/i.test(x))) {
      const inf = await K.call('iwinfo', 'info', { device: d }).catch(() => ({}));
      apIfs.push({ dev: d, ssid: inf.ssid || d, band: d.startsWith('phy0') ? '2.4 GHz' : '5 GHz' });
    }
    const sqList = asList((kb.ssid_qos || {}).rules).map(x => { const [dev, ssid, d, u] = x.split('|'); return { dev, ssid, d, u }; });
    const list = asList((kb.qos || {}).rules).map(x => { const [ip, d, u, c] = x.split('|'); return { ip, d, u, c }; });
    const sqmQ = byType(sqmRaw, 'queue')[0] || {};
    const sqmDn = sqmQ.download ? Math.round(+sqmQ.download / 1000) : '', sqmUp = sqmQ.upload ? Math.round(+sqmQ.upload / 1000) : '';
    const devOpts = apIfs.length ? apIfs.map(a => [`${a.dev}|${a.ssid}`, `${a.ssid} (${a.band} · ${a.dev})`]) : [['phy0-ap0|Wi-Fi', 'phy0-ap0']];
    return { html: `<h2>QoS</h2>
      <div class="card" style="margin-bottom:14px"><h4 style="margin-top:0">${esc(tr('Kufizimi sipas SSID-it (AP & Ruter)'))}</h4>
      <div class="scroll"><table><tr><th>SSID</th><th>Ndërfaqja</th><th>Shkarkimi</th><th>Ngarkimi</th><th></th></tr>
      ${sqList.length ? sqList.map((x, i) => `<tr><td><b>${esc(x.ssid)}</b></td><td><code>${esc(x.dev)}</code></td><td>${esc(x.d)} Mbps</td><td>${esc(x.u)} Mbps</td><td><button class="btn ghost sm" data-sq="${i}">Hiq</button></td></tr>`).join('') : `<tr><td colspan="5" class="note">${esc(tr('Asnjë kufi sipas SSID-it ende.'))}</td></tr>`}</table></div>
      <h4 style="margin-top:14px">${esc(tr('Shto kufi SSID'))}</h4>${form([field('SSID', sel('sqd', devOpts, devOpts[0][0])), field('Shkarkimi (Mbps)', inp('sqdn', '', '25', 'number')), field('Ngarkimi (Mbps)', inp('squp', '', '10', 'number'))], 'Shto dhe zbato', 'sqadd')}
      <p class="note">${esc(tr('Punon drejtpërdrejt në bridge (edhe në mënyrën AP pas MikroTik-ut).'))}</p></div>
      <div class="card" style="margin-bottom:14px"><h4 style="margin-top:0">${esc(tr('SQM Anti-Bufferbloat (CAKE · Mënyra Ruter)'))}</h4>
      ${form([
        field('Ndezur', cb('sqmon', sqmQ.enabled === '1')),
        field('Shkarkimi WAN (Mbps)', inp('sqmd', sqmDn, '90', 'number')),
        field('Ngarkimi WAN (Mbps)', inp('sqmu', sqmUp, '45', 'number')),
        field('Algoritmi', sel('sqms', [['piece_of_cake.qos', 'Piece of Cake (I balancuar)'], ['layer_cake.qos', 'Layer Cake (Prioritet Video/Lojëra)']], sqmQ.script || 'piece_of_cake.qos')),
        field('Lloji i linjës', sel('sqml', [['ethernet', 'Ethernet / Fiber (Overhead 44)'], ['none', 'Pa overhead']], sqmQ.linklayer || 'ethernet'))
      ], 'Ruaj dhe zbato', 'sqmsave')}
      <p class="note">${esc(tr('Për rezultat maksimal me SQM në mënyrën Ruter, fikni Hardware Flow Offloading te Firewall.'))}</p></div>
      <div class="card"><h4 style="margin-top:0">${esc(tr('Kufizimi sipas IP-së (Mënyra Ruter)'))}</h4>${RT.includes(mode) ? '' : `<p class="note">${esc(tr('Kufizimi sipas IP-së përdoret në mënyrën Ruter; në AP përdor kufizimin sipas SSID-it lart.'))}</p>`}
      <div class="scroll"><table><tr><th>IP e pajisjes</th><th>Shkarkimi</th><th>Ngarkimi</th><th>Komenti</th><th></th></tr>
      ${list.length ? list.map((x, i) => `<tr><td>${esc(x.ip)}</td><td>${esc(x.d)} Mbps</td><td>${esc(x.u)} Mbps</td><td>${esc(x.c || '')}</td><td><button class="btn ghost sm" data-q="${i}">Hiq</button></td></tr>`).join('') : '<tr><td colspan="5" class="note">Asnjë kufi ende.</td></tr>'}</table></div>
      <h4 style="margin-top:16px">Shto kufi</h4>${form([field('IP e pajisjes', inp('qi', '', '192.168.10.50'), 'Jepi pajisjes IP fikse te IP/MAC Binding.'), field('Shkarkimi (Mbps)', inp('qd', '', '20', 'number')), field('Ngarkimi (Mbps)', inp('qu', '', '5', 'number')), field('Komenti', inp('qc', '', 'TV'))], 'Shto dhe zbato', 'qadd')}</div>`,
      bind: () => {
        const saveSsid = async l => {
          const rules = l.length ? `table bridge kb_ssid_qos {\n\tchain limit {\n\t\ttype filter hook forward priority 0; policy accept;\n${l.map(x => `\t\toifname "${x.dev}" limit rate over ${Math.round(x.d * 125)} kbytes/second drop\n\t\tiifname "${x.dev}" limit rate over ${Math.round(x.u * 125)} kbytes/second drop`).join('\n')}\n\t}\n}` : '';
          const r = await K.plugin('ssidQosSet', { rules }); if (!r.result) throw new Error(r.error);
          if (!(await kbSection('ssid_qos'))) await K.add('kullabox', 'kullabox', {}, 'ssid_qos');
          await K.setList('kullabox', 'ssid_qos', 'rules', l.map(x => [x.dev, x.ssid, x.d, x.u].join('|'))); await K.apply();
        };
        document.querySelectorAll('[data-sq]').forEach(b => b.onclick = () => run(() => saveSsid(sqList.filter((_, i) => i !== +b.dataset.sq)), 'Kufiri u hoq'));
        $('#sqadd').onclick = () => run(async () => {
          const [dev, ssid] = ($('#sqd').value || '').split('|');
          const d = +$('#sqdn').value, u = +$('#squp').value;
          if (!/^[a-z0-9_.-]+$/i.test(dev)) throw new Error('SSID e pavlefshme');
          if (!(d > 0 && u > 0)) throw new Error('Shpejtësitë duhet > 0');
          await saveSsid([...sqList.filter(x => x.dev !== dev), { dev, ssid: (ssid || dev).replace(/\|/g, ''), d, u }]);
        }, 'Kufiri u shtua');
        $('#sqmsave').onclick = () => run(async () => {
          const on = $('#sqmon').checked, d = Math.round((+$('#sqmd').value || 0) * 1000), u = Math.round((+$('#sqmu').value || 0) * 1000);
          if (on && (!(d > 0) || !(u > 0))) throw new Error('Shpejtësitë duhet > 0');
          const vals = { enabled: on ? '1' : '0', interface: 'wan', download: String(d), upload: String(u), qdisc: 'cake', script: $('#sqms').value, linklayer: $('#sqml').value, overhead: $('#sqml').value === 'ethernet' ? '44' : '0' };
          if (sqmQ['.name']) await K.set('sqm', sqmQ['.name'], vals); else await K.add('sqm', 'queue', vals);
          await K.apply();
          await K.plugin('sqmApply', { on });
        }, 'SQM u ruajt');
        const save = async l => {
          const rules = l.length ? `chain kb_qos {\n\ttype filter hook forward priority filter - 5; policy accept;\n${l.map(x => `\tip daddr ${x.ip} limit rate over ${Math.round(x.d * 125)} kbytes/second drop\n\tip saddr ${x.ip} limit rate over ${Math.round(x.u * 125)} kbytes/second drop`).join('\n')}\n}` : '';
          const r = await K.plugin('nftSet', { name: 'qos', rules }); if (!r.result) throw new Error(r.error);
          if (!(await kbSection('qos'))) await K.add('kullabox', 'kullabox', {}, 'qos');
          await K.setList('kullabox', 'qos', 'rules', l.map(x => [x.ip, x.d, x.u, x.c || ''].join('|'))); await K.apply();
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
    return { html: `<h2>IPv6</h2><div class="card">${form([field('Lloji', sel('v6', [['dynamic', 'Dinamik (SLAAC/DHCPv6)'], ['relay', 'Relay'], ['pass', 'Passthrough'], ['static', 'Statik'], ['464xlat', '464XLAT'], ['dslite', 'DS-Lite'], ['map', 'MAP-E'], ['off', 'Fikur']], (net.kb46 && net.kb46.proto === '464xlat') ? '464xlat' : (net.kb46 && net.kb46.proto) === 'dslite' ? 'dslite' : (net.kb46 && net.kb46.proto) === 'map' ? 'map' : mode), 'Dinamik: ruteri merr një prefiks nga ofruesi dhe ua ndan pajisjeve. Relay/Passthrough: e kalon IPv6 të ofruesit te LAN-i. 464XLAT, DS-Lite, MAP-E: IPv4 përmes IPv6 të ofruesit.'),
      field('AFTR (DS-Lite) / BR (MAP-E)', inp('v6t', (net.kb46 && net.kb46.peeraddr) || '', 'nga ofruesi')), field('MAP-E: IPv4 / prefiksi IPv6', inp('v6m', net.kb46 && net.kb46.ipaddr ? `${net.kb46.ipaddr}/${net.kb46.ip4prefixlen} ${net.kb46.ip6prefix}/${net.kb46.ip6prefixlen}` : '', '203.0.113.0/24 2001:db8::/32')),
      field('Adresa (Statik)', inp('v6a', asList(w6.ip6addr)[0] || '', '2001:db8::2/64')), field('Gateway (Statik)', inp('v6g', w6.ip6gw || '', '2001:db8::1')), field('Prefiksi për LAN (Statik)', inp('v6p', w6.ip6prefix || '', '2001:db8:1::/56'))])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        let m = $('#v6').value; const pass = m === 'pass'; if (pass) m = 'relay';
        if (['464xlat', 'dslite', 'map'].includes(m)) {
          const v = m === '464xlat' ? { proto: '464xlat', tunlink: 'wan6' } : m === 'dslite' ? { proto: 'dslite', tunlink: 'wan6', peeraddr: $('#v6t').value.trim() } : (() => { const [a, b] = $('#v6m').value.trim().split(/\s+/); const [i4, l4] = (a || '').split('/'), [i6, l6] = (b || '').split('/'); return { proto: 'map', type: 'map-e', tunlink: 'wan6', peeraddr: $('#v6t').value.trim(), ipaddr: i4, ip4prefixlen: l4, ip6prefix: i6, ip6prefixlen: l6 }; })();
          if (m !== '464xlat' && !v.peeraddr) throw new Error('Shkruaj adresën AFTR/BR nga ofruesi');
          if (net.kb46) await K.set('network', 'kb46', v); else await K.add('network', 'interface', v, 'kb46');
          const f = await K.get('firewall'); const wz = byType(f, 'zone').find(z => z.name === 'wan'); if (wz && !asList(wz.network).includes('kb46')) await K.set('firewall', wz['.name'], { network: [...asList(wz.network), 'kb46'] });
          m = 'dynamic';
        } else if (net.kb46) await K.del('network', 'kb46');
        if (m === 'static') {
          const a = $('#v6a').value.trim(), g = $('#v6g').value.trim(), p6 = $('#v6p').value.trim();
          if (!/^[0-9a-f:]+\/\d+$/i.test(a) || !/^[0-9a-f:]+$/i.test(g)) throw new Error('Adresa dhe gateway IPv6 duhen');
          await K.set('network', 'wan6', { disabled: '0', proto: 'static', ip6addr: [a], ip6gw: g });
          await K.setList('network', 'wan6', 'ip6prefix', p6 ? [p6] : []);
        }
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
    return { html: `<h2>IGMP</h2><div class="card">${form([field('IGMP snooping', cb('is', br.igmp_snooping === '1'), 'Multicast-i (p.sh. IPTV) shkon vetëm te portat që e kërkojnë.'), field('IGMP proxy', cb('ip', !!px && byType(ip, 'phyint').length > 0 && (px.kb_on !== '0')), 'Kalon multicast-in e ofruesit (IPTV) nga interneti te LAN-i.'), field('Versioni', sel('iv', [['', 'Pa kufizim'], ['2', 'v2'], ['3', 'v3']], br.multicast_igmp_version || ''))])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        await K.set('network', br['.name'], { igmp_snooping: $('#is').checked ? '1' : '0', ...($('#iv').value ? { multicast_igmp_version: $('#iv').value } : {}) });
        if (!$('#iv').value) await K.del('network', br['.name'], 'multicast_igmp_version').catch(() => {});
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
          if (t) { const [h, mi] = t.split(':').map(Number); const r = await K.plugin('cronSet', { name: 'wol_' + n, lines: [`${mi} ${h} * * ${dowList(ds.length ? ds : DAYS.map(d => d[0]))} /usr/bin/etherwake -b -i br-lan ${m}`] }); if (!r.result) throw new Error(r.error); }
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
  // ---------------- Administration (local HTTPS only, remote management, Hardware Offloading / WED) ----------------
  async admin() {
    const [uh, fw, hw] = await Promise.all([K.get('uhttpd'), K.get('firewall'), K.plugin('hwAccelGet').catch(() => ({}))]); const r = byType(fw, 'rule').find(x => x.name === 'KB-Remote-Admin');
    return { html: `<h2>Administrimi</h2><div class="grid"><div class="card"><h4 style="margin-top:0">${esc(tr('Qasja dhe siguria'))}</h4>${form([field('Vetëm HTTPS', cb('ah', (uh.main || {}).redirect_https === '1')),
      field('Menaxherët lokalë', `<textarea id="am" rows="3" style="max-width:360px" placeholder="bosh = të gjitha pajisjet">${esc(byType(fw, 'rule').filter(x => x.name === 'KB-Admin-MAC').map(x => x.src_mac).join('\n'))}</textarea>`, 'Vetëm këto MAC (një për rresht) hapin KullaOS-in dhe SSH-në. Shto patjetër MAC-un e kësaj pajisjeje.'),
      field('Qasja nga interneti', cb('ar', r && r.enabled !== '0'), 'Lejon hapjen e KullaOS-it nga jashtë (HTTPS). Mbaje fikur nëse s\'të duhet.'), field('Porta e jashtme', inp('ap', r ? r.src_dport : '8443', '', 'number')), field('Vetëm nga IP', inp('ai', r ? r.src_ip || '' : '', 'bosh = nga kudo'))])}</div>
      <div class="card"><div class="row" style="justify-content:space-between;margin-bottom:8px"><h4 style="margin:0">${esc(tr('Përshpejtimi harduerik (MediaTek WED)'))}</h4><span class="pill ${hw.wedActive ? 'ok' : 'offp'}">${hw.wedActive ? esc(tr('Aktiv')) : esc(tr('Fikur'))}</span></div>
      ${form([
        field('MediaTek WED (Wi-Fi Offload)', cb('hw_wed', hw.wedConfigured), 'Kalon trafikun Wi-Fi ↔ Ethernet në harduerin MediaTek PPE (ul CPU dhe temperaturën). Kërkon rinisje.'),
        field('Bridger (AP Bridge Offload)', cb('hw_br', hw.bridgerEnabled), 'Ndihmon përshpejtimin e bridge-it në mënyrën AP.')
      ], 'Ruaj dhe zbato', 'hwsave')}</div></div>`,
      bind: () => {
        $('#save').onclick = () => run(async () => {
          await K.set('uhttpd', 'main', { redirect_https: $('#ah').checked ? '1' : '0' });
          const on = $('#ar').checked, p = +$('#ap').value, ip = $('#ai').value.trim(); if (!(p >= 1024 && p <= 65535)) throw new Error('Porta 1024–65535'); if (ip && ip4(ip)) throw new Error(ip4(ip));
          for (const x of byType(fw, 'redirect').filter(x => x.name === 'KB-Remote-Admin')) await K.del('firewall', x['.name']);
          if (r) await K.del('firewall', r['.name']);
          if (on) { const v = { name: 'KB-Remote-Admin', src: 'wan', proto: ['tcp'], src_dport: String(p), dest_port: '443', target: 'DNAT' }; if (ip) v.src_ip = ip; await K.add('firewall', 'redirect', v); await K.add('firewall', 'rule', { name: 'KB-Remote-Admin', src: 'wan', proto: ['tcp'], dest_port: '443', target: 'ACCEPT', ...(ip ? { src_ip: ip } : {}) }); }
          for (const x of byType(fw, 'rule').filter(x => x.name === 'KB-Admin-MAC' || x.name === 'KB-Admin-Other')) await K.del('firewall', x['.name']);
          const macs = $('#am').value.split(/[\s,]+/).map(x => x.trim().toLowerCase()).filter(Boolean);
          for (const m of macs) if (!/^([0-9a-f]{2}:){5}[0-9a-f]{2}$/.test(m)) throw new Error(`MAC e pavlefshme: ${m}`);
          if (macs.length) { for (const m of macs) await K.add('firewall', 'rule', { name: 'KB-Admin-MAC', src: 'lan', src_mac: m, proto: ['tcp'], dest_port: ['22', '80', '443'], target: 'ACCEPT' }); await K.add('firewall', 'rule', { name: 'KB-Admin-Other', src: 'lan', proto: ['tcp'], dest_port: ['22', '80', '443'], target: 'REJECT' }); }
          await K.apply(macs.length > 0);
        }, 'Administrimi u ruajt');
        $('#hwsave').onclick = () => run(async () => {
          const res = await K.plugin('hwAccelSet', { wed: $('#hw_wed').checked, bridger: $('#hw_br').checked });
          toast(res.rebootRequired ? tr('U ruajt (rinis pajisjen që të zbatohet WED)') : tr('Përshpejtimi u ruajt'));
          render();
        }, null);
      } };
  },
  // ---------------- System time (zone, NTP, by hand) ----------------
  async time() {
    const [sys, st] = await Promise.all([K.get('system'), K.plugin('wschStatus').catch(() => ({}))]);
    const s = byType(sys, 'system')[0] || {}; const ntp = sys.ntp || {};
    const zones = [['Europe/Belgrade', 'Europe/Belgrade (UTC+1)', 'CET-1CEST,M3.5.0,M10.5.0/3'], ['Europe/Tirane', 'Europe/Tirane (UTC+1)', 'CET-1CEST,M3.5.0,M10.5.0/3'], ['Europe/Berlin', 'Europe/Berlin (UTC+1)', 'CET-1CEST,M3.5.0,M10.5.0/3'], ['Europe/London', 'Europe/London', 'GMT0BST,M3.5.0/1,M10.5.0'], ['America/New_York', 'America/New_York (UTC-5)', 'EST5EDT,M3.2.0,M11.1.0'], ['UTC', 'UTC', 'UTC']];
    return { html: `<h2>Ora e sistemit</h2><div class="card">${form([
      field('Ora e ruterit', `<b>${esc(st.routerTime || '–')}</b>`),
      field('Ora tani', `<b>${new Date().toLocaleString(getLang() === 'en' ? 'en-GB' : 'sq')}</b> <span class="note">(e këtij kompjuteri)</span>`),
      field('Zona kohore', sel('tz', zones.map(z => [z[0], z[1]]), s.zonename || 'Europe/Belgrade')),
      field('Ora nga interneti (NTP)', cb('tn', ntp.enabled !== '0')),
      field('Vendose me dorë', inp('tm', '', 'YYYY-MM-DD HH:MM'), 'Vetëm kur s\'ka internet; bosh = mos e ndrysho.')])}
      <div class="row" style="margin-top:12px"><button class="btn ghost" id="tsync">Merr orën nga ky kompjuter</button></div></div>`,
      bind: () => {
        $('#save').onclick = () => run(async () => {
          const z = zones.find(x => x[0] === $('#tz').value) || ['UTC', 'UTC', 'UTC']; await K.set('system', s['.name'], { zonename: z[0], timezone: z[2] }); await K.set('system', 'ntp', { enabled: $('#tn').checked ? '1' : '0' });
          const m = $('#tm').value.trim(); if (m) { const r = await K.plugin('setTime', { time: m }); if (!r.result) throw new Error('Ora duhet YYYY-MM-DD HH:MM'); }
          await K.apply();
          await K.plugin('cronRestart').catch(() => {});
        }, 'Ora u ruajt');
        $('#tsync').onclick = () => run(async () => { const d = new Date(), p = n => String(n).padStart(2, '0'); const r = await K.plugin('setTime', { time: `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}` }); if (!r.result) throw new Error('Ora s\'u vendos'); }, 'Ora u vendos');
      } };
  },
  // ---------------- Devices (Cudy: System Status > Devices) ----------------
  async devices() {
    const [hR, kb, dh] = await Promise.all([K.plugin('hosts'), K.get('kullabox').catch(() => ({})), K.get('dhcp').catch(() => ({}))]);
    const h = hR.hosts || {}, names = kb.names || {};
    const pinned = new Set(byType(dh, 'host').flatMap(x => asList(x.mac).map(m => m.toLowerCase())));
    return { html: `<h2>Pajisjet e lidhura</h2><div class="card"><div class="scroll"><table><tr><th>Emri</th><th>Prodhuesi</th><th>IP</th><th>MAC</th><th>Ndërfaqja</th><th>Lease</th><th></th></tr>${Object.entries(h).map(([m, x]) => {
      const nm = names[macKey(m)] || x.name || '–';
      return `<tr><td><b>${esc(nm)}</b></td><td class="note">${esc(macVendor(m))}</td><td>${esc(x.ip || '–')}</td><td><code>${esc(m)}</code></td><td>${esc(x.dev || '–')}</td><td><span class="pill ${pinned.has(m) ? 'ok' : 'offp'}">${pinned.has(m) ? 'Statike' : 'Dinamike'}</span></td><td class="row" style="gap:6px"><button class="btn ghost sm" data-ren="${esc(m)}" data-cur="${esc(names[macKey(m)] || x.name || '')}">Riemërto</button>${x.ip ? `<button class="btn ghost sm" data-pin="${esc(m)}|${esc(x.ip)}|${esc(nm === '–' ? '' : nm)}">Fikso IP</button>` : ''}</td></tr>`;
    }).join('') || '<tr><td colspan="7" class="note">Asnjë pajisje.</td></tr>'}</table></div></div>`,
      bind: () => {
        document.querySelectorAll('[data-ren]').forEach(b => b.onclick = () => {
          const val = prompt(tr('Shkruaj emrin e pajisjes (bosh = hiqe)'), b.dataset.cur || '');
          if (val === null) return;
          run(() => saveNickname(b.dataset.ren, val), 'Emri u ruajt');
        });
        document.querySelectorAll('[data-pin]').forEach(b => b.onclick = () => {
          const [m, ip, nm] = b.dataset.pin.split('|');
          run(() => pinStaticIp(m, ip, nm), 'IP statike u fiksua');
        });
      } };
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
    return { html: `<h2>VPN të tjera</h2><div class="grid"><div class="card"><h4>Klienti L2TP / PPTP</h4>${form([field('Ndezur', cb('ve', net.vpnc && v.disabled !== '1')), field('Lloji', sel('vt', [['l2tp', 'L2TP'], ['pptp', 'PPTP']], v.proto || 'l2tp')), field('Serveri', inp('vs', v.server || '', 'vpn.example.com')), field('Përdoruesi', inp('vu', v.username || '')), field('Fjalëkalimi', inp('vp', '', '', 'password'))], 'Ruaj dhe zbato', 'vsave')}</div>
      <div class="card"><h4>Klienti OpenVPN</h4><p class="note">Ngarko skedarin .ovpn nga ofruesi yt i VPN-it.</p><input id="of" type="file" accept=".ovpn,.conf"><div class="row" style="margin-top:10px"><button class="btn" id="osave">Ngarko dhe ndiz</button><button class="btn ghost" id="ooff">Fik</button></div></div>
      </div>`,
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
      field('Përgjigju ping-ut nga interneti', cb('fp', ping && ping.enabled !== '0')),
      field('Përshpejtimi Software Flow Offloading', cb('fo', d.flow_offloading === '1')),
      field('Përshpejtimi Hardware Flow Offloading', cb('fh', d.flow_offloading_hw === '1'), 'Përshpejton trafikun NAT me shpejtësi maksimale në harduer (çaktivizoni nëse përdorni kufizime QoS sipas IP-së).')])}</div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const hw = $('#fh').checked, sw = $('#fo').checked || hw;
        await K.set('firewall', d['.name'], { synflood_protect: $('#ff').checked ? '1' : '0', flow_offloading: sw ? '1' : '0', flow_offloading_hw: hw ? '1' : '0' });
        if (wz['.name']) await K.set('firewall', wz['.name'], { input: $('#fs').checked ? 'REJECT' : 'ACCEPT', forward: $('#fs').checked ? 'REJECT' : 'ACCEPT' });
        if (ping) await K.set('firewall', ping['.name'], { enabled: $('#fp').checked ? '1' : '0' });
        else if ($('#fp').checked) await K.add('firewall', 'rule', { name: 'Allow-Ping', src: 'wan', proto: ['icmp'], icmp_type: ['echo-request'], family: 'ipv4', target: 'ACCEPT' });
        await K.apply();
      }, 'Firewall u ruajt'); } };
  },
  // ---------------- Wi-Fi clients: details, disconnect, block ----------------
  async clients() {
    const [wl, hostsR, kb, iwDevsR] = await Promise.all([
      K.get('wireless'),
      K.plugin('hosts').catch(() => ({})),
      K.get('kullabox').catch(() => ({})),
      K.call('iwinfo', 'devices').catch(() => ({}))
    ]);
    const hosts = hostsR.hosts || {}, names = kb.names || {};
    // the access points: their hostapd objects are named hostapd.<ifname>
    const devs = iwDevsR.devices || [];
    const perDev = await Promise.all(devs.map(async d => {
      const [clR, infR, alR] = await Promise.all([
        K.call(`hostapd.${d}`, 'get_clients').catch(() => null),
        K.call('iwinfo', 'info', { device: d }).catch(() => ({})),
        K.call('iwinfo', 'assoclist', { device: d }).catch(() => ({}))
      ]);
      if (!clR) return [];
      const cl = clR.clients || {}, ssid = infR.ssid || '', al = alR.results || [];
      // hostapd on 25.12 has no connected time; iwinfo's station list does
      for (const st of al) {
        const m = Object.keys(cl).find(k => k.toLowerCase() === String(st.mac).toLowerCase());
        if (m) {
          if (!cl[m].connected_time) cl[m].connected_time = st.connected_time || st.connected || 0;
          if (!cl[m].rate && (st.tx_rate || st.rx_rate)) cl[m].rate = { tx: st.tx_rate || 0, rx: st.rx_rate || 0 };
        }
      }
      return Object.entries(cl).map(([mac, c]) => ({ dev: d, mac: mac.toLowerCase(), c, ssid, band: d.startsWith('phy0') ? '2.4 GHz' : '5 GHz' }));
    }));
    const rows = perDev.flat();
    const apSecs = Object.values(wl).filter(s => s && s['.type'] === 'wifi-iface' && (s.mode === 'ap' || !s.mode));
    const r0Denied = new Set(apSecs.filter(s => s.device === 'radio0' && s.macfilter === 'deny').flatMap(s => asList(s.maclist).map(m => m.toLowerCase())));
    const r1Denied = new Set(apSecs.filter(s => s.device === 'radio1' && s.macfilter === 'deny').flatMap(s => asList(s.maclist).map(m => m.toLowerCase())));
    const blocked = [...r1Denied];
    const only5g = [...r0Denied].filter(m => !r1Denied.has(m));
    const only5gSet = new Set(only5g);
    const mb = b => b >= 1073741824 ? `${(b / 1073741824).toFixed(2)} GB` : b >= 1048576 ? `${(b / 1048576).toFixed(1)} MB` : `${Math.round(b / 1024)} KB`;
    const dur = s => s >= 86400 ? `${Math.floor(s / 86400)}d ${Math.floor(s % 86400 / 3600)}h` : s >= 3600 ? `${Math.floor(s / 3600)}h ${Math.floor(s % 3600 / 60)}m` : `${Math.floor(s / 60)}m ${s % 60}s`;
    const std = c => c.he ? 'Wi-Fi 6' : c.vht ? 'Wi-Fi 5' : c.ht ? 'Wi-Fi 4' : 'Wi-Fi';
    // experience: the signal as a share of a good link (-50 dBm = 100 %, -90 dBm = 0 %)
    const exp = sig => sig ? Math.max(0, Math.min(100, Math.round((sig + 90) * 2.5))) : null;
    const expCls = e => e >= 70 ? 'ok' : e >= 40 ? 'warnp' : 'bad';
    const devIcon = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="11" rx="1.5"/><path d="M8 20h8M12 16v4"/></svg>';
    window.__kbRates = window.__kbRates || {};
    const nowInit = Date.now(), initRates = {};
    for (const r of rows) {
      const b = r.c.bytes;
      if (!b) continue;
      const tx = b.tx || 0, rx = b.rx || 0, prev = window.__kbRates[r.mac];
      if (prev && nowInit > prev.t && (nowInit - prev.t) < 60000) {
        const sec = (nowInit - prev.t) / 1000, mbps = v => Math.max(0, v * 8 / sec / 1e6);
        initRates[r.mac] = { dn: `${mbps(tx - prev.tx).toFixed(2)} Mbps`, up: `${mbps(rx - prev.rx).toFixed(2)} Mbps` };
      }
      window.__kbRates[r.mac] = { t: nowInit, tx, rx };
    }
    return { html: `<h2>Klientët Wi-Fi <span class="pill ok cl-count">${rows.length}</span></h2><div class="card clcard"><div class="scroll"><table class="ctable"><thead><tr><th>Emri</th><th>Prodhuesi</th><th>Lidhja</th><th>Adresa IP</th><th>Rrjeti Wi-Fi</th><th>Përvoja</th><th>Shkarkim</th><th>Ngarkim</th><th>Përdorimi</th><th>Lidhur prej</th><th></th></tr></thead><tbody>
      ${rows.length ? rows.map(r => { const h = hosts[r.mac] || {}; const dn = names[macKey(r.mac)] || h.name || ''; const c = r.c; const e = exp(c.signal); const ir = initRates[r.mac]; const sticky = r.band === '2.4 GHz' && (c.vht || c.he) && (c.signal || -99) >= -68; const weak = c.signal && c.signal < -78; const l5 = only5gSet.has(r.mac); return `<tr data-mac="${r.mac}">
        <td><div class="cl-name"><span class="cl-dot"></span><span class="cl-ic">${devIcon}</span><div><b>${esc(dn || 'Pa emër')}</b><small>${esc(r.mac)}</small></div></div></td>
        <td class="note">${esc(macVendor(r.mac))}</td>
        <td>${r.band}, ${std(c)}${c.rate && (c.rate.tx || c.rate.rx) ? `<br><small class="note">${Math.round((c.rate.tx || 0) / 1000)}/${Math.round((c.rate.rx || 0) / 1000)} Mbps</small>` : ''}${l5 ? ` <span class="pill ok">${esc(tr('Vetëm 5G'))}</span>` : ''}${sticky ? ` <span class="pill warnp">${esc(tr('Sticky 2.4G'))}</span>` : weak ? ` <span class="pill bad">${esc(tr('Sinjal i dobët'))}</span>` : ''}</td>
        <td>${esc(h.ip || '–')}</td>
        <td>${esc(r.ssid || '–')}</td>
        <td>${e == null ? '–' : `<span class="cl-exp ${expCls(e)}">${e}%</span><small class="note"> ${c.signal} dBm</small>`}</td>
        <td class="cl-down"><span class="cl-arrow dn">↓</span> <span>${ir ? ir.dn : '–'}</span></td>
        <td class="cl-up"><span class="cl-arrow upa">↑</span> <span>${ir ? ir.up : '–'}</span></td>
        <td class="cl-use">${c.bytes ? mb((c.bytes.tx || 0) + (c.bytes.rx || 0)) : '–'}</td>
        <td class="cl-time">${c.connected_time ? dur(c.connected_time) : '–'}</td>
        <td><div class="cl-act"><button class="btn ghost sm" data-ren="${r.mac}" data-cur="${esc(dn)}">Riemërto</button>${h.ip ? `<button class="btn ghost sm" data-pin="${r.mac}|${esc(h.ip)}|${esc(dn)}">Fikso IP</button>` : ''}${r.band === '2.4 GHz' ? `<button class="btn ghost sm" data-steer="${r.dev}|${r.mac}">${esc(tr('Kalo në 5G'))}</button>` : ''}<button class="btn ghost sm" data-only5g="${r.mac}|${l5 ? '0' : '1'}|${r.dev}" title="${esc(tr('Bllokon 2.4 GHz për këtë pajisje që të lidhet vetëm me 5 GHz'))}">${esc(tr(l5 ? 'Lejo 2.4G' : 'Vetëm 5G'))}</button><button class="btn ghost sm" data-kick="${r.dev}|${r.mac}" title="${esc(tr('Shkëputet dhe lidhet përsëri'))}">Rilidhe</button><button class="btn ghost sm danger" data-block="${r.mac}" title="${esc(tr("S'lidhet më derisa ta zhbllokosh"))}">Blloko</button><button class="btn ghost sm" data-forget="${r.dev}|${r.mac}" title="${esc(tr('Fshin gjithçka që KullaOS di për këtë pajisje'))}">Harroje</button></div></td></tr>`; }).join('')
      : '<tr><td colspan="11" class="note">Asnjë klient Wi-Fi i lidhur.</td></tr>'}</tbody></table></div>
      <p class="note" style="margin-top:8px">Shkarkimi dhe ngarkimi tregojnë shpejtësinë e tanishme dhe rifreskohen çdo 5 sekonda.</p>
      ${rows.length && rows.every(r => !(hosts[r.mac] || {}).ip) ? `<details id="seendiag" style="margin-top:12px"><summary class="note">IP-të s'shihen ende: diagnoza</summary><pre id="seendiagpre">…</pre></details>` : ''}
      ${only5g.length ? `<h4 style="margin-top:18px">${esc(tr('Të kyçur në 5 GHz (Vetëm 5G)'))}</h4><div class="scroll"><table><tr><th>MAC</th><th>Pajisja</th><th></th></tr>${only5g.map(m => `<tr><td>${esc(m)}</td><td>${esc(names[macKey(m)] || (hosts[m] || {}).name || '–')}</td><td><button class="btn ghost" data-only5g="${esc(m)}|0|">${esc(tr('Lejo 2.4G'))}</button></td></tr>`).join('')}</table></div>` : ''}
      <h4 style="margin-top:18px">Të bllokuarit</h4>${blocked.length ? `<div class="scroll"><table><tr><th>MAC</th><th>Pajisja</th><th></th></tr>${blocked.map(m => `<tr><td>${esc(m)}</td><td>${esc(names[macKey(m)] || (hosts[m] || {}).name || '–')}</td><td><button class="btn ghost" data-unblock="${esc(m)}">Zhblloko</button></td></tr>`).join('')}</table></div>` : '<p class="note">Asnjë pajisje e bllokuar.</p>'}
      <div class="row" style="margin-top:12px"><input id="bm" placeholder="aa:bb:cc:dd:ee:ff" style="max-width:220px"><button class="btn ghost" id="badd">Blloko MAC</button><button class="btn ghost" id="cref">Rifresko</button></div></div>`,
      bind: () => {
        const sd = document.querySelector('#seendiag');
        if (sd) {
          let loaded = false;
          sd.ontoggle = async () => {
            if (!sd.open || loaded) return;
            loaded = true;
            const pre = document.querySelector('#seendiagpre');
            const seen = await K.plugin('seenDiag').catch(e => ({ error: e.message }));
            if (pre) pre.textContent = Object.entries(seen).map(([k, v]) => `${k}: ${v}`).join('\n');
          };
        }
        const setBlock = async (mac, on) => {
          const mc = mac.toLowerCase(), w = await K.get('wireless');
          for (const s of Object.keys(w).filter(k => w[k]['.type'] === 'wifi-iface' && w[k].mode === 'ap')) {
            const l = asList(w[s].maclist).filter(x => x.toLowerCase() !== mc); if (on) l.push(mc);
            if (l.length) await K.set('wireless', s, { macfilter: 'deny', maclist: l }); else { await K.del('wireless', s, 'macfilter').catch(() => {}); await K.del('wireless', s, 'maclist').catch(() => {}); }
          }
          await K.apply();
        };
        document.querySelectorAll('[data-ren]').forEach(b => b.onclick = () => {
          const val = prompt(tr('Shkruaj emrin e pajisjes (bosh = hiqe)'), b.dataset.cur || '');
          if (val === null) return;
          run(() => saveNickname(b.dataset.ren, val), 'Emri u ruajt');
        });
        document.querySelectorAll('[data-pin]').forEach(b => b.onclick = () => {
          const [m, ip, nm] = b.dataset.pin.split('|');
          run(() => pinStaticIp(m, ip, nm), 'IP statike u fiksua');
        });
        document.querySelectorAll('[data-steer]').forEach(b => b.onclick = () => run(async () => {
          const [d, m] = b.dataset.steer.split('|');
          const r = await K.plugin('steerClient', { dev: d, mac: m });
          if (!r.result) throw new Error(r.output || 'Steering failed');
          toast(tr(r.method === 'deauth_ban' ? 'U dërgua kalimi i detyruar në 5 GHz (15 s)' : 'Kërkesa 802.11v u dërgua'));
          setTimeout(() => { if (document.querySelector('.ctable')) render(); }, 1500);
        }, null));
        document.querySelectorAll('[data-only5g]').forEach(b => b.onclick = () => {
          const [mac, onStr, dev] = b.dataset.only5g.split('|');
          const on = onStr === '1';
          run(async () => {
            const mc = mac.toLowerCase(), w = await K.get('wireless');
            for (const s of Object.keys(w).filter(k => w[k]['.type'] === 'wifi-iface' && (w[k].mode === 'ap' || !w[k].mode))) {
              if (w[s].device === 'radio0') {
                const l = asList(w[s].maclist).filter(x => x.toLowerCase() !== mc);
                if (on) l.push(mc);
                if (l.length) await K.set('wireless', s, { macfilter: 'deny', maclist: l });
                else { await K.del('wireless', s, 'macfilter').catch(() => {}); await K.del('wireless', s, 'maclist').catch(() => {}); }
              } else if (on && w[s].device === 'radio1' && w[s].macfilter === 'deny') {
                const l = asList(w[s].maclist);
                if (l.some(x => x.toLowerCase() === mc)) {
                  const n = l.filter(x => x.toLowerCase() !== mc);
                  if (n.length) await K.set('wireless', s, { maclist: n });
                  else { await K.del('wireless', s, 'macfilter').catch(() => {}); await K.del('wireless', s, 'maclist').catch(() => {}); }
                }
              }
            }
            await K.apply();
            if (on) {
              const phy0Devs = devs.filter(d => d.startsWith('phy0'));
              if (dev && dev.startsWith('phy0') && !phy0Devs.includes(dev)) phy0Devs.push(dev);
              for (const d of phy0Devs) await K.call(`hostapd.${d}`, 'del_client', { addr: mc, reason: 5, deauth: true, ban_time: 15000 }).catch(() => {});
            }
          }, on ? 'Pajisja u kyç vetëm në 5 GHz' : 'U lejua përsëri 2.4 GHz');
        });
        document.querySelectorAll('[data-kick]').forEach(b => b.onclick = () => run(async () => { const [d, m] = b.dataset.kick.split('|'); await K.call(`hostapd.${d}`, 'del_client', { addr: m, reason: 5, deauth: true, ban_time: 0 }); }, 'Klienti u shkëput (mund të lidhet përsëri)'));
        document.querySelectorAll('[data-block]').forEach(b => b.onclick = () => run(async () => { await setBlock(b.dataset.block, true); for (const d of devs) await K.call(`hostapd.${d}`, 'del_client', { addr: b.dataset.block, reason: 5, deauth: true, ban_time: 0 }).catch(() => {}); }, 'Pajisja u bllokua'));
        // Forget: everything KullaBox keeps about the device (block list, fixed address, learned IP, speed history), then a reconnect
        document.querySelectorAll('[data-forget]').forEach(b => b.onclick = () => {
          const [d, m] = b.dataset.forget.split('|');
          if (!confirm(tr('Ta harrojë këtë pajisje? Fshihen bllokimi, adresa fikse dhe IP e mësuar; pajisja lidhet sërish si e re.'))) return;
          run(async () => {
            const w = await K.get('wireless'); let ch = false;
            for (const s of Object.keys(w).filter(k => w[k]['.type'] === 'wifi-iface')) {
              const l = asList(w[s].maclist); if (!l.some(x => x.toLowerCase() === m)) continue;
              const n = l.filter(x => x.toLowerCase() !== m); ch = true;
              if (n.length) await K.set('wireless', s, { maclist: n }); else { await K.del('wireless', s, 'macfilter').catch(() => {}); await K.del('wireless', s, 'maclist').catch(() => {}); }
            }
            const dh = await K.get('dhcp');
            for (const [k, v] of Object.entries(dh)) if (v['.type'] === 'host' && asList(v.mac).map(x => x.toLowerCase()).includes(m)) { await K.del('dhcp', k); ch = true; }
            if (kb.names && kb.names[macKey(m)]) { await K.del('kullabox', 'names', macKey(m)).catch(() => {}); ch = true; }
            if (ch) await K.apply();
            await K.plugin('forget', { mac: m }).catch(() => {});
            delete (window.__kbRates || {})[m];
            await K.call(`hostapd.${d}`, 'del_client', { addr: m, reason: 5, deauth: true, ban_time: 0 }).catch(() => {});
            await sleep(800); render();
          }, 'Pajisja u harrua');
        });
        document.querySelectorAll('[data-unblock]').forEach(b => b.onclick = () => run(() => setBlock(b.dataset.unblock, false), 'Pajisja u zhbllokua'));
        $('#badd').onclick = () => run(async () => { const m = $('#bm').value.trim().toLowerCase(); if (!/^([0-9a-f]{2}:){5}[0-9a-f]{2}$/.test(m)) throw new Error('MAC e pavlefshme'); await setBlock(m, true); }, 'Pajisja u bllokua');
        $('#cref').onclick = () => render();
        clearInterval(window.__kbClT);
        const tick = async () => {
          if (!document.querySelector('.ctable')) { clearInterval(window.__kbClT); return; }
          if (document.hidden) return;
          const now = Date.now();
          const list = await Promise.all(devs.map(d => K.call(`hostapd.${d}`, 'get_clients').catch(() => null)));
          for (const res of list) {
            if (!res) continue;
            const cl = res.clients || {};
            for (const [mac, c] of Object.entries(cl)) {
              const m = mac.toLowerCase(), tr0 = document.querySelector(`tr[data-mac="${m}"]`); if (!tr0 || !c.bytes) continue;
              const prev = window.__kbRates[m], tx = c.bytes.tx || 0, rx = c.bytes.rx || 0;
              if (prev && now > prev.t) {
                const sec = (now - prev.t) / 1000, mbps = b => Math.max(0, b * 8 / sec / 1e6);
                tr0.querySelector('.cl-down span:last-child').textContent = `${mbps(tx - prev.tx).toFixed(2)} Mbps`;
                tr0.querySelector('.cl-up span:last-child').textContent = `${mbps(rx - prev.rx).toFixed(2)} Mbps`;
              }
              window.__kbRates[m] = { t: now, tx, rx };
              tr0.querySelector('.cl-use').textContent = mb(tx + rx);
            }
          }
        };
        window.__kbClT = setInterval(tick, 5000);
      } };
  },
  // ---------------- VPN servers: OpenVPN, L2TP, PPTP ----------------
  async vpnsrv() {
    const [oc, l2, pp, fw] = await Promise.all([K.plugin('ovpnClients').catch(() => ({})), K.plugin('l2tpGet').catch(() => ({})), K.get('pptpd').catch(() => ({})), K.get('firewall')]);
    const ov = await K.get('openvpn').catch(() => ({})); const os = ov.kbserver || {}; const pps = pp.pptpd || {}; const ppl = byType(pp, 'login');
    let ep = ''; try { const d = await K.call('network.interface', 'dump'); ep = (((d.interface || []).find(i => i.interface === 'wan') || {})['ipv4-address'] || [{}])[0].address || ''; } catch (e) { /* no wan */ }
    return { html: `<h2>Serverët VPN</h2><div class="grid">
      <div class="card"><h4>Serveri OpenVPN</h4>${form([field('Ndezur', cb('oon', os.enabled === '1')), field('Protokolli', sel('opr', [['udp', 'UDP'], ['tcp', 'TCP']], oc.proto || 'udp')), field('Porta', inp('opt', oc.port || '1194', '', 'number')), field('Nënrrjeti i VPN-it', inp('osn', oc.subnet || '10.8.0.0'))], 'Ruaj dhe zbato', 'osave')}
        <h4 style="margin-top:16px">Klientët</h4><div class="scroll"><table><tr><th>Emri</th><th></th></tr>${(oc.clients || []).length ? oc.clients.map(c => `<tr><td>${esc(c)}</td><td><button class="btn ghost" data-orm="${esc(c)}">Hiq</button></td></tr>`).join('') : '<tr><td colspan="2" class="note">Asnjë klient ende.</td></tr>'}</table></div>
        <div class="row" style="margin-top:10px"><input id="ocn" placeholder="Emri p.sh. Laptopi" style="max-width:170px"><input id="oce" value="${esc(ep)}" placeholder="IP publike ose DDNS" style="max-width:200px"><button class="btn ghost" id="oadd">Shto klient (.ovpn)</button></div>
        <p class="note">Pa CA: çdo klient ka certifikatën e vet dhe njihet nga gjurma SHA-256 (OpenVPN 2.6). Skedari .ovpn shkarkohet një herë; çelësi s'ruhet në pajisje.</p></div>
      <div class="card"><h4>Serveri L2TP</h4>${form([field('Ndezur', cb('lon', l2.on)), field('Adresa e serverit', inp('llo', l2.local || '10.9.0.1')), field('Adresat për klientët', inp('lra', l2.range || '10.9.0.10-10.9.0.50')), field('Përdoruesit', `<textarea id="lus" rows="3" style="max-width:360px" placeholder="emri fjalëkalimi (një për rresht)">${esc((l2.users || []).map(u => u + ' ********').join('\n'))}</textarea>`, 'Pa IPsec: iPhone dhe Windows i ri kërkojnë L2TP/IPsec; për ta përdor WireGuard ose OpenVPN.')], 'Ruaj dhe zbato', 'lsave')}</div>
      <div class="card"><h4>Serveri PPTP</h4>${form([field('Ndezur', cb('pon', pps.enabled === '1')), field('Adresa e serverit', inp('plo', pps.localip || '10.7.0.1')), field('Adresat për klientët', inp('pra', pps.remoteip || '10.7.0.10-50')), field('Përdoruesi', inp('pus', (ppl[0] || {}).username || '')), field('Fjalëkalimi', inp('pps', '', '', 'password'))], 'Ruaj dhe zbato', 'psave')}
        <p class="note">PPTP është i pasigurt; përdore vetëm për pajisje të vjetra.</p></div></div><pre id="ovout" hidden></pre>`,
      bind: () => {
        const zone = async () => { const f = await K.get('firewall'); const lz = byType(f, 'zone').find(z => z.name === 'lan'); if (lz) { const d = asList(lz.device); for (const x of ['tun-kb', 'ppp+']) if (!d.includes(x)) d.push(x); await K.set('firewall', lz['.name'], { device: d }); } };
        const rule = async (name, proto, port, on) => { const f = await K.get('firewall'); const r = byType(f, 'rule').find(x => x.name === name); const v = { name, src: 'wan', proto, dest_port: String(port), target: 'ACCEPT', enabled: on ? '1' : '0' }; if (r) await K.set('firewall', r['.name'], v); else await K.add('firewall', 'rule', v); };
        $('#osave').onclick = () => run(async () => { const on = $('#oon').checked, port = +$('#opt').value; const r = await K.plugin('ovpnServer', { on, port, proto: $('#opr').value, subnet: $('#osn').value.trim() }); if (!r.result) throw new Error(r.error || 'OpenVPN s\'u ndez'); await rule('KB-OpenVPN', [$('#opr').value], port, on); await zone(); await K.apply(); }, 'Serveri OpenVPN u ruajt');
        document.querySelectorAll('[data-orm]').forEach(b => b.onclick = () => run(async () => { await K.plugin('ovpnRemove', { name: b.dataset.orm }); }, 'Klienti u hoq'));
        $('#oadd').onclick = async () => { try { const n = $('#ocn').value.trim(), e = $('#oce').value.trim(); if (!n || !e) throw new Error('Shkruaj emrin dhe adresën'); const r = await K.plugin('ovpnClient', { name: n, endpoint: e }); if (!r.result) throw new Error(r.error || 'Klienti s\'u krijua');
          const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([r.ovpn], { type: 'application/x-openvpn-profile' })); a.download = `${n}.ovpn`; a.click(); toast('Skedari .ovpn u shkarkua'); } catch (e) { toast(e.message); } };
        $('#lsave').onclick = () => run(async () => {
          const on = $('#lon').checked, [st, en] = $('#lra').value.trim().split('-').map(x => x.trim());
          const users = $('#lus').value.split('\n').map(l => l.trim().split(/\s+/)).filter(x => x[0] && x[1] && x[1] !== '********').map(([user, pass]) => ({ user, pass }));
          const hasMask = $('#lus').value.includes('********') && !users.length;
          const r = await K.plugin('l2tpServer', { on, local: $('#llo').value.trim(), start: st, end: en, users, keepUsers: hasMask }); if (!r.result) throw new Error(r.error || 'L2TP s\'u ruajt');
          await rule('KB-L2TP', ['udp'], 1701, on); await zone(); await K.apply();
        }, 'Serveri L2TP u ruajt');
        $('#psave').onclick = () => run(async () => {
          const on = $('#pon').checked; if (!pp.pptpd) await K.add('pptpd', 'service', {}, 'pptpd');
          await K.set('pptpd', 'pptpd', { enabled: on ? '1' : '0', localip: $('#plo').value.trim(), remoteip: $('#pra').value.trim() });
          const u = $('#pus').value.trim(), pw = $('#pps').value;
          if (u && pw) { if (pw.length < 8 || pw.length > 64) throw new Error('Fjalëkalimi 8–64 shenja'); for (const l of ppl) await K.del('pptpd', l['.name']); await K.add('pptpd', 'login', { username: u, password: pw }); }
          await rule('KB-PPTP', ['tcp'], 1723, on); await zone(); await K.apply();
        }, 'Serveri PPTP u ruajt');
      } };
  },
  // ---------------- ZeroTier ----------------
  async zerotier() {
    const zt = await K.get('zerotier').catch(() => ({})); const g = zt.global || {}; const nets = byType(zt, 'network'); const info = await K.plugin('zerotier').catch(() => ({}));
    return { html: `<h2>ZeroTier</h2><div class="card">${form([field('Ndezur', cb('zon', g.enabled === '1')), field('Network ID', inp('zid', (nets[0] || {}).id || '', '16 shifra nga my.zerotier.com'))])}
      <h4 style="margin-top:16px">Gjendja</h4><pre>${esc([info.info, info.networks].filter(Boolean).join('\n') || 'S\'po punon.')}</pre><p class="note">Pas lidhjes, aprovoje pajisjen te my.zerotier.com.</p></div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const id = $('#zid').value.trim().toLowerCase(); if (id && !/^[0-9a-f]{16}$/.test(id)) throw new Error('Network ID ka 16 shifra hex');
        if (zt.global) await K.set('zerotier', 'global', { enabled: $('#zon').checked ? '1' : '0' }); else await K.add('zerotier', 'zerotier', { enabled: $('#zon').checked ? '1' : '0' }, 'global');
        for (const n of nets) await K.del('zerotier', n['.name']); if (id) await K.add('zerotier', 'network', { id, allow_managed: '1' }, 'kb');
        await K.apply();
      }, 'ZeroTier u ruajt'); } };
  },
  // ---------------- IPSec site-to-site (strongSwan) ----------------
  async ipsec() {
    const c = await K.get('ipsec').catch(() => ({})); const r = c.kbsite || {}, t = c.kbnet || {};
    return { html: `<h2>IPSec (site-to-site)</h2><div class="card">${form([field('Ndezur', cb('ion', r.enabled === '1')), field('Gateway i largët', inp('igw', r.gateway || '', 'vpn.shembull.com')), field('Nënrrjeti lokal', inp('iln', t.local_subnet || '', '192.168.10.0/24')),
      field('Nënrrjeti i largët', inp('irn', t.remote_subnet || '', '192.168.20.0/24')), field('Çelësi i përbashkët (PSK)', inp('ipk', '', 'bosh = mbaje të vjetrin', 'password')), field('Dead Peer Detection', sel('idp', [['restart', 'Rinis'], ['hold', 'Mbaj'], ['clear', 'Pastro']], r.dpdaction || 'restart'))])}
      <p class="note">IKEv2, AES-256, SHA-256, grupi DH 14. Ana tjetër duhet të ketë të njëjtat.</p></div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const on = $('#ion').checked, gw = $('#igw').value.trim(), ln = $('#iln').value.trim(), rn = $('#irn').value.trim(), pk = $('#ipk').value;
        if (on && (!gw || !/\/\d+$/.test(ln) || !/\/\d+$/.test(rn))) throw new Error('Plotëso gateway-n dhe nënrrjetet (a.b.c.0/24)');
        if (on && !r.pre_shared_key && pk.length < 8) throw new Error('PSK duhet të paktën 8 shenja');
        const up = async (name, type, v) => { if (c[name]) await K.set('ipsec', name, v); else await K.add('ipsec', type, v, name); };
        if (!c.globals) await K.add('ipsec', 'ipsec', { debug: '0' }, 'globals');
        await up('kbprop', 'crypto_proposal', { encryption_algorithm: 'aes256', hash_algorithm: 'sha256', dh_group: 'modp2048' });
        await up('kbnet', 'tunnel', { local_subnet: [ln], remote_subnet: [rn], crypto_proposal: ['kbprop'], mode: 'start' });
        const rv = { enabled: on ? '1' : '0', gateway: gw, authentication_method: 'psk', tunnel: ['kbnet'], crypto_proposal: ['kbprop'], keyexchange: 'ikev2', dpdaction: $('#idp').value, dpddelay: '30s' }; if (pk) rv.pre_shared_key = pk;
        await up('kbsite', 'remote', rv);
        const f = await K.get('firewall'); for (const [nm, pr, pt] of [['KB-IPSec-IKE', ['udp'], ['500', '4500']], ['KB-IPSec-ESP', ['esp'], '']]) { const x = byType(f, 'rule').find(y => y.name === nm); const v = { name: nm, src: 'wan', proto: pr, target: 'ACCEPT', enabled: on ? '1' : '0', ...(pt ? { dest_port: pt } : {}) }; if (x) await K.set('firewall', x['.name'], v); else await K.add('firewall', 'rule', v); }
        await K.apply();
      }, 'IPSec u ruajt'); } };
  },
  // ---------------- Captive Portal (openNDS on the guest network) ----------------
  async portal() {
    const o = await K.get('opennds').catch(() => ({})); const s0 = byType(o, 'opennds')[0];
    return { html: `<h2>Captive Portal</h2><div class="card">${form([field('Ndezur', cb('con', s0 && s0.enabled === '1')), field('Titulli i faqes', inp('ctt', (s0 && s0.gatewayname) || 'Mirë se vini')), field('Koha e seancës (minuta)', inp('cto', (s0 && s0.sessiontimeout) || '1440', '', 'number'))])}
      <p class="note">Vlen për rrjetin e mysafirëve: mysafirët shohin së pari faqen dhe shtypin „Vazhdo". Ndize së pari rrjetin e mysafirëve.</p></div>`,
      bind: () => { $('#save').onclick = () => run(async () => {
        const v = { enabled: $('#con').checked ? '1' : '0', gatewayinterface: 'br-guest', gatewayname: $('#ctt').value.trim() || 'KullaOS', login_option_enabled: '1', sessiontimeout: String(Math.max(1, +$('#cto').value || 1440)) };
        if (s0) await K.set('opennds', s0['.name'], v); else await K.add('opennds', 'opennds', v, 'setup');
        await K.apply();
      }, 'Captive Portal u ruajt'); } };
  },
  // ---------------- not (yet) possible ----------------
  trig: async () => card('Port trigger', `<span class="pill offp">S'është ende</span><p class="note">Port trigger kërkon një modul të veçantë të kernelit që s'është në këtë sistem. Përdor Port forwards ose UPnP.</p>`),
  tr069: async () => card('TR069', `<span class="pill offp">S'mund të shtohet</span><p class="note">Ky sistem s'ka asnjë paketë TR069 (easycwmp/icwmp mungojnë). Përdoret vetëm nga ofruesit për menaxhim në distancë.</p>`),
  async lang() {
    return { html: `<h2>Gjuha</h2><div class="card">${form([field('Gjuha e ndërfaqes', sel('lg', [['en', 'English'], ['sq', 'Shqip']], getLang()))], 'Ruaj')}</div>`,
      bind: () => { $('#save').onclick = () => { setLang($('#lg').value); location.reload(); }; } };
  },
  // ---------------- Wi-Fi Events Feed (AP & Router) ----------------
  async wifilog() {
    const [evR, hR, kb] = await Promise.all([K.plugin('wifiEvents').catch(() => ({ events: [] })), K.plugin('hosts').catch(() => ({})), K.get('kullabox').catch(() => ({}))]);
    const hosts = hR.hosts || {}, names = kb.names || {};
    const badge = t => t === 'connected' ? ['ok', 'U lidh'] : t === 'disconnected' ? ['offp', 'U shkëput'] : t === 'auth_fail' ? ['bad', 'Fjalëkalim gabim'] : t === 'roam' ? ['warnp', 'Roaming'] : t === 'radar' ? ['warnp', 'DFS Radar'] : ['warnp', 'Kanali'];
    const rowHtml = e => {
      const [cls, lbl] = badge(e.type);
      const devNm = e.mac ? (names[macKey(e.mac)] || (hosts[e.mac] || {}).name || macVendor(e.mac)) : '–';
      return `<tr data-ev="${esc(e.type)}"><td><code>${esc(e.time || '–')}</code></td><td><span class="pill ${cls}">${esc(tr(lbl))}</span></td><td>${esc(e.band || '–')}</td><td>${e.mac ? `<b>${esc(devNm)}</b><br><small class="note">${esc(e.mac)}</small>` : '–'}</td><td class="note">${esc(e.msg || '')}</td></tr>`;
    };
    return { html: `<h2>${esc(tr('Eventet Wi-Fi'))}</h2><div class="card"><div class="row" style="justify-content:space-between;margin-bottom:12px">
      <div class="row" style="gap:6px"><button class="btn sm" data-ef="all">${esc(tr('Të gjitha'))}</button><button class="btn ghost sm" data-ef="connected">${esc(tr('Hyrjet'))}</button><button class="btn ghost sm" data-ef="disconnected">${esc(tr('Shkëputjet'))}</button><button class="btn ghost sm" data-ef="alert">${esc(tr('Gabime / Radar'))}</button></div>
      <div class="row" style="gap:10px"><label class="row" style="gap:6px;font-size:12.5px"><input id="evauto" type="checkbox"> ${esc(tr('Auto (5s)'))}</label><button class="btn ghost sm" id="evref">${esc(tr('Rifresko'))}</button></div></div>
      <div class="scroll"><table class="evtable"><thead><tr><th>Koha</th><th>Ngjarja</th><th>Brezi</th><th>Pajisja</th><th>Detaje</th></tr></thead><tbody id="evb">${(evR.events || []).length ? evR.events.map(rowHtml).join('') : `<tr><td colspan="5" class="note">${esc(tr('Asnjë ngjarje Wi-Fi ende.'))}</td></tr>`}</tbody></table></div></div>`,
      bind: () => {
        let curF = 'all';
        const applyF = f => {
          curF = f;
          document.querySelectorAll('[data-ef]').forEach(b => b.classList.toggle('ghost', b.dataset.ef !== f));
          document.querySelectorAll('#evb tr[data-ev]').forEach(trEl => {
            const t = trEl.dataset.ev;
            trEl.hidden = !(f === 'all' || (f === 'alert' ? ['auth_fail', 'radar', 'roam', 'channel'].includes(t) : t === f));
          });
        };
        document.querySelectorAll('[data-ef]').forEach(b => b.onclick = () => applyF(b.dataset.ef));
        const refreshEv = async () => {
          const tbl = document.querySelector('#evb'); if (!tbl) { clearInterval(window.__evT); return; }
          if (document.hidden) return;
          try {
            const r = await K.plugin('wifiEvents');
            tbl.innerHTML = (r.events || []).length ? r.events.map(rowHtml).join('') : `<tr><td colspan="5" class="note">${esc(tr('Asnjë ngjarje Wi-Fi ende.'))}</td></tr>`;
            applyF(curF);
          } catch (e) { /* keep */ }
        };
        $('#evref').onclick = refreshEv;
        clearInterval(window.__evT);
        $('#evauto').onchange = () => { clearInterval(window.__evT); if ($('#evauto').checked) window.__evT = setInterval(refreshEv, 5000); };
      } };
  },
  // ---------------- Encrypted DNS (DoH) + 1-Click AdBlock + Custom DNS & Local Hostnames ----------------
  async dns() {
    const [dh, hd, net, kb, dohSt] = await Promise.all([
      K.get('dhcp'), K.get('https-dns-proxy').catch(() => ({})), K.get('network'), K.get('kullabox').catch(() => ({})), K.plugin('dohStatus').catch(() => ({}))
    ]);
    const dm = byType(dh, 'dnsmasq')[0] || {}, wan = net.wan || {};
    const hds = Object.values(hd).filter(s => s && s['.type'] === 'https-dns-proxy');
    const firstHd = hds[0] || {};
    const PRESETS = [
      ['cf', 'Cloudflare (1.1.1.1)', 'https://cloudflare-dns.com/dns-query', '1.1.1.1,1.0.0.1'],
      ['cffam', 'Cloudflare Family (Malware+Adult)', 'https://family.cloudflare-dns.com/dns-query', '1.1.1.3,1.0.0.3'],
      ['quad9', 'Quad9 (Security)', 'https://dns.quad9.net/dns-query', '9.9.9.9,149.112.112.112'],
      ['adguard', 'AdGuard DNS (AdBlock)', 'https://dns.adguard-dns.com/dns-query', '94.140.14.14,94.140.15.15'],
      ['google', 'Google DNS', 'https://dns.google/dns-query', '8.8.8.8,8.8.4.4'],
      ['custom', 'Custom', firstHd.resolver_url || '', firstHd.bootstrap_dns || '1.1.1.1,8.8.8.8']
    ];
    const curPre = (PRESETS.find(p => p[0] !== 'custom' && p[2] === firstHd.resolver_url) || PRESETS[5])[0];
    const dohOn = !!dohSt.running || !!dohSt.enabled || dm.noresolv === '1';
    const adCats = asList((kb.adblock || {}).cats);
    const domains = byType(dh, 'domain');
    return { html: `<h2>DNS & AdBlock</h2><div class="grid">
      <div class="card"><div class="row" style="justify-content:space-between;margin-bottom:8px"><h4 style="margin:0">${esc(tr('DNS i enkriptuar (DNS-over-HTTPS)'))}</h4><span class="pill ${dohSt.running ? 'ok' : 'offp'}">${dohSt.running ? tr('Aktiv') : tr('Fikur')}</span></div>
      ${form([
        field('Ndezur', cb('dhon', dohOn)),
        field('Ofruesi DoH', sel('dhpre', PRESETS.map(p => [p[0], p[1]]), curPre)),
        field('URL e resolver-it', inp('dhurl', firstHd.resolver_url || PRESETS[0][2], 'https://.../dns-query')),
        field('Bootstrap DNS', inp('dhboot', firstHd.bootstrap_dns || '1.1.1.1,1.0.0.1'))
      ], 'Ruaj dhe zbato', 'dhsave')}</div>
      <div class="card"><h4 style="margin-top:0">${esc(tr('Bllokuesi i reklamave (1-Click DNS AdBlock)'))}</h4><p class="note" style="margin-top:0">${esc(tr('Bllokon reklamat, tracker-at dhe telemetrinë për gjithë rrjetin.'))}</p>
      <div class="form">
        <label>${esc(tr('Reklama & Analitika'))}</label><div>${cb('ad_ads', adCats.includes('ads'))}</div>
        <label>${esc(tr('Tracker-a socialë'))}</label><div>${cb('ad_social', adCats.includes('social'))}</div>
        <label>${esc(tr('Telemetri & Smart TV'))}</label><div>${cb('ad_tel', adCats.includes('telemetry'))}</div>
        <span></span><div><button class="btn" id="adsave">${esc(tr('Ruaj dhe zbato'))}</button></div></div></div></div>
      <div class="grid" style="margin-top:14px">
        <div class="card"><h4 style="margin-top:0">${esc(tr('DNS i personalizuar'))}</h4>${form([
          field('Mbrojtja nga rebind', cb('dreb', dm.rebind_protection !== '0')),
          field('Serverët DNS', inp('dsrv', asList(dm.server).filter(x => !x.startsWith('127.0.0.1#')).join(' '), '1.1.1.3 1.0.0.3')),
          field('Mos përdor DNS-in e ofruesit', cb('dpeer', wan.peerdns === '0'))
        ], 'Ruaj dhe zbato', 'dnsave')}</div>
        <div class="card"><h4 style="margin-top:0">${esc(tr('Emrat lokalë DNS (Local Hostnames)'))}</h4>
        <div class="scroll"><table><tr><th>Domeni</th><th>IP</th><th></th></tr>
        ${domains.length ? domains.map(d => `<tr><td><b>${esc(d.name)}</b></td><td>${esc(d.ip)}</td><td><button class="btn ghost sm" data-drm="${d['.name']}">Hiq</button></td></tr>`).join('') : `<tr><td colspan="3" class="note">${esc(tr('Asnjë hyrje ende.'))}</td></tr>`}</table></div>
        <div class="row" style="margin-top:10px;gap:8px"><input id="lhnm" placeholder="kulla.lan" style="max-width:160px"><input id="lhip" placeholder="192.168.1.1" style="max-width:150px"><button class="btn ghost sm" id="lhadd">${esc(tr('Shto'))}</button></div></div></div>`,
      bind: () => {
        $('#dhpre').onchange = () => { const p = PRESETS.find(x => x[0] === $('#dhpre').value); if (p && p[0] !== 'custom') { $('#dhurl').value = p[2]; $('#dhboot').value = p[3]; } };
        $('#dhsave').onclick = () => run(async () => {
          const on = $('#dhon').checked, url = $('#dhurl').value.trim(), boot = $('#dhboot').value.trim() || '1.1.1.1,1.0.0.1';
          if (on && !/^https:\/\/\S+/.test(url)) throw new Error('Shkruaj një URL të vlefshme HTTPS');
          if (firstHd['.name']) await K.set('https-dns-proxy', firstHd['.name'], { resolver_url: url, bootstrap_dns: boot, listen_port: '5053' });
          else await K.add('https-dns-proxy', 'https-dns-proxy', { resolver_url: url, bootstrap_dns: boot, listen_port: '5053' });
          const keepS = asList(dm.server).filter(x => !x.startsWith('127.0.0.1#'));
          await K.set('dhcp', dm['.name'], { noresolv: on ? '1' : '0' });
          await K.setList('dhcp', dm['.name'], 'server', on ? ['127.0.0.1#5053'] : keepS);
          await K.apply();
          await K.plugin('dohApply', { on });
        }, 'DoH u ruajt');
        $('#adsave').onclick = () => run(async () => {
          const c = []; if ($('#ad_ads').checked) c.push('ads'); if ($('#ad_social').checked) c.push('social'); if ($('#ad_tel').checked) c.push('telemetry');
          if (!(await kbSection('adblock'))) await K.add('kullabox', 'kullabox', {}, 'adblock');
          await K.setList('kullabox', 'adblock', 'cats', c);
          await domainsApply(); await K.apply();
        }, 'AdBlock u ruajt');
        $('#dnsave').onclick = () => run(async () => {
          const s = $('#dsrv').value.trim().split(/[\s,]+/).filter(Boolean);
          await K.set('dhcp', dm['.name'], { rebind_protection: $('#dreb').checked ? '1' : '0' });
          if (!$('#dhon').checked) await K.setList('dhcp', dm['.name'], 'server', s);
          await K.set('network', 'wan', { peerdns: $('#dpeer').checked ? '0' : '1' });
          await K.apply();
        }, 'DNS u ruajt');
        document.querySelectorAll('[data-drm]').forEach(b => b.onclick = () => run(async () => { await K.del('dhcp', b.dataset.drm); await K.apply(); }, 'U hoq'));
        $('#lhadd').onclick = () => run(async () => {
          const n = $('#lhnm').value.trim(), ip = $('#lhip').value.trim();
          if (!/^[a-z0-9.-]+$/i.test(n)) throw new Error('Emër i pavlefshëm');
          if (ip4(ip)) throw new Error(ip4(ip));
          await K.add('dhcp', 'domain', { name: n, ip }); await K.apply();
        }, 'U shtua');
      } };
  },
  // ---------------- Live Connections Monitor (Conntrack Inspector) ----------------
  async conntrack() {
    const [ctR, hR, kb] = await Promise.all([K.plugin('conntrack').catch(() => ({ items: [] })), K.plugin('hosts').catch(() => ({})), K.get('kullabox').catch(() => ({}))]);
    const hosts = hR.hosts || {}, names = kb.names || {};
    const ipName = {};
    for (const [m, h] of Object.entries(hosts)) if (h.ip) ipName[h.ip] = names[macKey(m)] || h.name || '';
    const kbFmt = b => b >= 1048576 ? `${(b / 1048576).toFixed(1)} MB` : `${Math.round((b || 0) / 1024)} KB`;
    const rowsHtml = items => items.length ? items.map(x => `<tr data-ct="${esc(`${x.src} ${ipName[x.src] || ''} ${x.dst} ${x.proto} ${x.dport}`)}"><td><b>${esc(ipName[x.src] || x.src)}</b>${ipName[x.src] ? `<br><small class="note">${esc(x.src)}</small>` : ''}</td><td><code>${esc(x.proto.toUpperCase())}</code>${x.sport ? `:${esc(x.sport)}` : ''}</td><td><code>${esc(x.dst)}</code>${x.dport ? `:${esc(x.dport)}` : ''}</td><td>${x.state ? `<span class="pill ${x.state === 'ESTABLISHED' ? 'ok' : 'offp'}">${esc(x.state)}</span>` : '–'}</td><td>${kbFmt(x.bytes)}</td></tr>`).join('') : `<tr><td colspan="5" class="note">${esc(tr('Asnjë lidhje aktive.'))}</td></tr>`;
    return { html: `<h2>${esc(tr('Lidhjet aktive'))} <span class="pill ok cl-count">${(ctR.items || []).length}</span></h2><div class="card"><div class="row" style="justify-content:space-between;margin-bottom:12px">
      <input id="ctq" placeholder="${esc(tr('Kërko IP, pajisje, port, protokoll…'))}" style="max-width:300px"><button class="btn ghost sm" id="ctref">${esc(tr('Rifresko'))}</button></div>
      <div class="scroll"><table><thead><tr><th>Pajisja / Src</th><th>Protokolli</th><th>Destinacioni</th><th>Gjendja</th><th>Trafiku</th></tr></thead><tbody id="ctb">${rowsHtml(ctR.items || [])}</tbody></table></div></div>`,
      bind: () => {
        const filter = () => {
          const q = ($('#ctq').value || '').trim().toLowerCase();
          document.querySelectorAll('#ctb tr[data-ct]').forEach(trEl => { trEl.hidden = q ? !trEl.dataset.ct.toLowerCase().includes(q) : false; });
        };
        $('#ctq').oninput = filter;
        $('#ctref').onclick = async () => { const r = await K.plugin('conntrack').catch(() => ({ items: [] })); $('#ctb').innerHTML = rowsHtml(r.items || []); filter(); };
      } };
  },
  // ---------------- Built-in WAN Latency + Download (25 MB) + Upload (4 MB) Speedtest ----------------
  async speedtest() {
    return { html: `<h2>${esc(tr('Testi i shpejtësisë'))}</h2><div class="card">
      <div class="stgrid">
        <div class="stbox"><div class="stval" id="st_dn">–</div><div class="stlbl">Download (Mbps)</div></div>
        <div class="stbox"><div class="stval" id="st_up">–</div><div class="stlbl">Upload (Mbps)</div></div>
        <div class="stbox"><div class="stval" id="st_pg">–</div><div class="stlbl">Ping (ms)</div></div>
        <div class="stbox"><div class="stval" id="st_jt">–</div><div class="stlbl">Jitter (ms)</div></div>
        <div class="stbox"><div class="stval" id="st_ls">–</div><div class="stlbl">${esc(tr('Humbje paketash'))}</div></div>
      </div>
      <div class="row" style="margin-top:14px"><button class="btn" id="stgo">${esc(tr('Fillo testin'))}</button><span class="note" id="stnote" style="margin:0">${esc(tr('Mat shpejtësinë reale (25 MB ↓ / 4 MB ↑) dhe vonesën nga ruteri drejt internetit.'))}</span></div></div>`,
      bind: () => {
        $('#stgo').onclick = () => run(async () => {
          $('#stgo').disabled = true;
          $('#stnote').textContent = tr('Duke matur shpejtësinë…');
          try {
            const r = await K.plugin('speedtest');
            $('#st_dn').textContent = r.downMbps != null ? r.downMbps.toFixed(1) : '–';
            $('#st_up').textContent = r.upMbps != null ? r.upMbps.toFixed(1) : '–';
            $('#st_pg').textContent = r.pingAvg != null ? r.pingAvg.toFixed(1) : '–';
            $('#st_jt').textContent = r.pingJitter != null ? r.pingJitter.toFixed(1) : '–';
            $('#st_ls').textContent = r.loss != null ? `${r.loss}%` : '–';
            $('#stnote').textContent = r.ok ? tr(`Testi përfundoi në ${r.elapsedSec ? r.elapsedSec.toFixed(1) : '?'} s.`) : tr(`Gabim: ${r.error || 'failed'}`);
          } finally { $('#stgo').disabled = false; }
        }, null);
      } };
  },
};
// a report for support: the diagnosis, the system and the log, as one text file
async function downloadReport() {
  try {
    const [b, i, log] = await Promise.all([K.call('system', 'board'), K.call('system', 'info'), exec('/sbin/logread', ['-l', '500'])]);
    const en = getLang() === 'en';
    const txt = `${en ? 'KullaOS Support Report' : 'KullaOS - raporti'}\n${new Date().toString()}\n\n${en ? 'Diagnosis' : 'Diagnoza'}: ${JSON.stringify(window._diag || {})}\n${en ? 'Device' : 'Pajisja'}: ${b.model || ''} · ${(await K.plugin('about').catch(() => ({}))).version || 'KullaOS'}\n${en ? 'Uptime' : 'Ndezur prej'}: ${i.uptime} s\n\n${en ? 'System Log' : 'Regjistri'}:\n${log}`;
    const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([txt], { type: 'text/plain' })); a.download = `${en ? 'kullaos-report' : 'kullaos-raporti'}-${new Date().toISOString().slice(0, 10)}.txt`; a.click();
  } catch (e) { toast(e.message); }
}
// save a device nickname in kullabox.names (works on OpenWrt 25 immediately without rpcd changes)
async function saveNickname(mac, name) {
  const kb = await K.get('kullabox').catch(() => ({}));
  if (!kb.names) await K.add('kullabox', 'kullabox', {}, 'names');
  const k = macKey(mac), v = (name || '').trim();
  if (v) await K.set('kullabox', 'names', { [k]: v });
  else await K.del('kullabox', 'names', k).catch(() => {});
  await K.apply();
}
// pin a device's current IP as a static DHCP reservation
async function pinStaticIp(mac, ip, name) {
  const m = mac.toLowerCase(), dh = await K.get('dhcp');
  const ex = byType(dh, 'host').find(x => asList(x.mac).map(a => a.toLowerCase()).includes(m));
  if (ex) await K.set('dhcp', ex['.name'], { ip, ...(name ? { name } : {}) });
  else await K.add('dhcp', 'host', { name: name || m.replace(/:/g, ''), mac: m, ip });
  await K.apply();
}
// dnsmasq: blocked domains from Domain Filter, Parental Control, and 1-Click AdBlock
const ADBLOCK_CATS = {
  ads: ['doubleclick.net', 'googlesyndication.com', 'googleadservices.com', 'adservice.google.com', 'ads.yahoo.com', 'adnxs.com', 'taboola.com', 'outbrain.com', 'criteo.com', 'pubmatic.com', 'rubiconproject.com', 'openx.net', 'amazon-adsystem.com', 'scorecardresearch.com', 'ads.mopub.com'],
  social: ['graph.facebook.com', 'pixel.facebook.com', 'connect.facebook.net', 'analytics.tiktok.com', 'ads-api.twitter.com', 'analytics.twitter.com', 'sc-static.net', 'tr.snapchat.com'],
  telemetry: ['app-measurement.com', 'firebaselogging.googleapis.com', 'telemetry.microsoft.com', 'vortex.data.microsoft.com', 'metrics.icloud.com', 'samsungcloudsolution.com', 'lgsmartad.com', 'scribe.logs.roku.com']
};
async function domainsApply() {
  const kb = await K.get('kullabox').catch(() => ({}));
  const d = kb.domains || {}, p = kb.parental || {}, ab = kb.adblock || {};
  const abList = asList(ab.cats).flatMap(c => ADBLOCK_CATS[c] || []);
  const list = [...new Set([...(d.enabled === '1' ? asList(d.list) : []), ...asList(p.words), ...abList])];
  const dh = await K.get('dhcp'); const dm = byType(dh, 'dnsmasq')[0];
  const keep = asList(dm.address).filter(a => !/\/0\.0\.0\.0$|\/::$/.test(a) || !a.startsWith('/'));
  await K.setList('dhcp', dm['.name'], 'address', [...keep, ...list.flatMap(x => [`/${x}/0.0.0.0`, `/${x}/::`])]);
}
// menus in Cudy's order, with the new pages
(function () {
  const put = (arr, items) => { arr.length = 0; items.forEach(i => arr.push(i)); };
  put(ADV['Rrjeti'], [['vlan', 'VLAN dhe portat', 'net', ALL], ['lanwan', 'LAN/WAN switch', 'sw', ['router', 'wisp']], ['lan', 'LAN', 'lan', ALL], ['dhcp', 'Serveri DHCP', 'dhcp', ALL],
    ['ipv6', 'IPv6', 'v6', RT], ['igmp', 'IGMP', 'igmp', ALL], ['iptv', 'IPTV/VLAN', 'tv', ['router']], ['qos', 'QoS', 'qos', ALL], ['dns', 'DNS & AdBlock', 'dns', RT], ['ddns', 'DDNS', 'ddns', RT],
    ['route', 'Rrugët statike', 'route', RT], ['fwd', 'Port forwards', 'fwd', RT], ['trig', 'Port trigger', 'trig', RT], ['dmz', 'DMZ', 'dmz', RT], ['online', 'Kontrolli i internetit', 'check', ALL], ['ttl', 'TTL', 'ttl', RT], ['wol', 'Wake on LAN', 'wol', ALL], ['upnp', 'UPnP', 'upnp', RT]]);
  put(ADV['Siguria'], [['fw', 'Firewall', 'fw', RT], ['macf', 'Filtri MAC', 'mac', RT], ['ipf', 'Filtri IP', 'ipf', RT], ['domf', 'Filtri i domeneve', 'dom', RT], ['bind', 'IP/MAC Binding', 'bind', RT], ['alg', 'ALG', 'alg', RT]]);
  put(ADV['Sistemi'], [['time', 'Ora e sistemit', 'time', ALL], ['firmware', 'Firmware', 'fwup', ALL], ['backup', 'Backup / Rikthim', 'backup', ALL], ['admin', 'Administrimi', 'admin', ALL], ['acct', 'Llogaria e admin-it', 'acct', ALL],
    ['lang', 'Gjuha', 'lang', ALL], ['hostname', 'Emri i pajisjes', 'admin', ALL], ['treboot', 'Rinisja me orar', 'sched', ALL], ['reboot', 'Rinisja', 'reboot', ALL], ['reset', 'Rikthim në fabrikë', 'reset', ALL], ['led', 'LED', 'led', ALL], ['tr069', 'TR069', 'tr', ['router']]]);
  // Wi-Fi and VPN are one menu each, with their pages inside
  window.GROUPS = {
    wifigrp: ['Wi-Fi', [['wireless', 'Cilësimet e Wi-Fi', 'wifi', ALL], ['clients', 'Klientët Wi-Fi', 'dev', ALL], ['wifilog', 'Eventet Wi-Fi', 'log', ALL], ['ssids', 'SSID shtesë me VLAN', 'ssid', ALL], ['guest', 'Rrjeti i mysafirëve', 'guest', RT], ['wsch', 'Orari i Wi-Fi', 'sched', ALL], ['wps', 'WPS', 'wifi', ALL]]],
    vpngrp: ['VPN', [['vpn', 'WireGuard', 'vpn', RT], ['vpnsrv', 'Serverët VPN', 'vpn', RT], ['vpn2', 'Klientët VPN', 'vpn', RT], ['zerotier', 'ZeroTier', 'net', RT], ['ipsec', 'IPSec', 'acct', RT]]],
  };
  window.GROUP_OF = Object.fromEntries(Object.entries(GROUPS).flatMap(([g, [, items]]) => items.map(x => [x[0], g])));
  GEN.splice(0, GEN.length, ['wanmode', 'Mënyra e WAN', 'wan', ['router']], ['wisp', 'WISP', 'scan', ['wisp']], ['uplink', 'Rrjeti burim', 'scan', ['ext', 'client']], ['wifigrp', 'Wi-Fi', 'wifi', ALL],
    ['vpngrp', 'VPN', 'vpn', RT], ['devices', 'Pajisjet', 'dev', ALL], ['parental', 'Kontrolli prindëror', 'guest', ['router']], ['portal', 'Captive Portal', 'portal', RT], ['firmware', 'Firmware', 'fwup', ALL]);
  DIAG.splice(0, DIAG.length, ['diagnosis', 'Diagnoza', 'diag'], ['speedtest', 'Testi i shpejtësisë', 'check'], ['conntrack', 'Lidhjet aktive', 'net'], ['ping', 'Ping', 'check'], ['traceroute', 'Traceroute', 'route'], ['nslookup', 'Nslookup', 'dns'], ['syslog', 'Regjistri i sistemit', 'log']);
  [...GEN, ...Object.values(ADV).flat(), ...DIAG, ...Object.values(GROUPS).flatMap(g => g[1])].forEach(x => { TITLE[x[0]] = x[1]; });
  ['trig', 'tr069'].forEach(k => { const t = [...GEN, ...Object.values(ADV).flat()].find(x => x[0] === k); if (t) t[5] = 'no'; });
  const base = pageFor;
  // eslint-disable-next-line no-global-assign
  pageFor = async (p, s) => (s && GROUPS[s]) ? { html: `<h2>${GROUPS[s][0]}</h2>${tiles(GROUPS[s][1])}` } : (s && FEAT[s]) ? FEAT[s]() : base(p, s);
})();
