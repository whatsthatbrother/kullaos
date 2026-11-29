// KullaBox UI: the connection to OpenWrt (ubus JSON-RPC through uhttpd, rpcd sessions, uci) and the page engine.
'use strict';
const NULL_SID = '00000000000000000000000000000000';
const K = {
  sid: sessionStorageGet('kb_sid') || NULL_SID,
  rpcId: 1,
  async call(obj, method, params = {}) {
    const r = await fetch('/ubus', { method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ jsonrpc: '2.0', id: K.rpcId++, method: 'call', params: [K.sid, obj, method, params] }) });
    const j = await r.json();
    if (j.error) { if (j.error.code === -32002) { K.logout(); } throw new Error(j.error.message || 'ubus error'); }
    const [code, data] = j.result || [];
    if (code === 6) { K.logout(); throw new Error('Seanca mbaroi'); }
    if (code) throw new Error(`${obj}.${method}: gabim ${code}`);
    return data || {};
  },
  async login(user, pass) {
    const r = await fetch('/ubus', { method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'call', params: [NULL_SID, 'session', 'login', { username: user, password: pass }] }) });
    const j = await r.json();
    const [code, data] = j.result || [];
    if (code || !data || !data.ubus_rpc_session) throw new Error('Përdoruesi ose fjalëkalimi është gabim');
    K.sid = data.ubus_rpc_session; sessionStorageSet('kb_sid', K.sid);
  },
  logout() { K.sid = NULL_SID; sessionStorageSet('kb_sid', ''); if (window.showLogin) window.showLogin(); },
  // uci
  async get(config, section) { return (await K.call('uci', 'get', section ? { config, section } : { config })).values || {}; },
  async set(config, section, values) { return K.call('uci', 'set', { config, section, values }); },
  async add(config, type, values, name) { return (await K.call('uci', 'add', name ? { config, type, name, values } : { config, type, values })).section; },
  async del(config, section, option) { return K.call('uci', 'delete', option ? { config, section, option } : { config, section }); },
  async changes() { return (await K.call('uci', 'changes', {})).changes || {}; },
  // apply everything staged; with rollback the device returns to the old state unless confirmed in time
  async apply(rollback = false, timeout = 90) {
    // nothing changed: uci answers 5 (no data), which is fine
    try { await K.call('uci', 'apply', { rollback, timeout }); } catch (e) { if (/gabim 5$/.test(e.message)) return; throw e; }
    if (!rollback) return;
    for (let i = 0; i < 20; i++) {
      await sleep(3000);
      try { await K.call('uci', 'confirm', {}); return; } catch (e) { /* device restarting the network */ }
    }
    throw new Error('Pajisja s\'u përgjigj; ndryshimi do të kthehet vetë');
  },
  async plugin(method, params = {}) { return K.call('kullabox', method, params); },
};
function sessionStorageGet(k) { try { return sessionStorage.getItem(k); } catch (e) { return null; } }
function sessionStorageSet(k, v) { try { sessionStorage.setItem(k, v); } catch (e) { /* private mode */ } }
const sleep = ms => new Promise(r => setTimeout(r, ms));
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

// "config.section.option" of a field; section may be "@type[0]"
function parsePath(p) { const [config, section, ...o] = p.split('.'); return { config, section, option: o.join('.') }; }
async function resolveSection(config, section) {
  const m = /^@([\w-]+)\[(\d+)\]$/.exec(section);
  if (!m) return section;
  const all = await K.get(config);
  const list = Object.values(all).filter(s => s['.type'] === m[1]).sort((a, b) => a['.index'] - b['.index']);
  return list[+m[2]] ? list[+m[2]]['.name'] : null;
}

/* Field types: text, pass, num, sel (o: [[value,label]...] or [value...]), bool (v: [on,off], default ['1','0']),
   inv: true when the uci option means the opposite (disabled=1 shown as "off"), list: array values joined by space,
   def: value shown when the option is not set, show: fn(values) -> visible */
function fieldHTML(f, v, i, px = 'f') {
  const id = `${px}${i}`, val = v ?? f.def ?? '';
  if (f.t === 'bool') {
    const [on] = f.v || ['1', '0'];
    let checked = String(val) === on; if (f.inv) checked = !checked;
    return `<label class="row" style="gap:8px"><input id="${id}" type="checkbox" ${checked ? 'checked' : ''}> <span>${checked ? 'Ndezur' : 'Fikur'}</span></label>`;
  }
  if (f.t === 'sel') {
    const opts = f.o.map(o => Array.isArray(o) ? o : [o, o]);
    return `<select id="${id}">${opts.map(([ov, ol]) => `<option value="${esc(ov)}"${String(ov) === String(val) ? ' selected' : ''}>${esc(ol)}</option>`).join('')}</select>`;
  }
  const shown = Array.isArray(val) ? val.join(' ') : val;
  return `<input id="${id}" type="${f.t === 'pass' ? 'password' : f.t === 'num' ? 'number' : 'text'}" value="${esc(shown)}" placeholder="${esc(f.ph || '')}">`;
}
function fieldValue(f, i, px = 'f') {
  const e = document.getElementById(`${px}${i}`);
  if (!e) return undefined;
  if (f.t === 'bool') { const [on, off] = f.v || ['1', '0']; let c = e.checked; if (f.inv) c = !c; return c ? on : off; }
  if (f.list) return e.value.trim().split(/[\s,]+/).filter(Boolean);
  return e.value.trim();
}
// a form bound to uci; save() stages and applies
async function uciForm(fields, opts = {}) {
  const vals = [];
  for (const f of fields) {
    if (!f.p) { vals.push(undefined); continue; }
    const { config, section, option } = parsePath(f.p);
    const sec = await resolveSection(config, section);
    const s = sec ? await K.get(config, sec).catch(() => ({})) : {};
    vals.push(s[option]);
  }
  const px = opts.prefix || 'f';
  const html = `<div class="form">${fields.map((f, i) => `<label for="${px}${i}">${f.l}</label><div>${f.p ? fieldHTML(f, vals[i], i, px) : f.html || ''}${f.help ? `<div class="note">${f.help}</div>` : ''}</div>`).join('')}
    <span></span><div class="row"><button class="btn" id="${opts.saveId || 'save'}">${opts.btn || 'Ruaj dhe zbato'}</button></div></div>`;
  return { html, async save() {
    for (const [i, f] of fields.entries()) {
      if (!f.p) continue;
      const v = fieldValue(f, i, px);
      if (v === undefined) continue;
      if (f.check) { const err = f.check(v); if (err) throw new Error(`${f.l}: ${err}`); }
      const { config, section, option } = parsePath(f.p);
      let sec = await resolveSection(config, section);
      if (!sec && opts.create) sec = await K.add(config, opts.create[config], {}, section.startsWith('@') ? undefined : section);
      if (!sec) continue;
      if (v === '' && !f.keepEmpty) await K.del(config, sec, option).catch(() => {});
      else await K.set(config, sec, { [option]: v });
    }
    await K.apply(!!opts.risky);
  } };
}
// a table of uci sections of one type, with add / edit / remove
async function uciList(config, type, cols, fields, title) {
  const all = await K.get(config);
  const rows = Object.values(all).filter(s => s['.type'] === type).sort((a, b) => a['.index'] - b['.index']);
  return { rows, html: `<div class="scroll"><table><tr>${cols.map(c => `<th>${c[1]}</th>`).join('')}<th></th></tr>
    ${rows.length ? rows.map(r => `<tr>${cols.map(c => `<td>${esc(Array.isArray(r[c[0]]) ? r[c[0]].join(' ') : (c[2] ? c[2](r[c[0]], r) : r[c[0]] ?? ''))}</td>`).join('')}
      <td class="row" style="gap:6px;justify-content:flex-end"><button class="btn ghost" data-edit="${r['.name']}">Ndrysho</button><button class="btn ghost" data-rm="${r['.name']}">Hiq</button></td></tr>`).join('')
    : `<tr><td colspan="${cols.length + 1}" class="note">Asnjë ${title || 'hyrje'} ende.</td></tr>`}</table></div>
    <div class="row" style="margin-top:12px"><button class="btn ghost" data-new="1">Shto</button></div>` };
}
