// KullaBox rpcd plugin (ucode): what the UI needs beyond uci, so that no LuCI is needed on the device.
'use strict';

import { popen, readfile, writefile, stat, unlink } from 'fs';

function sh(cmd) {
	const p = popen(cmd, 'r');
	if (!p) return { code: -1, output: '' };
	const out = p.read('all');
	return { code: p.close(), output: out };
}
const q = s => "'" + replace(s, "'", "'\''") + "'";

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
	// the LEDs: all on (their normal triggers) or all off
	ledSet: {
		args: { on: true },
		call: function(req) {
			for (let d in split(trim(sh('ls /sys/class/leds').output), '\n')) {
				if (!d) continue;
				if (req.args.on) sh(`/etc/init.d/led restart >/dev/null 2>&1`);
				else { writefile(`/sys/class/leds/${d}/trigger`, 'none'); writefile(`/sys/class/leds/${d}/brightness`, '0'); }
			}
			return { result: true };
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
	// the system as KullaBox shows it (no OpenWrt name)
	about: {
		call: function() {
			return { version: trim(readfile('/etc/kullabox_version') || 'KullaBox'), base: trim(sh('. /etc/openwrt_release; echo "$DISTRIB_RELEASE"').output) };
		}
	}
};

return { kullabox: methods };
