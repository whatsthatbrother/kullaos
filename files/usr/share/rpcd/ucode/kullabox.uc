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
			const seenR = sh('nft list set bridge kb_seen seen 2>/dev/null');
			if (seenR.code != 0) sh('nft -f /etc/kb-seen.nft >/dev/null 2>&1');
			for (let l in split(seenR.output || '', ',')) {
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
				if (!match(l, /^[0-9*\/,-]+ [0-9*\/,-]+ \* \* [0-9*,-]+ ((\/sbin\/)?wifi (up|down)|(\/sbin\/)?reboot|\/usr\/libexec\/kullabox-(online|autoch|watchdog|wsch)|(\/usr\/bin\/)?etherwake -b -i br-lan [0-9a-f:]{17})$/)) return { result: false, error: 'bad line: ' + l };
				push(keep, l + ' #kb:' + name);
			}
			sh('mkdir -p /etc/crontabs');
			writefile('/etc/crontabs/root', join('\n', keep) + '\n');
			sh('/etc/init.d/cron enable; /etc/init.d/cron restart');
			return { result: true };
		}
	},
	cronRestart: {
		call: function() {
			sh('/etc/init.d/system reload >/dev/null 2>&1; /etc/init.d/cron restart >/dev/null 2>&1');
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
			const ok = sh(`date -s ${q(req.args.time)} >/dev/null 2>&1`).code == 0;
			if (ok) sh('/etc/init.d/cron restart >/dev/null 2>&1');
			return { result: ok };
		}
	},
	wschStatus: {
		call: function() {
			return {
				routerTime: trim(sh("date '+%Y-%m-%d %H:%M:%S %Z'").output),
				routerEpoch: +(trim(sh('date +%s').output)) || 0,
				cronRunning: sh('pgrep -x crond >/dev/null 2>&1').code == 0,
				wifiUp: sh('/sbin/wifi isup >/dev/null 2>&1').code == 0,
				state: trim(readfile('/tmp/kb-wsch-state') || ''),
				log: readfile('/tmp/kullabox-wsch.log') || ''
			};
		}
	},
	wschApply: {
		call: function() {
			sh('(sleep 2; /usr/libexec/kullabox-wsch) >/dev/null 2>&1 &');
			return { result: true };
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
	// Live channel busy % and noise floor per radio from active survey dump
	wifiSurvey: {
		call: function() {
			const out = {};
			for (let r in ['radio0', 'radio1']) {
				const phy = r == 'radio0' ? 'phy0' : 'phy1';
				const dev = trim(sh(`ls /sys/class/net 2>/dev/null | grep "^${phy}-" | head -1`).output);
				if (!dev) { out[r] = {}; continue; }
				const txt = sh(`iw dev ${q(dev)} survey dump 2>/dev/null`).output;
				let cur = {}, found = null;
				for (let l in split(txt, '\n')) {
					if (match(l, /^Survey data/)) { if (cur.inUse) { found = cur; break; } cur = { inUse: false }; }
					if (index(l, '(in use)') >= 0) cur.inUse = true;
					const mA = match(l, /channel active time:\s*(\d+)/); if (mA) cur.active = +mA[1];
					const mB = match(l, /channel busy time:\s*(\d+)/); if (mB) cur.busy = +mB[1];
					const mN = match(l, /noise:\s*(-?\d+)/); if (mN) cur.noise = +mN[1];
				}
				if (!found && cur.inUse) found = cur;
				out[r] = found ? {
					busyPct: found.active > 0 ? int(((found.busy || 0) * 100 / found.active) + 0.5) : null,
					noise: found.noise
				} : {};
			}
			return out;
		}
	},
	// Parsed hostapd Wi-Fi events (connect, disconnect, auth fail, roam, radar, channel change)
	wifiEvents: {
		call: function() {
			const lines = split(trim(sh('/sbin/logread -l 300 2>/dev/null').output), '\n');
			const evs = [];
			for (let i = length(lines) - 1; i >= 0; i--) {
				const l = lines[i];
				if (index(l, 'hostapd:') < 0) continue;
				let kind = null;
				if (index(l, 'AP-STA-CONNECTED') >= 0) kind = 'connected';
				else if (index(l, 'AP-STA-DISCONNECTED') >= 0) kind = 'disconnected';
				else if (index(l, 'AP-STA-POSSIBLE-PSK-MISMATCH') >= 0) kind = 'auth_fail';
				else if (index(l, 'BSS-TM-RESP') >= 0) kind = 'roam';
				else if (index(l, 'DFS-RADAR-DETECTED') >= 0) kind = 'radar';
				else if (index(l, 'AP-CSA-FINISHED') >= 0) kind = 'channel';
				if (!kind) continue;
				const tm = match(l, /^([A-Za-z]{3}\s+[A-Za-z]{3}\s+\d+\s+\d+:\d+:\d+)/);
				const mm = match(l, /([0-9a-fA-F]{2}(:[0-9a-fA-F]{2}){5})/);
				const band = index(l, 'phy0') >= 0 ? '2.4 GHz' : (index(l, 'phy1') >= 0 ? '5 GHz' : '');
				const dm = match(l, /hostapd:\s*(.+)$/);
				push(evs, { time: tm ? tm[1] : substr(l, 0, 19), band: band, mac: mm ? lc(mm[1]) : '', type: kind, msg: dm ? substr(dm[1], 0, 140) : '' });
				if (length(evs) >= 60) break;
			}
			return { events: evs };
		}
	},
	// Per-port Ethernet live counters and errors
	portStats: {
		call: function() {
			const num = p => { const v = trim(readfile(p) || ''); return v != '' ? +v : 0; };
			const ports = {};
			for (let p in ['wan', 'lan1', 'lan2', 'lan3']) {
				const base = `/sys/class/net/${p}`;
				const car = trim(readfile(`${base}/carrier`) || '');
				const ops = trim(readfile(`${base}/operstate`) || '');
				const up = car == '1' || ops == 'up';
				const sp = num(`${base}/speed`);
				ports[p] = {
					up: up,
					speed: sp > 0 ? `${sp} Mbps` : '',
					rx: num(`${base}/statistics/rx_bytes`),
					tx: num(`${base}/statistics/tx_bytes`),
					rxErr: num(`${base}/statistics/rx_errors`),
					txErr: num(`${base}/statistics/tx_errors`)
				};
			}
			return { ports: ports };
		}
	},
	// Gateway + Internet ping & jitter (non-blocking cache refreshed in background)
	uplinkPing: {
		args: { fresh: false },
		call: function(req) {
			const fresh = req.args.fresh === true || req.args.fresh === 1 || req.args.fresh === '1' || req.args.fresh === 'true';
			const upNow = int(+(split(trim(readfile('/proc/uptime') || '0 0'), /\s+/)[0]) || 0);
			const lastUp = int(+(trim(readfile('/tmp/kb-up.ts') || '0')) || 0);
			const lockUp = int(+(trim(readfile('/tmp/kb-up.lock') || '0')) || 0);
			const parsePing = out => {
				if (!trim(out || '')) return null;
				const lm = match(out, /(\d+)% packet loss/);
				const rm = match(out, /min\/avg\/max = ([0-9.]+)\/([0-9.]+)\/([0-9.]+)/);
				return {
					loss: lm ? +lm[1] : 100,
					avg: rm ? +rm[2] : null,
					jitter: rm ? ((+rm[3]) - (+rm[1])) / 2 : null
				};
			};
			const gw = trim(readfile('/tmp/kb-up-gw.ip') || '');
			const gwStats = match(gw, /^(\d+\.){3}\d+$/) ? parsePing(readfile('/tmp/kb-up-gw') || '') : null;
			const inetStats = parsePing(readfile('/tmp/kb-up-in') || '');
			let pending = false;
			if (fresh || !lastUp || (upNow - lastUp) > 30) {
				const lockAge = upNow - lockUp;
				if (!lockUp || lockAge > 10 || lockAge < 0) {
					sh(`(cut -d. -f1 /proc/uptime > /tmp/kb-up.lock; GW=$(ip route show default 2>/dev/null | awk '{print $3; exit}'); printf '%s' "$GW" > /tmp/kb-up-gw.ip; case "$GW" in *.*.*.*) /bin/ping -c 2 -W 1 -q "$GW" > /tmp/kb-up-gw.tmp 2>&1 & ;; esac; /bin/ping -c 2 -W 1 -q 1.1.1.1 > /tmp/kb-up-in.tmp 2>&1 & wait; [ -f /tmp/kb-up-gw.tmp ] && mv /tmp/kb-up-gw.tmp /tmp/kb-up-gw; [ -f /tmp/kb-up-in.tmp ] && mv /tmp/kb-up-in.tmp /tmp/kb-up-in; cut -d. -f1 /proc/uptime > /tmp/kb-up.ts; rm -f /tmp/kb-up.lock) >/dev/null 2>&1 </dev/null &`);
				}
				pending = true;
			}
			return { gw: gw, gwStats: gwStats, inetStats: inetStats, pending: pending };
		}
	},
	// Live WireGuard peer handshake and transfer telemetry
	wgStatus: {
		call: function() {
			const out = sh('wg show all dump 2>/dev/null').output;
			const peers = [];
			for (let l in split(out, '\n')) {
				const f = split(trim(l), '\t');
				if (length(f) >= 8) {
					push(peers, { iface: f[0], pub: f[1], endpoint: f[3], allowed: f[4], handshake: +f[5] || 0, rx: +f[6] || 0, tx: +f[7] || 0 });
				}
			}
			return { now: +(trim(sh('date +%s').output)) || 0, peers: peers };
		}
	},
	// Active conntrack sessions (bounded to 180 lines in kernel proc to protect router RAM)
	conntrack: {
		call: function() {
			const txt = sh('head -n 180 /proc/net/nf_conntrack 2>/dev/null').output || '';
			const items = [];
			for (let l in split(txt, '\n')) {
				if (!trim(l)) continue;
				const pf = match(l, /^\S+\s+\d+\s+(\S+)\s+/);
				const proto = pf ? pf[1] : '';
				const src = (match(l, /src=([^\s]+)/) || [])[1] || '';
				const dst = (match(l, /dst=([^\s]+)/) || [])[1] || '';
				const sport = (match(l, /sport=(\d+)/) || [])[1] || '';
				const dport = (match(l, /dport=(\d+)/) || [])[1] || '';
				const st = (match(l, /(ESTABLISHED|SYN_SENT|TIME_WAIT|CLOSE|LISTEN)/) || [])[1] || '';
				let bytes = 0;
				for (let bm in (match(l, /bytes=(\d+)/g) || [])) bytes += +bm[1];
				if (src && dst) push(items, { proto: proto, state: st, src: src, sport: sport, dst: dst, dport: dport, bytes: bytes });
				if (length(items) >= 150) break;
			}
			return { items: items };
		}
	},
	// Built-in WAN latency + 25 MB download + 4 MB upload throughput test
	speedtest: {
		call: function() {
			const pOut = sh('/bin/ping -c 4 -W 1 -q 1.1.1.1 2>&1').output;
			const lm = match(pOut, /(\d+)% packet loss/);
			const rm = match(pOut, /min\/avg\/max = ([0-9.]+)\/([0-9.]+)\/([0-9.]+)/);
			const upNow = () => +(split(readfile('/proc/uptime') || '0 0', ' ')[0]);
			const t0 = upNow();
			const dl = sh("uclient-fetch -q -T 25 -O /dev/null 'https://speed.cloudflare.com/__down?bytes=25000000' 2>&1");
			const dt = upNow() - t0;
			const ok = dl.code == 0 && dt > 0.05;
			let upMbps = null;
			if (ok) {
				sh('dd if=/dev/zero of=/tmp/kb-up.bin bs=1048576 count=4 2>/dev/null');
				const u0 = upNow();
				const ul = sh("uclient-fetch -q -T 20 --post-file=/tmp/kb-up.bin -O /dev/null 'https://speed.cloudflare.com/__up' 2>&1");
				const udt = upNow() - u0;
				unlink('/tmp/kb-up.bin');
				if (ul.code == 0 && udt > 0.05) upMbps = (4194304 * 8) / (udt * 1000000);
			}
			return {
				ok: ok,
				error: ok ? '' : (trim(dl.output) || 'download failed'),
				downMbps: ok ? (25000000 * 8) / (dt * 1000000) : null,
				upMbps: upMbps,
				elapsedSec: dt > 0 ? dt : null,
				pingAvg: rm ? +rm[2] : null,
				pingJitter: rm ? ((+rm[3]) - (+rm[1])) / 2 : null,
				loss: lm ? +lm[1] : 100
			};
		}
	},
	// Encrypted DNS (https-dns-proxy) status & control
	dohStatus: {
		call: function() {
			return {
				running: sh('pgrep -x https-dns-proxy >/dev/null 2>&1').code == 0,
				enabled: sh('/etc/init.d/https-dns-proxy enabled 2>/dev/null').code == 0
			};
		}
	},
	dohApply: {
		args: { on: false },
		call: function(req) {
			const on = req.args.on === true || req.args.on === 1 || req.args.on === '1' || req.args.on === 'true';
			sh(`/etc/init.d/https-dns-proxy ${on ? 'enable' : 'disable'} >/dev/null 2>&1`);
			sh(`/etc/init.d/https-dns-proxy ${on ? 'restart' : 'stop'} >/dev/null 2>&1`);
			sh('/etc/init.d/dnsmasq restart >/dev/null 2>&1');
			return { result: true };
		}
	},
	// Per-SSID Layer-2 bridge QoS (works in AP and Router modes)
	ssidQosGet: {
		call: function() { return { rules: readfile('/etc/kb-ssid-qos.nft') || '' }; }
	},
	ssidQosSet: {
		args: { rules: '' },
		call: function(req) {
			const rules = req.args.rules || '';
			if (!length(rules)) {
				unlink('/etc/kb-ssid-qos.nft');
				sh('/etc/init.d/kb-ssid-qos stop >/dev/null 2>&1');
				return { result: true };
			}
			if (!match(rules, /^table bridge kb_ssid_qos(\s|\{)/) || match(rules, /(^|\s)include\s|`|\$\(/))
				return { result: false, error: 'invalid bridge qos ruleset' };
			writefile('/tmp/kb-ssid-qos-test.nft', rules + '\n');
			const t = sh('nft -c -f /tmp/kb-ssid-qos-test.nft 2>&1');
			unlink('/tmp/kb-ssid-qos-test.nft');
			if (t.code != 0) return { result: false, error: t.output };
			writefile('/etc/kb-ssid-qos.nft', rules + '\n');
			sh('/etc/init.d/kb-ssid-qos start >/dev/null 2>&1');
			return { result: true };
		}
	},
	// Single-call Dashboard telemetry (Ethernet ports + live WAN/Wi-Fi/LAN traffic + core thermal/load/RAM)
	dashboardTick: {
		call: function() {
			const num = p => { const v = trim(readfile(p) || ''); return v != '' ? +v : 0; };
			const ports = {};
			for (let p in ['wan', 'lan1', 'lan2', 'lan3']) {
				const base = `/sys/class/net/${p}`;
				const car = trim(readfile(`${base}/carrier`) || '');
				const ops = trim(readfile(`${base}/operstate`) || '');
				const up = car == '1' || ops == 'up';
				const sp = num(`${base}/speed`);
				ports[p] = { up: up, speed: sp > 0 ? `${sp} Mbps` : '', rx: num(`${base}/statistics/rx_bytes`), tx: num(`${base}/statistics/tx_bytes`), rxErr: num(`${base}/statistics/rx_errors`), txErr: num(`${base}/statistics/tx_errors`) };
			}
			let wRx = 0, wTx = 0;
			for (let d in split(trim(sh("ls /sys/class/net 2>/dev/null | grep '^phy.*-ap'").output), '\n')) {
				if (!d) continue;
				wRx += num(`/sys/class/net/${d}/statistics/tx_bytes`);
				wTx += num(`/sys/class/net/${d}/statistics/rx_bytes`);
			}
			let cpu = null;
			for (let tz in ['0', '1', '2', '3']) {
				const t = trim(readfile(`/sys/class/thermal/thermal_zone${tz}/temp`) || '');
				if (t != '' && (cpu == null || (+t) / 1000 > cpu)) cpu = (+t) / 1000;
			}
			const wifiT = phy => {
				const f = trim(sh(`ls /sys/class/ieee80211/${phy}/hwmon*/temp1_input 2>/dev/null | head -1`).output);
				const v = f ? trim(readfile(f) || '') : '';
				return v != '' ? (+v) / 1000 : null;
			};
			const la = split(trim(readfile('/proc/loadavg') || '0.00'), /\s+/)[0] || '0.00';
			const upS = int(+(split(trim(readfile('/proc/uptime') || '0 0'), /\s+/)[0]) || 0);
			const mi = readfile('/proc/meminfo') || '';
			const mt = +(match(mi, /MemTotal:\s*(\d+)/) || [])[1] || 0;
			const ma = +(match(mi, /MemAvailable:\s*(\d+)/) || [])[1] || 0;
			const ramPct = mt > 0 ? int(((mt - ma) * 100 / mt) + 0.5) : 0;
			return {
				ports: ports,
				wan: { rx: num('/sys/class/net/wan/statistics/rx_bytes'), tx: num('/sys/class/net/wan/statistics/tx_bytes') },
				brlan: { rx: num('/sys/class/net/br-lan/statistics/rx_bytes'), tx: num('/sys/class/net/br-lan/statistics/tx_bytes') },
				wifi: { rx: wRx, tx: wTx },
				sys: {
					cpu: cpu, w2: wifiT('phy0'), w5: wifiT('phy1'),
					load: la, uptime: upS, ramPct: ramPct,
					ctCount: num('/proc/sys/net/netfilter/nf_conntrack_count'),
					ctMax: num('/proc/sys/net/netfilter/nf_conntrack_max')
				}
			};
		}
	},
	// 802.11v BSS Transition Management client steering with packed Neighbor Report + 15s steer-ban fallback
	steerClient: {
		args: { dev: '', mac: '' },
		call: function(req) {
			const dev = req.args.dev || '', mac = lc(req.args.mac || '');
			if (!match(dev, /^phy[01]-ap\d+$/) || !match(mac, /^([0-9a-f]{2}:){5}[0-9a-f]{2}$/))
				return { result: false, error: 'invalid device or mac' };
			const targetPhy = substr(dev, 0, 4) == 'phy0' ? 'phy1' : 'phy0';
			const suffix = substr(dev, 4);
			let tgtDev = stat(`/sys/class/net/${targetPhy}${suffix}`) ? `${targetPhy}${suffix}` : '';
			if (!tgtDev) tgtDev = trim(sh(`ls /sys/class/net 2>/dev/null | grep '^${targetPhy}-ap' | head -1`).output);
			let nr = '';
			if (tgtDev) {
				try {
					const j = json(sh(`ubus call hostapd.${tgtDev} rrm_nr_get_own 2>/dev/null`).output || '{}');
					if (j && j.value && length(j.value) >= 3 && match(j.value[2], /^[0-9a-fA-F]{26,}$/))
						nr = j.value[2];
				} catch (e) {}
			}
			const payload = nr
				? `{"addr":"${mac}","abridged":true,"disassociation_imminent":true,"disassociation_timer":20,"validity_period":100,"neighbors":["${nr}"]}`
				: `{"addr":"${mac}","abridged":true,"disassociation_imminent":true,"disassociation_timer":20,"validity_period":100}`;
			const r = sh(`ubus call hostapd.${dev} bss_transition_request '${payload}' 2>&1`);
			if (r.code == 0) return { result: true, method: 'btm', neighbor: nr != '', output: trim(r.output) };
			const fb = sh(`ubus call hostapd.${dev} del_client '{"addr":"${mac}","reason":5,"deauth":true,"ban_time":15000}' 2>&1`);
			if (fb.code == 0) return { result: true, method: 'deauth_ban', output: '802.11v unavailable; sent 15s steer ban on ' + dev };
			return { result: false, output: trim(r.output) || trim(fb.output) };
		}
	},
	// 24h Top Talkers tracked in /tmp RAM (zero flash writes)
	topTalkers: {
		call: function() {
			const now = +(trim(sh('date +%s').output)) || 0;
			const lines = split(readfile('/tmp/kb-talkers.db') || '', '\n');
			let since = +(lines[0] || 0) || now;
			const devs = {};
			if ((now - since) > 86400) since = now;
			else {
				for (let i = 1; i < length(lines); i++) {
					const f = split(trim(lines[i]), '\t');
					if (length(f) >= 6) devs[f[0]] = { band: f[1], rx: +f[2], tx: +f[3], lrx: +f[4], ltx: +f[5] };
				}
			}
			for (let obj in split(trim(sh("ls /sys/class/net 2>/dev/null | grep '^phy.*-ap'").output), '\n')) {
				if (!obj) continue;
				let res = {};
				try { res = json(sh(`ubus call hostapd.${obj} get_clients 2>/dev/null`).output || '{}') || {}; } catch (e) { res = {}; }
				const cls = res.clients || {};
				for (let mac in cls) {
					const m = lc(mac), c = cls[mac], b = c.bytes || {};
					const crx = +(b.tx || 0), ctx = +(b.rx || 0);
					const prev = devs[m] || { band: '', rx: 0, tx: 0, lrx: 0, ltx: 0 };
					const drx = crx >= prev.lrx ? crx - prev.lrx : crx;
					const dtx = ctx >= prev.ltx ? ctx - prev.ltx : ctx;
					devs[m] = { band: substr(obj, 0, 4) == 'phy0' ? '2.4 GHz' : '5 GHz', rx: prev.rx + drx, tx: prev.tx + dtx, lrx: crx, ltx: ctx };
				}
			}
			const saveLines = ['' + since];
			const list = [];
			for (let m in devs) {
				const x = devs[m];
				push(saveLines, `${m}\t${x.band}\t${x.rx}\t${x.tx}\t${x.lrx}\t${x.ltx}`);
				push(list, { mac: m, band: x.band, rx: x.rx, tx: x.tx, total: x.rx + x.tx });
			}
			writefile('/tmp/kb-talkers.db', join('\n', saveLines) + '\n');
			const sorted = sort(list, (a, b) => b.total - a.total);
			const top = [];
			for (let i = 0; i < length(sorted) && i < 10; i++) push(top, sorted[i]);
			return { since: since, items: top };
		}
	},
	topTalkersReset: {
		call: function() { unlink('/tmp/kb-talkers.db'); return { result: true }; }
	},
	// MediaTek WED hardware Wi-Fi acceleration & bridger status/control
	hwAccelGet: {
		call: function() {
			const wedParam = trim(readfile('/sys/module/mt7915e/parameters/wed_enable') || 'N');
			const mc = readfile('/etc/modules.conf') || '';
			return {
				wedActive: wedParam == 'Y' || wedParam == '1',
				wedConfigured: index(mc, 'options mt7915e wed_enable=Y') >= 0,
				bridgerEnabled: sh('/etc/init.d/bridger enabled 2>/dev/null').code == 0,
				bridgerRunning: sh('pgrep -x bridger >/dev/null 2>&1').code == 0
			};
		}
	},
	hwAccelSet: {
		args: { wed: false, bridger: false },
		call: function(req) {
			const wed = req.args.wed === true || req.args.wed === 1 || req.args.wed === '1';
			const br = req.args.bridger === true || req.args.bridger === 1 || req.args.bridger === '1';
			const mc = split(readfile('/etc/modules.conf') || '', '\n');
			const keep = filter(mc, l => trim(l) != '' && index(l, 'mt7915e wed_enable') < 0);
			if (wed) push(keep, 'options mt7915e wed_enable=Y');
			writefile('/etc/modules.conf', join('\n', keep) + '\n');
			sh(`/etc/init.d/bridger ${br ? 'enable' : 'disable'} >/dev/null 2>&1`);
			sh(`/etc/init.d/bridger ${br ? 'restart' : 'stop'} >/dev/null 2>&1`);
			const wedParam = trim(readfile('/sys/module/mt7915e/parameters/wed_enable') || 'N');
			const curWed = wedParam == 'Y' || wedParam == '1';
			return { result: true, rebootRequired: curWed != wed };
		}
	},
	// SQM CAKE service reload
	sqmApply: {
		args: { on: false },
		call: function(req) {
			const on = req.args.on === true || req.args.on === 1 || req.args.on === '1';
			sh(`/etc/init.d/sqm ${on ? 'enable' : 'disable'} >/dev/null 2>&1`);
			sh(`/etc/init.d/sqm ${on ? 'restart' : 'stop'} >/dev/null 2>&1`);
			return { result: true };
		}
	},
	// AP/Router uplink watchdog log
	watchdogLog: {
		call: function() { return { log: readfile('/tmp/kullabox-watchdog.log') || '' }; }
	},
	// the system as KullaBox shows it (no OpenWrt name)
	about: {
		call: function() {
			return { version: trim(readfile('/etc/kullabox_version') || 'KullaOS'), base: trim(sh('. /etc/openwrt_release; echo "$DISTRIB_RELEASE"').output) };
		}
	}
};

return { kullabox: methods };
