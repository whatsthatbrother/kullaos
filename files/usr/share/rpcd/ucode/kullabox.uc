// KullaBox rpcd plugin (ucode): what the UI needs beyond uci, so that no LuCI is needed on the device.
'use strict';

import { popen, readfile, writefile, stat, unlink } from 'fs';

function sh(cmd) {
	const p = popen(cmd, 'r');
	if (!p) return { code: -1, output: '' };
	const out = p.read('all');
	return { code: p.close(), output: out };
}
// latest.json of the update repo, fetched to a file (two tries); { j } or { err } with uclient-fetch's own message
// The latest release through api.github.com (github.com itself may be unreachable from the router):
// release JSON -> latest.json asset (Accept: octet-stream redirects to release-assets.githubusercontent.com).
// Returns { j, bin } (bin = API URL of the image asset) or { err }.
const OCTET = "--header='Accept: application/octet-stream'";
function fetchLatest(repo) {
	let err = '';
	for (let i = 0; i < 2; i++) {
		unlink('/tmp/kb-release.json'); unlink('/tmp/kb-latest.json');
		const r = sh(`uclient-fetch -T 20 -O /tmp/kb-release.json https://api.github.com/repos/${repo}/releases/latest 2>&1`);
		let rel; try { rel = json(readfile('/tmp/kb-release.json') || ''); } catch (e) { err = 'api: ' + (trim(r.output) || 'exit ' + r.code); continue; }
		let lj, bins = {};
		for (let a in (rel.assets || [])) { if (a.name == 'latest.json') lj = a.url; else bins[a.name] = a.url; }
		if (!lj) return { err: 'release without latest.json' };
		const r2 = sh(`uclient-fetch -T 20 ${OCTET} -O /tmp/kb-latest.json ${lj} 2>&1`);
		try { const j = json(readfile('/tmp/kb-latest.json') || ''); unlink('/tmp/kb-release.json'); unlink('/tmp/kb-latest.json'); return { j: j, bin: bins[j.file] }; } catch (e) { err = 'latest.json: ' + (trim(r2.output) || 'exit ' + r2.code); }
	}
	unlink('/tmp/kb-release.json'); unlink('/tmp/kb-latest.json');
	return { err: substr(err, -200) };
}
const q = s => "'" + replace(s, "'", "'\\''") + "'";
// SHA-256 of a PEM certificate's DER, as OpenVPN shows fingerprints (AA:BB:...)
function fp(pem) {
	const h = trim(sh(`sed -n '/BEGIN/,/END/p' ${pem} | grep -v -- '-----' | base64 -d | sha256sum | cut -d' ' -f1`).output);
	return join(':', map(match(uc(h), /../g), x => x[0]));
}
// the server's configuration with every client's fingerprint
function ovpnWrite() {
	const set = split(trim(readfile('/etc/openvpn/kb/settings') || '1194 udp 10.8.0.0'), ' ');
	let fps = [];
	for (let f in split(trim(sh('ls /etc/openvpn/kb 2>/dev/null').output), '\n')) if (match(f, /^client-.+\.crt$/)) push(fps, fp('/etc/openvpn/kb/' + f));
	const base = replace(set[2], /\.0$/, '');
	writefile('/etc/openvpn/kb/server.conf', `dev tun-kb\nproto ${set[1]}\nport ${set[0]}\nserver ${set[2]} 255.255.255.0\ntopology subnet\ndh none\ncert /etc/openvpn/kb/server.crt\nkey /etc/openvpn/kb/server.key\n<peer-fingerprint>\n${join('\n', length(fps) ? fps : ['00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00:00'])}\n</peer-fingerprint>\npush "redirect-gateway def1"\npush "dhcp-option DNS ${base}.1"\nkeepalive 10 60\npersist-key\npersist-tun\ndata-ciphers AES-256-GCM:AES-128-GCM:CHACHA20-POLY1305\n`);
}

const methods = {
	// the root password (8-64 characters), as passwd sets it
	setPassword: {
		args: { password: '' },
		call: function(req) {
			const pw = req.args.password;
			if (type(pw) != 'string' || length(pw) < 8 || length(pw) > 64 || match(pw, /[\n\r]/))
				return { result: false, error: 'invalid password' };
			const r = sh(`(echo ${q(pw)}; sleep 1; echo ${q(pw)}) | passwd root 2>&1`);
			return { result: r.code == 0 };
		}
	},
	// the devices the router knows: DHCP leases and the ARP table
	// the Wi-Fi client IP table: (re)load it if missing, and say what the kernel has
	seenDiag: {
		call: function() {
			let load = '';
			if (sh('nft list table bridge kb_seen >/dev/null 2>&1').code != 0) load = trim(sh('nft -f /etc/kb-seen.nft 2>&1').output) || 'loaded now';
			const set = sh('nft list set bridge kb_seen seen 2>&1').output;
			return {
				load: load || 'already loaded',
				entries: length(match(set, /expires/g) || []) || length(split(set, ',')) - 1,
				set: substr(trim(set), 0, 600),
				modules: trim(sh("lsmod | grep -E 'nft_meta_bridge|nf_tables|bridge' | cut -d' ' -f1 | tr '\\n' ' '").output),
				bridger: trim(sh('pgrep -x bridger >/dev/null && echo running || echo no').output),
				ports: trim(sh("ls /sys/class/net/br-lan/brif 2>/dev/null | tr '\\n' ' '").output),
				init: trim(sh('ls /etc/rc.d/ 2>/dev/null | grep kb-seen').output) || 'not enabled'
			};
		}
	},
	// Forget a device: drop the IPs learned for its MAC from the bridge table
	forget: {
		args: { mac: '' },
		call: function(req) {
			const m = lc(req.args.mac || '');
			if (!match(m, /^([0-9a-f]{2}:){5}[0-9a-f]{2}$/)) return { result: false, error: 'bad mac' };
			let n = 0;
			for (let l in split(sh('nft list set bridge kb_seen seen 2>/dev/null').output, ',')) {
				const x = match(l, /([0-9a-f]{2}(:[0-9a-f]{2}){5}) \. ([0-9.]+)/);
				if (x && lc(x[1]) == m) { sh(`nft delete element bridge kb_seen seen '{ ${m} . ${x[3]} }' 2>/dev/null`); n++; }
			}
			return { result: true, removed: n };
		}
	},
	hosts: {
		call: function() {
			const out = {};
			for (let l in split(readfile('/tmp/dhcp.leases') || '', '\n')) {
				const f = split(l, ' ');
				if (length(f) >= 4) out[lc(f[1])] = { ip: f[2], name: f[3] != '*' ? f[3] : '', lease: +f[0] };
			}
			for (let l in split(readfile('/proc/net/arp') || '', '\n')) {
				const f = split(trim(replace(l, /\s+/g, ' ')), ' ');
				if (length(f) >= 6 && f[0] != 'IP' && f[3] != '00:00:00:00:00:00') {
					const m = lc(f[3]);
					out[m] = out[m] || { ip: f[0], name: '' };
					out[m].dev = f[5];
				}
			}
			// Wi-Fi clients seen on the bridge (AP mode: their IPs come from their own traffic)
			for (let l in split(sh('nft list set bridge kb_seen seen 2>/dev/null').output, ',')) {
				const m = match(l, /([0-9a-f]{2}(:[0-9a-f]{2}){5}) \. ([0-9.]+)/);
				if (m && !match(m[3], /^169\.254\./)) { const k = lc(m[1]); out[k] = out[k] || { name: '' }; if (!out[k].ip) out[k].ip = m[3]; }
			}
			return { hosts: out };
		}
	},
	// the uploaded image: is it one this device accepts?
	firmwareCheck: {
		call: function() {
			if (!stat('/tmp/firmware.bin')) return { valid: false, error: 'no file' };
			const r = sh('sysupgrade -T /tmp/firmware.bin 2>&1');
			return { valid: r.code == 0, output: r.output, size: stat('/tmp/firmware.bin').size };
		}
	},
	// online updates: GitHub Releases of the repo in kullabox.main.repo; latest.json = {version, file, sha256}
	updateCheck: {
		call: function() {
			const repo = trim(sh('uci -q get kullabox.main.repo').output);
			if (!match(repo, /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/)) return { error: 'no repo' };
			const f = fetchLatest(repo); if (f.err) return { error: 'no answer from the update server (' + f.err + ')' }; const j = f.j;
			return { current: trim(readfile('/etc/kullabox_version') || ''), latest: j.version, file: j.file, sha256: j.sha256, notes: j.notes };
		}
	},
	// why the router can't reach the update server: reliable targets + GitHub again without TCP timestamps
	updateDiag: {
		call: function() {
			const t = (u) => { const r = sh(`uclient-fetch -T 8 -O /dev/null ${u} 2>&1`); return r.code == 0 ? 'ok' : (trim(r.output) ? substr(pop(split(trim(r.output), '\n')), 0, 60) : 'exit ' + r.code); };
			const out = {};
			out['api.github.com'] = t('https://api.github.com/');
			out['release-assets.githubusercontent.com'] = t('https://release-assets.githubusercontent.com/');
			out['github.com'] = t('https://github.com/');
			out['example.com'] = t('https://example.com/');
			out['http 1.1.1.1'] = t('http://1.1.1.1/');
			const ts = trim(readfile('/proc/sys/net/ipv4/tcp_timestamps') || '');
			writefile('/proc/sys/net/ipv4/tcp_timestamps', '0');
			out['github.com no-timestamps'] = t('https://github.com/');
			writefile('/proc/sys/net/ipv4/tcp_timestamps', ts || '1');
			out.time = trim(sh('date -u').output);
			return out;
		}
	},
	// the last releases (name, date, notes) for the Firmware page's changelog
	changelog: {
		call: function() {
			const repo = trim(sh('uci -q get kullabox.main.repo').output);
			if (!match(repo, /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/)) return { error: 'no repo' };
			unlink('/tmp/kb-releases.json');
			const r = sh(`uclient-fetch -T 20 -O /tmp/kb-releases.json 'https://api.github.com/repos/${repo}/releases?per_page=3' 2>&1`);
			let l; try { l = json(readfile('/tmp/kb-releases.json') || ''); unlink('/tmp/kb-releases.json'); } catch (e) { unlink('/tmp/kb-releases.json'); return { error: trim(r.output) || 'no answer' }; }
			return { releases: map(filter(l, x => !x.draft), x => ({ name: x.name, date: substr(x.published_at || '', 0, 10), notes: x.body || '' })) };
		}
	},
	updateDownload: {
		call: function() {
			const repo = trim(sh('uci -q get kullabox.main.repo').output);
			if (!match(repo, /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/)) return { valid: false, error: 'no repo' };
			const f = fetchLatest(repo); if (f.err) return { valid: false, error: f.err }; const j = f.j;
			if (!match(j.file || '', /^[A-Za-z0-9_.-]+\.bin$/) || !match(j.sha256 || '', /^[0-9a-f]{64}$/)) return { valid: false, error: 'bad release' };
			unlink('/tmp/firmware.bin');
			if (!match(f.bin || '', /^https:\/\/api\.github\.com\/repos\/[A-Za-z0-9_.\/-]+$/)) return { valid: false, error: 'image not in release' };
			const r = sh(`uclient-fetch -q -T 120 ${OCTET} -O /tmp/firmware.bin ${f.bin} 2>&1`);
			if (r.code != 0) return { valid: false, error: r.output };
			if (trim(sh("sha256sum /tmp/firmware.bin | cut -d' ' -f1").output) != j.sha256) { unlink('/tmp/firmware.bin'); return { valid: false, error: 'checksum mismatch' }; }
			const t = sh('sysupgrade -T /tmp/firmware.bin 2>&1');
			return { valid: t.code == 0, output: t.output, size: stat('/tmp/firmware.bin').size, version: j.version };
		}
	},
	// install it (keep = the settings stay); the device restarts by itself
	upgrade: {
		args: { keep: true },
		call: function(req) {
			if (sh('sysupgrade -T /tmp/firmware.bin >/dev/null 2>&1').code != 0) return { result: false, error: 'invalid image' };
			sh(`(sleep 2; sysupgrade ${req.args.keep === false ? '-n ' : ''}/tmp/firmware.bin) >/dev/null 2>&1 &`);
			return { result: true };
		}
	},
	// restore an uploaded backup, then restart
	restore: {
		call: function() {
			if (!stat('/tmp/backup.tar.gz')) return { result: false, error: 'no file' };
			const r = sh('sysupgrade -r /tmp/backup.tar.gz 2>&1');
			if (r.code != 0) { unlink('/tmp/backup.tar.gz'); return { result: false, error: r.output }; }
			sh('(sleep 2; reboot) >/dev/null 2>&1 &');
			return { result: true };
		}
	},
	// timed jobs of KullaBox (Wi-Fi schedule, timed reboot, online detection): lines marked "#kb:<name>" in root's crontab
	cronGet: {
		call: function() {
			const out = {};
			for (let l in split(readfile('/etc/crontabs/root') || '', '\n')) { const m = match(l, /^(.*) #kb:([a-z0-9_-]+)$/); if (m) out[m[2]] = m[1]; }
			return { jobs: out };
		}
	},
	cronSet: {
		args: { name: '', lines: [] },
		call: function(req) {
			const name = req.args.name;
			if (!match(name, /^[a-z0-9_-]+$/)) return { result: false, error: 'bad name' };
			const keep = filter(split(readfile('/etc/crontabs/root') || '', '\n'), l => l != '' && !match(l, regexp(' #kb:' + name + '$')));
			for (let l in (req.args.lines || [])) {
				// only "m h dom mon dow command" with the commands KullaBox uses
				if (!match(l, /^[0-9*\/,-]+ [0-9*\/,-]+ \* \* [0-9*,-]+ (wifi (up|down)|reboot|\/usr\/libexec\/kullabox-online|etherwake -b -i br-lan [0-9a-f:]{17})$/)) return { result: false, error: 'bad line: ' + l };
				push(keep, l + ' #kb:' + name);
			}
			writefile('/etc/crontabs/root', join('\n', keep) + '\n');
			sh('/etc/init.d/cron enable; /etc/init.d/cron restart');
			return { result: true };
		}
	},
	// extra nftables rules of KullaBox (TTL, per-device speed limits), in a file fw4 includes
	nftSet: {
		args: { name: '', rules: '' },
		call: function(req) {
			const name = req.args.name, path = '/etc/nftables.d/50-kullabox-' + name + '.nft';
			if (!match(name, /^(ttl|qos)$/)) return { result: false, error: 'bad name' };
			if (!length(req.args.rules)) { unlink(path); }
			else {
				writefile('/tmp/kb-nft-test.nft', 'table inet kbtest {\n' + req.args.rules + '\n}\n');
				const t = sh('nft -c -f /tmp/kb-nft-test.nft 2>&1'); unlink('/tmp/kb-nft-test.nft');
				if (t.code != 0) return { result: false, error: t.output };
				writefile(path, req.args.rules + '\n');
			}
			sh('/etc/init.d/firewall reload >/dev/null 2>&1');
			return { result: true };
		}
	},
	nftGet: {
		args: { name: '' },
		call: function(req) { return { rules: match(req.args.name, /^(ttl|qos)$/) ? (readfile('/etc/nftables.d/50-kullabox-' + req.args.name + '.nft') || '') : '' }; }
	},
	// Terminal: runs one command line as root in cwd (30 s at most), returns its output and the new cwd
	term: {
		args: { cmd: '', cwd: '' },
		call: function(req) {
			const q = s => "'" + replace(s, "'", "'\\''") + "'";
			const cmd = req.args.cmd || '', cwd = req.args.cwd || '/root';
			if (trim(cmd) == 'help') {
				const ap = sort(filter(split(trim(sh('busybox --list').output), '\n'), x => length(x)));
				const ex = sort(filter(split(trim(sh('ls /usr/sbin /usr/bin /sbin /bin 2>/dev/null | grep -v ":$" | sort -u').output), '\n'), x => length(x) && index(ap, x) < 0));
				return { output: '', help: { busybox: ap, other: ex }, cwd: cwd };
			}
			writefile('/tmp/.kbterm.sh', `cd ${q(cwd)} 2>/dev/null || cd /root\n${cmd}\necho\necho "__KBCWD=$(pwd)"\n`);
			// BusyBox has no `timeout`: a watchdog stops the command after 30 s (its own output goes to /dev/null, so
			// the read below does not wait for it)
			// (set -m: the command and the watchdog get process groups of their own, so a stop ends the whole command)
			writefile('/tmp/.kbterm.run', 'set -m\nrm -f /tmp/.kbterm.to\nsh /tmp/.kbterm.sh </dev/null 2>&1 & P=$!\n' +
				'( sleep 30; kill -TERM -$P 2>/dev/null && touch /tmp/.kbterm.to ) >/dev/null 2>&1 </dev/null & W=$!\n' +
				'wait $P; R=$?\nkill -TERM -$W 2>/dev/null\n[ -f /tmp/.kbterm.to ] && { rm -f /tmp/.kbterm.to; exit 124; }\nexit $R\n');
			// the command's own errors are already in its output; the run script's stderr has only job-control notes
			const r = sh('sh /tmp/.kbterm.run 2>/dev/null');
			unlink('/tmp/.kbterm.sh'); unlink('/tmp/.kbterm.run');
			let out = r.output || '', nc = cwd;
			const m = match(out, /\n?__KBCWD=([^\n]*)\n?$/);
			if (m) { nc = m[1]; out = substr(out, 0, length(out) - length(m[0])); }
			if (r.code == 143 || r.code == 124) out += '\n[stopped after 30 s]';
			return { output: out, cwd: nc, code: r.code };
		}
	},
	// the LEDs: all on (their normal triggers) or all off
	ledSet: {
		args: { on: true },
		call: function(req) {
			// the choice is kept in kullabox.led.off; /etc/init.d/kb-led keeps the LEDs dark after boot and after reloads
			const on = req.args.on === true || req.args.on === 1 || req.args.on === '1' || req.args.on === 'true';
			sh(`uci -q set kullabox.led=kullabox; uci set kullabox.led.off=${on ? 0 : 1}; uci commit kullabox`);
			if (on) sh('/etc/init.d/led restart >/dev/null 2>&1');
			else sh('/etc/init.d/kb-led start >/dev/null 2>&1');
			return { result: true, off: trim(sh('uci -q get kullabox.led.off').output) == '1' };
		}
	},
	// health for the status page: CPU and Wi-Fi temperatures (°C), storage of the settings partition (KB), conntrack
	health: {
		call: function() {
			const num = p => { const v = trim(readfile(p) || ''); return v != '' ? +v : null; };
			let cpu = null;
			for (let z in split(trim(sh('ls -d /sys/class/thermal/thermal_zone* 2>/dev/null').output), '\n')) {
				const t = num(z + '/temp'); if (t != null && (cpu == null || t / 1000 > cpu)) cpu = t / 1000;
			}
			const wifi = [];
			for (let phy in split(trim(sh('ls /sys/class/ieee80211 2>/dev/null').output), '\n')) {
				if (!phy) continue;
				const f = trim(sh(`ls /sys/class/ieee80211/${phy}/hwmon*/temp1_input 2>/dev/null | head -1`).output);
				const band = phy == 'phy0' ? '2.4 GHz' : '5 GHz';
				const t = f ? num(f) : null;
				push(wifi, { band: band, temp: t != null ? t / 1000 : null });
			}
			const df = split(trim(sh("df -k /overlay 2>/dev/null | tail -1").output), /\s+/);
			return { cpu: cpu, wifi: wifi, storage: { total: +(df[1] || 0), used: +(df[2] || 0) },
				conntrack: { count: num('/proc/sys/net/netfilter/nf_conntrack_count') || 0, max: num('/proc/sys/net/netfilter/nf_conntrack_max') || 0 } };
		}
	},
	// the clock, set by hand (when there is no internet time)
	setTime: {
		args: { time: '' },
		call: function(req) {
			if (!match(req.args.time, /^\d{4}-\d\d-\d\d \d\d:\d\d(:\d\d)?$/)) return { result: false };
			return { result: sh(`date -s ${q(req.args.time)} >/dev/null 2>&1`).code == 0 };
		}
	},
	// WPS push button on every access point that has it switched on
	wps: {
		call: function() {
			let n = 0;
			for (let o in split(trim(sh("ubus list 'hostapd.*'").output), '\n')) if (o && sh(`ubus call ${o} wps_start`).code == 0) n++;
			return { result: n > 0, started: n };
		}
	},
	// online detection: the last results of /usr/libexec/kullabox-online
	online: {
		call: function() { return { log: readfile('/tmp/kullabox-online.log') || '' }; }
	},
	// OpenVPN server without a CA: self-signed certificates checked by their SHA-256 fingerprints (OpenVPN 2.6)
	ovpnServer: {
		args: { on: true, port: 1194, proto: 'udp', subnet: '10.8.0.0' },
		call: function(req) {
			const a = req.args, port = +a.port, proto = a.proto == 'tcp' ? 'tcp' : 'udp';
			if (!(port >= 1 && port <= 65535) || !match(a.subnet, /^10\.\d+\.\d+\.0$/)) return { result: false, error: 'bad port or subnet' };
			sh('mkdir -p /etc/openvpn/kb && chmod 700 /etc/openvpn/kb');
			if (!stat('/etc/openvpn/kb/server.crt'))
				sh('px5g selfsigned -newkey ec -pkeyopt ec_paramgen_curve:P-256 -keyout /etc/openvpn/kb/server.key -out /etc/openvpn/kb/server.crt -subj /CN=KullaOS-VPN -days 3650 >/dev/null 2>&1');
			writefile('/etc/openvpn/kb/settings', `${port} ${proto} ${a.subnet}\n`);
			ovpnWrite();
			sh(`uci -q set openvpn.kbserver=openvpn; uci set openvpn.kbserver.config=/etc/openvpn/kb/server.conf; uci set openvpn.kbserver.enabled=${a.on ? 1 : 0}; uci commit openvpn; /etc/init.d/openvpn restart >/dev/null 2>&1`);
			return { result: true, fingerprint: fp('/etc/openvpn/kb/server.crt') };
		}
	},
	// a client: its own certificate; the answer is its .ovpn file (the key is not kept here)
	ovpnClient: {
		args: { name: '', endpoint: '' },
		call: function(req) {
			const n = req.args.name, ep = req.args.endpoint;
			if (!match(n, /^[A-Za-z0-9_-]{1,32}$/) || !match(ep, /^[A-Za-z0-9.:-]+$/)) return { result: false, error: 'bad name or address' };
			if (!stat('/etc/openvpn/kb/server.crt')) return { result: false, error: 'server not set up' };
			const k = `/tmp/kb-${n}.key`, c = `/etc/openvpn/kb/client-${n}.crt`;
			sh(`px5g selfsigned -newkey ec -pkeyopt ec_paramgen_curve:P-256 -keyout ${k} -out ${c} -subj /CN=${n} -days 3650 >/dev/null 2>&1`);
			const set = split(trim(readfile('/etc/openvpn/kb/settings') || '1194 udp 10.8.0.0'), ' ');
			const conf = `client\ndev tun\nproto ${set[1]}\nremote ${ep} ${set[0]}\nnobind\npersist-key\npersist-tun\nremote-cert-tls server\ndata-ciphers AES-256-GCM:AES-128-GCM:CHACHA20-POLY1305\npeer-fingerprint ${fp('/etc/openvpn/kb/server.crt')}\n<cert>\n${trim(readfile(c))}\n</cert>\n<key>\n${trim(readfile(k))}\n</key>\n`;
			unlink(k); ovpnWrite(); sh('/etc/init.d/openvpn restart >/dev/null 2>&1');
			return { result: true, ovpn: conf };
		}
	},
	ovpnClients: {
		call: function() {
			const out = [];
			for (let f in split(trim(sh('ls /etc/openvpn/kb 2>/dev/null').output), '\n')) { const m = match(f, /^client-(.+)\.crt$/); if (m) push(out, m[1]); }
			const set = split(trim(readfile('/etc/openvpn/kb/settings') || '1194 udp 10.8.0.0'), ' ');
			return { clients: out, fingerprint: stat('/etc/openvpn/kb/server.crt') ? fp('/etc/openvpn/kb/server.crt') : '', port: set[0] || '1194', proto: set[1] || 'udp', subnet: set[2] || '10.8.0.0' };
		}
	},
	ovpnRemove: {
		args: { name: '' },
		call: function(req) { if (!match(req.args.name, /^[A-Za-z0-9_-]{1,32}$/)) return { result: false }; unlink(`/etc/openvpn/kb/client-${req.args.name}.crt`); ovpnWrite(); sh('/etc/init.d/openvpn restart >/dev/null 2>&1'); return { result: true }; }
	},
	// L2TP server (xl2tpd, without IPsec) with its own users
	l2tpServer: {
		args: { on: false, local: '10.9.0.1', start: '10.9.0.10', end: '10.9.0.50', users: [], keepUsers: false },
		call: function(req) {
			const a = req.args;
			for (let x in [a.local, a.start, a.end]) if (!match(x, /^(\d{1,3}\.){3}\d{1,3}$/)) return { result: false, error: 'bad address' };
			writefile('/etc/xl2tpd/xl2tpd.conf', `[global]\nport = 1701\n\n[lns default]\nip range = ${a.start}-${a.end}\nlocal ip = ${a.local}\nrequire chap = yes\nrefuse pap = yes\nrequire authentication = yes\nname = KullaOS\npppoptfile = /etc/ppp/options.xl2tpd\nlength bit = yes\n`);
			writefile('/etc/ppp/options.xl2tpd', 'ms-dns ' + a.local + '\nnoccp\nauth\nmtu 1400\nmru 1400\nproxyarp\nlcp-echo-interval 30\nlcp-echo-failure 4\n');
			const allChap = split(readfile('/etc/ppp/chap-secrets') || '', '\n');
			let keep;
			if (a.keepUsers && !length(a.users || [])) {
				keep = filter(allChap, l => l != '');
			} else {
				keep = filter(allChap, l => l != '' && !match(l, /#kb-l2tp$/));
				for (let u in (a.users || [])) {
					if (!match(u.user, /^[A-Za-z0-9_.-]{1,32}$/) || !match(u.pass, /^[^\s"#]{8,64}$/)) return { result: false, error: 'bad user or password' };
					push(keep, `${u.user} * "${u.pass}" * #kb-l2tp`);
				}
			}
			writefile('/etc/ppp/chap-secrets', join('\n', keep) + '\n');
			sh(`/etc/init.d/xl2tpd ${a.on ? 'enable' : 'disable'}; /etc/init.d/xl2tpd ${a.on ? 'restart' : 'stop'} >/dev/null 2>&1`);
			return { result: true };
		}
	},
	l2tpGet: {
		call: function() {
			const c = readfile('/etc/xl2tpd/xl2tpd.conf') || ''; const users = [];
			for (let l in split(readfile('/etc/ppp/chap-secrets') || '', '\n')) { const m = match(l, /^(\S+) \* .* #kb-l2tp$/); if (m) push(users, m[1]); }
			return { on: sh('/etc/init.d/xl2tpd enabled').code == 0 && match(c, /\[lns default\]/) != null, local: (match(c, /local ip = (\S+)/) || [])[1] || '10.9.0.1', range: (match(c, /ip range = (\S+)/) || [])[1] || '10.9.0.10-10.9.0.50', users: users };
		}
	},
	// ZeroTier: this device's address and the networks it is in
	zerotier: {
		call: function() { return { info: trim(sh('zerotier-cli info 2>&1').output), networks: trim(sh('zerotier-cli listnetworks 2>&1').output) }; }
	},
	// the system as KullaBox shows it (no OpenWrt name)
	about: {
		call: function() {
			return { version: trim(readfile('/etc/kullabox_version') || 'KullaOS'), base: trim(sh('. /etc/openwrt_release; echo "$DISTRIB_RELEASE"').output) };
		}
	}
};

return { kullabox: methods };
