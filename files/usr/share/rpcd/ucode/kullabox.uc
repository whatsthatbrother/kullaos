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
	// the system as KullaBox shows it (no OpenWrt name)
	about: {
		call: function() {
			return { version: trim(readfile('/etc/kullabox_version') || 'KullaBox'), base: trim(sh('. /etc/openwrt_release; echo "$DISTRIB_RELEASE"').output) };
		}
	}
};

return { kullabox: methods };
