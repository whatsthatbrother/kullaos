// KullaBox UI: the connection to OpenWrt (ubus JSON-RPC through uhttpd, rpcd sessions, uci) and the page engine.
'use strict';
const NULL_SID = '00000000000000000000000000000000';
const K = {
  sid: sessionStorageGet('kb_sid') || NULL_SID,
  rpcId: 1,
  async call(obj, method, params = {}) {
    const r = await fetch('/ubus', { method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ jsonrpc: '2.0', id: K.rpcId++, method: 'call', params: [K.sid, obj, method, params] }) });
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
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
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    const j = await r.json();
    const [code, data] = j.result || [];
    if (code || !data || !data.ubus_rpc_session) throw new Error('Përdoruesi ose fjalëkalimi është gabim');
    K.sid = data.ubus_rpc_session; sessionStorageSet('kb_sid', K.sid);
  },
  logout() { K.sid = NULL_SID; sessionStorageSet('kb_sid', ''); if (window.showLogin) window.showLogin(); },
  // uci
  async get(config, section) { return (await K.call('uci', 'get', section ? { config, section } : { config })).values || {}; },
  async set(config, section, values) { return K.call('uci', 'set', { config, section, values }); },
  async setList(config, section, option, arr) {
    if (Array.isArray(arr) && arr.length) return K.set(config, section, { [option]: arr });
    return K.del(config, section, option).catch(() => {});
  },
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
const macKey = m => 'm_' + String(m || '').toLowerCase().replace(/[^0-9a-f]/g, '');
const OUI_MAP = {
  '000393': 'Apple', '001CB3': 'Apple', '002500': 'Apple', '040CCE': 'Apple', '086698': 'Apple', '10417F': 'Apple', '147DDA': 'Apple', '18AF61': 'Apple', '2078F0': 'Apple', '28CFE9': 'Apple', '3C0754': 'Apple', '40B395': 'Apple', '542696': 'Apple', '600308': 'Apple', '705681': 'Apple', '7C6D62': 'Apple', '8866A5': 'Apple', '9801A7': 'Apple', 'A45E60': 'Apple', 'ACBC32': 'Apple', 'B8E856': 'Apple', 'C82A14': 'Apple', 'D02598': 'Apple', 'DC2B2A': 'Apple', 'F01898': 'Apple',
  '001247': 'Samsung', '001599': 'Samsung', '001A8A': 'Samsung', '002454': 'Samsung', '08D42B': 'Samsung', '1449E0': 'Samsung', '1C5A3E': 'Samsung', '244B81': 'Samsung', '30D6C9': 'Samsung', '38AA3C': 'Samsung', '5001BB': 'Samsung', '5C0A5B': 'Samsung', '684898': 'Samsung', '78471D': 'Samsung', '8425DB': 'Samsung', '94350A': 'Samsung', 'A0821F': 'Samsung', 'B407F9': 'Samsung', 'CC07AB': 'Samsung', 'E47CF9': 'Samsung',
  '001B21': 'Intel', '001E64': 'Intel', '00216A': 'Intel', '0024D7': 'Intel', '0C8BFD': 'Intel', '185E0F': 'Intel', '340286': 'Intel', '4851B7': 'Intel', '5C514F': 'Intel', '7C7A91': 'Intel', '8C8D28': 'Intel', 'A44CC8': 'Intel', 'B4B676': 'Intel', 'D43D7E': 'Intel', 'F48C50': 'Intel',
  '001A11': 'Google', '3C5AB4': 'Google', '546009': 'Google', '94EB2C': 'Google', 'A47733': 'Google', 'F4F5D8': 'Google', 'F88FCA': 'Google',
  '0C1DAF': 'Xiaomi', '14F65A': 'Xiaomi', '286C07': 'Xiaomi', '34CE00': 'Xiaomi', '508F4C': 'Xiaomi', '640980': 'Xiaomi', '7451BA': 'Xiaomi', '7C1DD9': 'Xiaomi', '98FAE3': 'Xiaomi', 'B0E235': 'Xiaomi', 'C40BCB': 'Xiaomi', 'F0B429': 'Xiaomi',
  '001D0F': 'TP-Link', '14CC20': 'TP-Link', '50C7BF': 'TP-Link', '60E327': 'TP-Link', '98DAC4': 'TP-Link', 'B04E26': 'TP-Link', 'C025E9': 'TP-Link', 'E8DE27': 'TP-Link',
  '24A43C': 'Ubiquiti', '44D9E7': 'Ubiquiti', '687251': 'Ubiquiti', '7483C2': 'Ubiquiti', '802AA8': 'Ubiquiti', 'B4FBE4': 'Ubiquiti', 'F09FC2': 'Ubiquiti',
  '000C42': 'MikroTik', '488F5A': 'MikroTik', '64D154': 'MikroTik', '744D28': 'MikroTik', 'B869F4': 'MikroTik', 'CC2DE0': 'MikroTik', 'D401C3': 'MikroTik', 'E48D8C': 'MikroTik',
  'C83A35': 'Tenda/Cudy', 'D83214': 'Tenda/Cudy', 'E865D4': 'Cudy', '6C1FF7': 'Ugreen',
  '001882': 'Huawei', '00259E': 'Huawei', '04F938': 'Huawei', '20A680': 'Huawei', '4846FB': 'Huawei', '70723C': 'Huawei', '8828B3': 'Huawei', 'AC853D': 'Huawei', 'E0247F': 'Huawei',
  '94652D': 'OnePlus', 'A091C8': 'OnePlus', 'C0EEFB': 'OnePlus', '000A28': 'Motorola', '1C56FE': 'Motorola', '84100D': 'Motorola', 'E89120': 'Motorola',
  '001D0D': 'Sony', '0024BE': 'Sony', '280DFC': 'Sony', '709E29': 'Sony', 'FC0FE6': 'Sony', '001B7A': 'Nintendo', '34AF2C': 'Nintendo', '7CBB8A': 'Nintendo', '98B6E9': 'Nintendo', 'E84ECE': 'Nintendo',
  '001E75': 'LG', '10683F': 'LG', '388C50': 'LG', '64BC0C': 'LG', 'A823FE': 'LG', '0050F2': 'Microsoft', '281878': 'Microsoft', '6045BD': 'Microsoft', '7C1E52': 'Microsoft',
  '18FE34': 'Espressif', '240AC4': 'Espressif', '30AEA4': 'Espressif', '4C11AE': 'Espressif', 'A4CF12': 'Espressif', 'B827EB': 'Raspberry Pi', 'DCA632': 'Raspberry Pi', 'E45F01': 'Raspberry Pi', '28CDC1': 'Raspberry Pi',
  '00E04C': 'Realtek', '525400': 'QEMU/KVM', '000C29': 'VMware', '080027': 'VirtualBox', '001018': 'Broadcom', '000CE7': 'MediaTek', '00037F': 'Qualcomm',
  '001422': 'Dell', '1866DA': 'Dell', '549F35': 'Dell', 'B8AC6F': 'Dell', 'F8BC12': 'Dell', '0017A4': 'HP', '3C5282': 'HP', '6C3BE5': 'HP', '9457A5': 'HP',
  '001558': 'Lenovo', '28D244': 'Lenovo', '54EE75': 'Lenovo', '98FA9B': 'Lenovo', '049226': 'Asus', '1C872C': 'Asus', '38D547': 'Asus', 'AC9E17': 'Asus',
  '001132': 'Synology', '001B2F': 'Netgear', '20E52A': 'Netgear', '00000C': 'Cisco', '0C47C9': 'Amazon', '44650D': 'Amazon', '74C246': 'Amazon', 'F0272D': 'Amazon', '000D4B': 'Roku', 'B0A737': 'Roku', 'D83134': 'Roku',
};
function macVendor(m) {
  const c = String(m || '').replace(/[^0-9a-f]/gi, '').toUpperCase();
  if (c.length < 6) return '–';
  if (parseInt(c.slice(0, 2), 16) & 2) return 'MAC private';
  return OUI_MAP[c.slice(0, 6)] || '–';
}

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
  if (f.t === 'pass') return `<div class="pwbox"><input id="${id}" type="password" value="${esc(shown)}" placeholder="${esc(f.ph || '')}"><button type="button" class="pwtog" data-pw="${id}" aria-label="Show password">SHOW</button></div>`;
  return `<input id="${id}" type="${f.t === 'num' ? 'number' : 'text'}" value="${esc(shown)}" placeholder="${esc(f.ph || '')}">`;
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
  const uniqueConfigs = [...new Set(fields.filter(f => f.p).map(f => parsePath(f.p).config))];
  const cfgs = Object.fromEntries(await Promise.all(uniqueConfigs.map(async c => [c, await K.get(c).catch(() => ({}))])));
  const vals = fields.map(f => {
    if (!f.p) return undefined;
    const { config, section, option } = parsePath(f.p);
    const all = cfgs[config] || {};
    let sec = section;
    const m = /^@([\w-]+)\[(\d+)\]$/.exec(section);
    if (m) {
      const list = Object.values(all).filter(s => s['.type'] === m[1]).sort((a, b) => a['.index'] - b['.index']);
      sec = list[+m[2]] ? list[+m[2]]['.name'] : null;
    }
    return (sec && all[sec]) ? all[sec][option] : undefined;
  });
  const px = opts.prefix || 'f';
  const html = `<div class="form">${fields.map((f, i) => `<label for="${px}${i}">${f.l}</label><div>${f.p ? fieldHTML(f, vals[i], i, px) : f.html || ''}${f.help ? `<div class="note">${f.help}</div>` : ''}</div>`).join('')}
    ${opts.noBtn ? '' : `<span></span><div class="row"><button class="btn" id="${opts.saveId || 'save'}">${opts.btn || 'Ruaj dhe zbato'}</button></div>`}</div>`;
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
      if ((v === '' || (Array.isArray(v) && v.length === 0)) && !f.keepEmpty) await K.del(config, sec, option).catch(() => {});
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
