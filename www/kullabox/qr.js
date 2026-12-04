// Offline ISO-18004 QR Code SVG generator (Byte mode, ECC Level L, Versions 1-12) for Wi-Fi & WireGuard
'use strict';
(function () {
  const GF_EXP = new Uint8Array(512), GF_LOG = new Uint8Array(256);
  for (let i = 0, x = 1; i < 255; i++) {
    GF_EXP[i] = x; GF_EXP[i + 255] = x; GF_LOG[x] = i;
    x <<= 1; if (x & 0x100) x ^= 0x11d;
  }
  const gfMul = (a, b) => (a && b) ? GF_EXP[GF_LOG[a] + GF_LOG[b]] : 0;
  function rsPoly(ecLen) {
    let p = [1];
    for (let i = 0; i < ecLen; i++) {
      const np = new Array(p.length + 1).fill(0), r = GF_EXP[i];
      for (let j = 0; j < p.length; j++) { np[j] ^= p[j]; np[j + 1] ^= gfMul(p[j], r); }
      p = np;
    }
    return p;
  }
  function rsEncode(data, ecLen) {
    const gen = rsPoly(ecLen), res = new Array(ecLen).fill(0);
    for (const b of data) {
      const f = b ^ res[0];
      for (let i = 0; i < ecLen - 1; i++) res[i] = res[i + 1];
      res[ecLen - 1] = 0;
      if (f) for (let i = 0; i < ecLen; i++) res[i] ^= gfMul(gen[i + 1], f);
    }
    return res;
  }
  // [ecPerBlock, g1Count, g1Data, g2Count, g2Data] for ECC Level L, Versions 1..12
  const SPEC = [
    null,
    [7, 1, 19, 0, 0], [10, 1, 34, 0, 0], [15, 1, 55, 0, 0], [20, 1, 80, 0, 0],
    [26, 1, 108, 0, 0], [18, 2, 68, 0, 0], [20, 2, 78, 0, 0], [24, 2, 97, 0, 0],
    [30, 2, 116, 0, 0], [18, 2, 68, 2, 69], [20, 4, 81, 0, 0], [24, 2, 92, 2, 93]
  ];
  const ALIGN = [
    null, [], [6, 18], [6, 22], [6, 26], [6, 30], [6, 34],
    [6, 22, 38], [6, 24, 42], [6, 26, 46], [6, 28, 50], [6, 30, 54], [6, 32, 58]
  ];
  const REM_BITS = [0, 0, 7, 7, 7, 7, 7, 0, 0, 0, 0, 0, 0];

  function bchFormat(mask) {
    const d = (1 << 3) | mask;
    let c = d << 10;
    for (let i = 4; i >= 0; i--) if (c & (1 << (i + 10))) c ^= (0x537 << i);
    return ((d << 10) | c) ^ 0x5412;
  }
  function bchVersion(ver) {
    let c = ver << 12;
    for (let i = 5; i >= 0; i--) if (c & (1 << (i + 12))) c ^= (0x1f25 << i);
    return (ver << 12) | c;
  }
  function encodeBits(bytes) {
    let ver = 0;
    for (let v = 1; v < SPEC.length; v++) {
      const sp = SPEC[v], totalData = sp[1] * sp[2] + sp[3] * sp[4];
      const hdrBits = 4 + (v >= 10 ? 16 : 8);
      if (hdrBits + bytes.length * 8 <= totalData * 8) { ver = v; break; }
    }
    if (!ver) throw new Error('QR payload too large');
    const sp = SPEC[ver], totalData = sp[1] * sp[2] + sp[3] * sp[4];
    const bits = [];
    const pushBits = (val, len) => { for (let i = len - 1; i >= 0; i--) bits.push((val >> i) & 1); };
    pushBits(4, 4);
    pushBits(bytes.length, ver >= 10 ? 16 : 8);
    for (const b of bytes) pushBits(b, 8);
    for (let i = 0; i < 4 && bits.length < totalData * 8; i++) bits.push(0);
    while (bits.length % 8 !== 0) bits.push(0);
    const data = [];
    for (let i = 0; i < bits.length; i += 8) {
      let b = 0; for (let j = 0; j < 8; j++) b = (b << 1) | bits[i + j]; data.push(b);
    }
    for (let p = 0; data.length < totalData; p++) data.push(p & 1 ? 0x11 : 0xec);

    const blocks = [], ecBlocks = [];
    let off = 0;
    for (let i = 0; i < sp[1]; i++) { const bl = data.slice(off, off + sp[2]); blocks.push(bl); ecBlocks.push(rsEncode(bl, sp[0])); off += sp[2]; }
    for (let i = 0; i < sp[3]; i++) { const bl = data.slice(off, off + sp[4]); blocks.push(bl); ecBlocks.push(rsEncode(bl, sp[0])); off += sp[4]; }
    const out = [];
    const maxDataLen = Math.max(sp[2], sp[4]);
    for (let i = 0; i < maxDataLen; i++) for (const b of blocks) if (i < b.length) out.push(b[i]);
    for (let i = 0; i < sp[0]; i++) for (const e of ecBlocks) out.push(e[i]);
    const finalBits = [];
    for (const b of out) for (let i = 7; i >= 0; i--) finalBits.push((b >> i) & 1);
    for (let i = 0; i < REM_BITS[ver]; i++) finalBits.push(0);
    return { ver, bits: finalBits };
  }
  function makeMatrix(ver) {
    const n = ver * 4 + 17;
    const mod = Array.from({ length: n }, () => new Array(n).fill(null));
    const func = Array.from({ length: n }, () => new Array(n).fill(false));
    const set = (r, c, v) => { if (r >= 0 && r < n && c >= 0 && c < n) { mod[r][c] = v ? 1 : 0; func[r][c] = true; } };
    const finder = (tr, tc) => {
      for (let r = -1; r <= 7; r++) for (let c = -1; c <= 7; c++) {
        const inB = r >= 0 && r <= 6 && c >= 0 && c <= 6;
        const on = inB && (r === 0 || r === 6 || c === 0 || c === 6 || (r >= 2 && r <= 4 && c >= 2 && c <= 4));
        set(tr + r, tc + c, on);
      }
    };
    finder(0, 0); finder(0, n - 7); finder(n - 7, 0);
    const ap = ALIGN[ver];
    for (const r of ap) for (const c of ap) {
      if ((r === 6 && c === 6) || (r === 6 && c === n - 7) || (r === n - 7 && c === 6)) continue;
      for (let dr = -2; dr <= 2; dr++) for (let dc = -2; dc <= 2; dc++) {
        set(r + dr, c + dc, Math.abs(dr) === 2 || Math.abs(dc) === 2 || (dr === 0 && dc === 0));
      }
    }
    for (let i = 8; i < n - 8; i++) {
      if (!func[6][i]) set(6, i, i % 2 === 0);
      if (!func[i][6]) set(i, 6, i % 2 === 0);
    }
    set(4 * ver + 9, 8, 1);
    for (let i = 0; i < 9; i++) { if (i !== 6) { func[8][i] = true; func[i][8] = true; } }
    for (let i = 0; i < 8; i++) { func[8][n - 1 - i] = true; func[n - 1 - i][8] = true; }
    if (ver >= 7) {
      const vb = bchVersion(ver);
      for (let i = 0; i < 18; i++) {
        const bit = (vb >> i) & 1, r = Math.floor(i / 3), c = n - 11 + (i % 3);
        set(r, c, bit); set(c, r, bit);
      }
    }
    return { n, mod, func };
  }
  const MASK_FN = [
    (r, c) => (r + c) % 2 === 0, (r) => r % 2 === 0, (r, c) => c % 3 === 0,
    (r, c) => (r + c) % 3 === 0, (r, c) => (Math.floor(r / 2) + Math.floor(c / 3)) % 2 === 0,
    (r, c) => ((r * c) % 2 + (r * c) % 3) === 0, (r, c) => (((r * c) % 2) + ((r * c) % 3)) % 2 === 0,
    (r, c) => (((r + c) % 2) + ((r * c) % 3)) % 2 === 0
  ];
  function applyFormat(mod, n, mask) {
    const f = bchFormat(mask);
    for (let i = 0; i < 15; i++) {
      const bit = (f >> i) & 1;
      if (i < 6) mod[i][8] = bit; else if (i < 8) mod[i + 1][8] = bit; else mod[n - 15 + i][8] = bit;
      if (i < 8) mod[8][n - 1 - i] = bit; else if (i < 9) mod[8][7] = bit; else mod[8][14 - i] = bit;
    }
  }
  function score(mod, n) {
    let pen = 0, dark = 0;
    for (let r = 0; r < n; r++) {
      let runR = 0, prevR = -1, runC = 0, prevC = -1;
      for (let c = 0; c < n; c++) {
        if (mod[r][c]) dark++;
        if (mod[r][c] === prevR) { if (++runR === 5) pen += 3; else if (runR > 5) pen++; } else { prevR = mod[r][c]; runR = 1; }
        if (mod[c][r] === prevC) { if (++runC === 5) pen += 3; else if (runC > 5) pen++; } else { prevC = mod[c][r]; runC = 1; }
        if (r < n - 1 && c < n - 1 && mod[r][c] === mod[r][c + 1] && mod[r][c] === mod[r + 1][c] && mod[r][c] === mod[r + 1][c + 1]) pen += 3;
      }
    }
    return pen + Math.floor(Math.abs(dark * 100 / (n * n) - 50) / 5) * 10;
  }
  function buildQr(text) {
    const bytes = Array.from(new TextEncoder().encode(String(text || '')));
    const { ver, bits } = encodeBits(bytes);
    const { n, mod, func } = makeMatrix(ver);
    let idx = 0, dir = -1;
    for (let col = n - 1; col > 0; col -= 2) {
      if (col === 6) col--;
      for (let i = 0; i < n; i++) {
        const r = dir === -1 ? n - 1 - i : i;
        for (const c of [col, col - 1]) if (!func[r][c]) mod[r][c] = bits[idx++] || 0;
      }
      dir = -dir;
    }
    let best = null, bestScore = 1e9;
    for (let m = 0; m < 8; m++) {
      const cand = mod.map((row, r) => row.map((v, c) => func[r][c] ? v : (v ^ (MASK_FN[m](r, c) ? 1 : 0))));
      applyFormat(cand, n, m);
      const sc = score(cand, n);
      if (sc < bestScore) { bestScore = sc; best = cand; }
    }
    return { n, mod: best };
  }
  window.qrSvg = function (text, size = 210) {
    const { n, mod } = buildQr(text), q = 4, total = n + q * 2;
    let d = '';
    for (let r = 0; r < n; r++) for (let c = 0; c < n; c++) if (mod[r][c]) d += `M${c + q},${r + q}h1v1h-1z`;
    return `<svg viewBox="0 0 ${total} ${total}" width="${size}" height="${size}" class="qrsvg" shape-rendering="crispEdges" role="img" aria-label="QR Code"><rect width="${total}" height="${total}" fill="#ffffff"/><path d="${d}" fill="#111215"/></svg>`;
  };
  window.wifiQrString = function (ssid, enc, key, hidden) {
    const qEsc = s => String(s || '').replace(/([\\;,:"])/g, '\\$1');
    const t = (!enc || enc === 'none') ? 'nopass' : 'WPA';
    return `WIFI:T:${t};S:${qEsc(ssid)};${t === 'WPA' ? `P:${qEsc(key)};` : ''}${hidden ? 'H:true;' : ''};`;
  };
  window.showQrModal = function (title, subtitle, payload, copyText) {
    let wrap = document.getElementById('qrmodal');
    if (wrap) wrap.remove();
    wrap = document.createElement('div');
    wrap.id = 'qrmodal';
    wrap.className = 'qrmod-bg';
    const e = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
    wrap.innerHTML = `<div class="card qrmod" role="dialog" aria-modal="true"><div class="row" style="justify-content:space-between;align-items:flex-start"><div><h3 style="margin:0">${e(title)}</h3>${subtitle ? `<p class="note" style="margin:4px 0 0">${e(subtitle)}</p>` : ''}</div><button class="upd-x" id="qrx" aria-label="Close">×</button></div><div class="qrbox">${window.qrSvg(payload, 220)}</div><div class="row" style="justify-content:center;gap:10px">${copyText ? `<button class="btn ghost sm" id="qrcopy">${e(typeof tr === 'function' ? tr('Kopjo') : 'Copy')}</button>` : ''}<button class="btn sm" id="qrclose">${e(typeof tr === 'function' ? tr('Mbyll') : 'Close')}</button></div></div>`;
    document.body.appendChild(wrap);
    const close = () => { wrap.remove(); document.removeEventListener('keydown', onKey); };
    const onKey = ev => { if (ev.key === 'Escape') close(); };
    document.addEventListener('keydown', onKey);
    wrap.onclick = ev => { if (ev.target === wrap) close(); };
    wrap.querySelector('#qrx').onclick = close;
    wrap.querySelector('#qrclose').onclick = close;
    const cp = wrap.querySelector('#qrcopy');
    if (cp) cp.onclick = async () => {
      try { await navigator.clipboard.writeText(copyText); if (typeof toast === 'function') toast(tr('U kopjua')); } catch (err) { /* ignore */ }
    };
  };
})();
