"""A stand-in for OpenWrt's uhttpd + rpcd on this PC, to try the KullaBox UI without the device.

It serves www/ and answers /ubus JSON-RPC: session login, uci (get/set/add/delete/changes/apply/confirm with
staged changes, as rpcd keeps them), system board/info, network.interface dump, network.device status,
iwinfo devices/scan, luci-rpc, luci setPassword and file exec (canned output). The configs start as OpenWrt
25.12's defaults for the Cudy WR3000 v1. Nothing leaves this PC.

    python tools/mockubus.py [port]        (password of root: "admin")
"""
import copy, http.server, json, os, sys, time, uuid

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "www", "kullabox")
CONF = {
    "network": {
        "loopback": {".type": "interface", "device": "lo", "proto": "static", "ipaddr": "127.0.0.1", "netmask": "255.0.0.0"},
        "globals": {".type": "globals", "ula_prefix": "fd12:3456:789a::/48"},
        "cfg030f15": {".type": "device", "name": "br-lan", "type": "bridge", "ports": ["lan1", "lan2", "lan3"]},
        "lan": {".type": "interface", "device": "br-lan", "proto": "static", "ipaddr": ["192.168.1.1/24"], "ip6assign": "60"},
        "wan": {".type": "interface", "device": "wan", "proto": "dhcp"},
        "wan6": {".type": "interface", "device": "wan", "proto": "dhcpv6"},
    },
    "wireless": {
        "radio0": {".type": "wifi-device", "type": "mac80211", "path": "platform/soc/18000000.wifi", "band": "2g", "channel": "1", "htmode": "HE20", "disabled": "0", "country": "XK"},
        "default_radio0": {".type": "wifi-iface", "device": "radio0", "network": "lan", "mode": "ap", "ssid": "OpenWrt", "encryption": "none", "disabled": "1"},
        "radio1": {".type": "wifi-device", "type": "mac80211", "path": "platform/soc/18000000.wifi+1", "band": "5g", "channel": "36", "htmode": "HE80", "disabled": "0", "country": "XK"},
        "default_radio1": {".type": "wifi-iface", "device": "radio1", "network": "lan", "mode": "ap", "ssid": "OpenWrt", "encryption": "none"},
    },
    "dhcp": {
        "cfg01411c": {".type": "dnsmasq", "domainneeded": "1", "localise_queries": "1", "rebind_protection": "1", "local": "/lan/", "domain": "lan"},
        "lan": {".type": "dhcp", "interface": "lan", "start": "100", "limit": "150", "leasetime": "12h"},
        "wan": {".type": "dhcp", "interface": "wan", "ignore": "1"},
    },
    "firewall": {
        "cfg01e63d": {".type": "defaults", "input": "REJECT", "output": "ACCEPT", "forward": "REJECT", "synflood_protect": "1"},
        "cfg02dc81": {".type": "zone", "name": "lan", "network": ["lan"], "input": "ACCEPT", "output": "ACCEPT", "forward": "ACCEPT"},
        "cfg03dc81": {".type": "zone", "name": "wan", "network": ["wan", "wan6"], "input": "REJECT", "output": "ACCEPT", "forward": "REJECT", "masq": "1", "mtu_fix": "1"},
        "cfg04ad58": {".type": "forwarding", "src": "lan", "dest": "wan"},
    },
    "system": {
        "cfg01e48a": {".type": "system", "hostname": "OpenWrt", "timezone": "UTC", "zonename": "UTC", "ttylogin": "0", "log_size": "128"},
        "ntp": {".type": "timeserver", "enabled": "1", "enable_server": "0", "server": ["0.openwrt.pool.ntp.org", "1.openwrt.pool.ntp.org"]},
    },
    "upnpd": {"config": {".type": "upnpd", "enabled": "0", "download": "1024", "upload": "512"}},
    "ddns": {"myddns_ipv4": {".type": "service", "enabled": "0", "service_name": "no-ip.com", "lookup_host": "", "check_interval": "10"}},
    "etherwake": {"setup": {".type": "etherwake", "pathes": "/usr/bin/etherwake"}},
    "uhttpd": {"main": {".type": "uhttpd", "listen_http": ["0.0.0.0:80"], "listen_https": ["0.0.0.0:443"], "redirect_https": "0"}},
    "https-dns-proxy": {"doh1": {".type": "https-dns-proxy", "resolver_url": "https://cloudflare-dns.com/dns-query", "bootstrap_dns": "1.1.1.1,1.0.0.1", "listen_port": "5053"}},
    "kullabox": {"main": {".type": "kullabox", "mode": "router"}},
    "sqm": {"cfg01sqm": {".type": "queue", "enabled": "0", "interface": "wan", "download": "90000", "upload": "45000", "qdisc": "cake", "script": "piece_of_cake.qos", "linklayer": "ethernet", "overhead": "44"}},
    "openvpn": {},
}
SESS = {}
OVPN = []
CRON = {}
NFT = {}
STAGED = {}   # config -> [ops]; applied on uci.apply
LOG = []


def indexed(conf):
    out = {}
    for i, (name, s) in enumerate(conf.items()):
        v = dict(s); v[".name"] = name; v[".index"] = i; v[".anonymous"] = name.startswith("cfg")
        out[name] = v
    return out


def view(config):
    """The config with staged changes on top (as uci get shows them in the session)."""
    c = copy.deepcopy(CONF.get(config, {}))
    for op in STAGED.get(config, []):
        kind = op[0]
        if kind == "set":
            _, sec, vals = op
            c.setdefault(sec, {".type": "?"}).update(vals)
        elif kind == "add":
            _, sec, typ, vals = op
            c[sec] = dict(vals, **{".type": typ})
        elif kind == "del":
            _, sec, opt = op
            if opt:
                c.get(sec, {}).pop(opt, None)
            else:
                c.pop(sec, None)
    return c


def uci(method, p):
    cfg = p.get("config")
    if method == "configs":
        return {"configs": list(CONF)}
    if method in ("get", "state"):
        c = view(cfg)
        if cfg not in CONF and cfg not in STAGED:
            return 4
        if p.get("section"):
            s = indexed(c).get(p["section"])
            if s is None:
                return 4
            return {"value": s.get(p["option"])} if p.get("option") else {"values": s}
        return {"values": indexed(c)}
    if method == "set":
        STAGED.setdefault(cfg, []).append(("set", p["section"], p.get("values", {})))
        return {}
    if method == "add":
        name = p.get("name") or "cfg" + uuid.uuid4().hex[:6]
        STAGED.setdefault(cfg, []).append(("add", name, p["type"], p.get("values", {})))
        return {"section": name}
    if method == "delete":
        STAGED.setdefault(cfg, []).append(("del", p["section"], p.get("option")))
        return {}
    if method == "changes":
        return {"changes": {k: [list(map(str, o[:2])) for o in v] for k, v in STAGED.items() if v}}
    if method in ("apply", "commit"):
        for k in list(STAGED):
            CONF[k] = view(k)
        LOG.append("apply rollback=%s: %s" % (p.get("rollback"), ", ".join(STAGED)))
        STAGED.clear()
        return {}
    if method in ("confirm", "rollback", "revert"):
        return {}
    return 3


def call(sid, obj, method, p):
    if obj == "session" and method == "login":
        if p.get("username") == "root" and p.get("password") == "admin":
            s = uuid.uuid4().hex; SESS[s] = time.time()
            return [0, {"ubus_rpc_session": s, "timeout": 300}]
        return [6]
    if sid not in SESS:
        return [6]
    if obj == "session" and method == "destroy":
        SESS.pop(sid, None); return [0]
    if obj == "uci":
        r = uci(method, p)
        return [r] if isinstance(r, int) else [0, r]
    if obj == "system" and method == "board":
        return [0, {"model": "Cudy WR3000 v1", "board_name": "cudy,wr3000-v1", "kernel": "6.12.122", "hostname": "OpenWrt",
                    "release": {"distribution": "OpenWrt", "version": "25.12.7", "description": "OpenWrt 25.12.7"}}]
    if obj == "system" and method == "info":
        return [0, {"uptime": 273600, "load": [12000, 9000, 8000], "memory": {"total": 249937920, "available": 172000000}}]
    if obj == "system" and method == "reboot":
        return [0]
    if obj == "network.interface" and method == "dump":
        lan = view("network")["lan"]; ip = lan.get("ipaddr", "192.168.1.1"); ip = (ip[0] if isinstance(ip, list) else ip).split("/")[0]
        return [0, {"interface": [
            {"interface": "lan", "up": True, "proto": lan.get("proto"), "ipv4-address": [{"address": ip, "mask": 24}], "route": []},
            {"interface": "wan", "up": True, "proto": view("network")["wan"].get("proto"), "ipv4-address": [{"address": "192.168.0.10", "mask": 24}],
             "route": [{"target": "0.0.0.0", "mask": 0, "nexthop": "192.168.0.1"}], "dns-server": ["192.168.0.1"]}]}]
    if obj == "network.device" and method == "status":
        dt = max(1, int(time.time() * 2))
        rx_live = 123456789 + dt * 420000
        tx_live = 2345678 + dt * 110000
        if not p.get("name"):
            return [0, {n: {"carrier": n in ("wan", "lan1"), "speed": "1000F" if n in ("wan", "lan1") else "-1F", "statistics": {"rx_bytes": rx_live, "tx_bytes": tx_live}} for n in ("wan", "lan1", "lan2", "lan3", "br-lan")}]
        up = p.get("name") in ("wan", "lan1", "br-lan", "phy0-ap0", "phy1-ap0")
        return [0, {"carrier": up, "speed": "1000F" if up else "-1F", "statistics": {"rx_bytes": rx_live, "tx_bytes": tx_live}}]
    if obj == "iwinfo" and method == "devices":
        return [0, {"devices": ["phy0-ap0", "phy1-ap0"]}]
    if obj == "iwinfo" and method == "assoclist":
        if "phy1" in p.get("device", ""):
            return [0, {"results": [{"mac": "AA:BB:CC:00:00:01", "signal": -52, "connected_time": 5400, "tx_rate": 864000, "rx_rate": 576000}]}]
        return [0, {"results": [{"mac": "AA:BB:CC:00:00:02", "signal": -61, "connected_time": 600, "tx_rate": 144000, "rx_rate": 72000}]}]
    if obj.startswith("hostapd.") and method == "get_clients":
        if obj.endswith("phy1-ap0"):
            return [0, {"clients": {"AA:BB:CC:00:00:01": {"signal": -52, "he": True, "rate": {"rx": 576000, "tx": 864000}, "bytes": {"rx": 52428800, "tx": 1073741824}, "connected_time": 5400}}}]
        return [0, {"clients": {"AA:BB:CC:00:00:02": {"signal": -61, "ht": True, "vht": True, "rate": {"rx": 72000, "tx": 144000}, "bytes": {"rx": 1048576, "tx": 9437184}, "connected_time": 600}}}]
    if obj.startswith("hostapd.") and method == "del_client":
        return [0]
    if obj == "iwinfo" and method == "info":
        wl = view("wireless")
        is5 = "phy1" in p.get("device", "")
        ifobj = wl.get("default_radio1" if is5 else "default_radio0", {})
        rad = wl.get("radio1" if is5 else "radio0", {})
        return [0, {"ssid": ifobj.get("ssid", ""), "channel": int(rad.get("channel") or (36 if is5 else 1)) if str(rad.get("channel", "")).isdigit() else (36 if is5 else 1), "frequency": 5180 if is5 else 2412, "txpower": 23 if is5 else 20, "noise": -92 if is5 else -95, "htmode": rad.get("htmode", "HE80" if is5 else "HE20")}]
    if obj == "iwinfo" and method == "scan":
        if "phy0" in p.get("device", ""):
            return [0, {"results": [
                {"ssid": "Neighbor-24", "bssid": "C8:3A:35:00:00:7A", "channel": 1, "signal": -56, "encryption": {"enabled": True, "wpa": [2], "authentication": ["psk"]}},
                {"ssid": "Shop-WiFi", "bssid": "A4:2B:B0:00:00:12", "channel": 6, "signal": -71, "encryption": {"enabled": True, "wpa": [2], "authentication": ["psk"]}},
                {"ssid": "CafeNet", "bssid": "F0:9F:C2:00:00:03", "channel": 1, "signal": -64, "encryption": {"enabled": True, "wpa": [2], "authentication": ["psk"]}}]}]
        return [0, {"results": [
            {"ssid": "Fqinji-5G", "bssid": "C8:3A:35:00:00:7E", "channel": 44, "signal": -77, "encryption": {"enabled": True, "wpa": [2], "authentication": ["psk"]}},
            {"ssid": "OfruesiWiFi", "bssid": "A4:2B:B0:00:00:11", "channel": 36, "signal": -58, "encryption": {"enabled": True, "wpa": [2, 3], "authentication": ["psk", "sae"]}},
            {"ssid": "Kafe", "bssid": "F0:9F:C2:00:00:02", "channel": 149, "signal": -82, "encryption": {"enabled": False}}]}]
    if obj == "luci-rpc" and method == "getHostHints":
        return [0, {"AA:BB:CC:00:00:01": {"ipaddrs": ["192.168.1.100"], "name": "device-1"}, "AA:BB:CC:00:00:02": {"ipaddrs": ["192.168.1.101"]}}]
    if obj == "kullabox":
        if method == "about":
            return [0, {"version": "KullaOS 2.6", "base": "25.12.7"}]
        if method == "hosts":
            return [0, {"hosts": {"aa:bb:cc:00:00:01": {"ip": "192.168.1.100", "name": "device-1"}, "aa:bb:cc:00:00:02": {"ip": "192.168.1.101", "name": ""}}}]
        if method == "setPassword":
            return [0, {"result": 8 <= len(p.get("password", "")) <= 64}]
        if method == "firmwareCheck":
            return [0, {"valid": True, "size": 12845334, "output": ""}]
        if method == "term":
            c = (p.get("cmd") or "").strip()
            if c == "help":
                return [0, {"output": "", "cwd": "/root", "help": {"busybox": ["ash", "cat", "df", "free", "ifconfig", "ip", "logread", "ls", "ping", "ps", "reboot", "top", "uptime"], "other": ["fw4", "iwinfo", "nft", "opkg", "uci", "ubus", "wifi"]}}]
            return [0, {"output": "(simulation) $ " + c + "\nroot  0.12 0.08 0.05", "cwd": "/tmp" if c.startswith("cd") else (p.get("cwd") or "/root"), "code": 0}]
        if method == "forget":
            return [0, {"result": True, "removed": 1}]
        if method == "seenDiag":
            return [0, {"load": "already loaded", "entries": 0}]
        if method == "health":
            return [0, {"cpu": 52.3, "wifi": [{"band": "2.4 GHz", "temp": 47.0}, {"band": "5 GHz", "temp": 58.0}], "storage": {"total": 81920, "used": 2310}, "conntrack": {"count": 214, "max": 15360}}]
        if method == "changelog":
            return [0, {"releases": [{"name": "KullaOS 2.6", "date": "2026-12-24", "notes": "KullaOS 2.6 — Upgraded to Linux 6.12.122 kernel and updated system base, keeping instant Wi-Fi Clients loading, flicker-free navigation, Dual OLED HUD, and MediaTek WED offload."}]}]
        if method == "updateCheck":
            return [0, {"current": "KullaOS 2.6", "latest": "KullaOS 2.6", "notes": "All systems nominal"}]
        if method == "updateDiag":
            return [0, {"api.github.com": "ok", "example.com": "ok", "http 1.1.1.1": "ok"}]
        if method == "updateDownload":
            return [0, {"valid": True, "size": 12845334, "version": "KullaBox 1.7"}]
        if method in ("upgrade", "restore"):
            return [0, {"result": True}]
        if method == "cronGet":
            return [0, {"jobs": CRON}]
        if method == "cronSet":
            CRON.pop(p["name"], None)
            if p.get("lines"):
                CRON[p["name"]] = " / ".join(p["lines"])
            return [0, {"result": True}]
        if method == "nftSet":
            NFT[p["name"]] = p.get("rules", ""); return [0, {"result": True}]
        if method == "nftGet":
            return [0, {"rules": NFT.get(p.get("name"), "")}]
        if method == "ovpnClients":
            return [0, {"clients": OVPN, "fingerprint": "AA:BB", "port": "1194", "proto": "udp", "subnet": "10.8.0.0"}]
        if method == "ovpnClient":
            OVPN.append(p["name"]); return [0, {"result": True, "ovpn": "client remote %s 1194" % p["endpoint"]}]
        if method == "ovpnRemove":
            OVPN.remove(p["name"]) if p["name"] in OVPN else None; return [0, {"result": True}]
        if method == "l2tpGet":
            return [0, {"on": False, "local": "10.9.0.1", "range": "10.9.0.10-10.9.0.50", "users": []}]
        if method == "zerotier":
            return [0, {"info": "200 info 1a2b3c4d5e 1.14.2 ONLINE", "networks": ""}]
        if method in ("ovpnServer", "l2tpServer"):
            return [0, {"result": True}]
        if method in ("ledSet", "setTime", "wps"):
            return [0, {"result": True}]
        if method == "online":
            return [0, {"log": "2026-11-29 17:00 online 1.1.1.1"}]
        if method == "wifiSurvey":
            return [0, {"radio0": {"busyPct": 34, "noise": -91}, "radio1": {"busyPct": 12, "noise": -95}}]
        if method == "wifiEvents":
            return [0, {"events": [
                {"time": "Fri Dec 04 22:55:10", "band": "5 GHz", "mac": "aa:bb:cc:00:00:01", "type": "connected", "msg": "phy1-ap0: AP-STA-CONNECTED aa:bb:cc:00:00:01"},
                {"time": "Fri Dec 04 22:51:03", "band": "2.4 GHz", "mac": "aa:bb:cc:00:00:02", "type": "roam", "msg": "phy0-ap0: BSS-TM-RESP aa:bb:cc:00:00:02 status_code=0"},
                {"time": "Fri Dec 04 22:48:21", "band": "5 GHz", "mac": "aa:bb:cc:00:00:09", "type": "auth_fail", "msg": "phy1-ap0: AP-STA-POSSIBLE-PSK-MISMATCH aa:bb:cc:00:00:09"}
            ]}]
        if method == "portStats":
            t = int(time.time())
            return [0, {"ports": {
                "wan": {"up": True, "speed": "1000 Mbps", "rx": t * 250000, "tx": t * 80000, "rxErr": 0, "txErr": 0},
                "lan1": {"up": True, "speed": "1000 Mbps", "rx": t * 120000, "tx": t * 310000, "rxErr": 0, "txErr": 0},
                "lan2": {"up": False, "speed": "", "rx": 0, "tx": 0, "rxErr": 0, "txErr": 0},
                "lan3": {"up": False, "speed": "", "rx": 0, "tx": 0, "rxErr": 0, "txErr": 0}
            }}]
        if method == "uplinkPing":
            return [0, {"gw": "192.168.88.1", "gwStats": {"loss": 0, "avg": 0.4, "jitter": 0.1}, "inetStats": {"loss": 0, "avg": 11.8, "jitter": 0.6}, "pending": False}]
        if method == "wgStatus":
            return [0, {"now": int(time.time()), "peers": []}]
        if method == "conntrack":
            return [0, {"items": [
                {"proto": "tcp", "state": "ESTABLISHED", "src": "192.168.1.100", "sport": "54321", "dst": "1.1.1.1", "dport": "443", "bytes": 4259840},
                {"proto": "udp", "state": "", "src": "192.168.1.101", "sport": "49152", "dst": "8.8.8.8", "dport": "53", "bytes": 18432}
            ]}]
        if method == "speedtest":
            return [0, {"ok": True, "downMbps": 486.4, "upMbps": 245.8, "elapsedSec": 0.6, "pingAvg": 11.4, "pingJitter": 0.5, "loss": 0}]
        if method == "dohStatus":
            return [0, {"running": NFT.get("doh", False), "enabled": NFT.get("doh", False)}]
        if method == "dohApply":
            NFT["doh"] = bool(p.get("on")); return [0, {"result": True}]
        if method == "ssidQosGet":
            return [0, {"rules": NFT.get("ssid_qos", "")}]
        if method == "ssidQosSet":
            NFT["ssid_qos"] = p.get("rules", ""); return [0, {"result": True}]
        if method == "dashboardTick":
            t = int(time.time())
            return [0, {
                "ports": {
                    "wan": {"up": True, "speed": "1000 Mbps", "rx": t * 280000, "tx": t * 90000, "rxErr": 0, "txErr": 0},
                    "lan1": {"up": True, "speed": "1000 Mbps", "rx": t * 140000, "tx": t * 320000, "rxErr": 0, "txErr": 0},
                    "lan2": {"up": False, "speed": "", "rx": 0, "tx": 0, "rxErr": 0, "txErr": 0},
                    "lan3": {"up": False, "speed": "", "rx": 0, "tx": 0, "rxErr": 0, "txErr": 0}
                },
                "wan": {"rx": t * 280000, "tx": t * 90000},
                "brlan": {"rx": t * 190000, "tx": t * 110000},
                "wifi": {"rx": t * 240000, "tx": t * 70000},
                "sys": {"cpu": 52.3, "w2": 47.0, "w5": 58.0, "load": "0.18", "uptime": 223680, "ramPct": 24, "ctCount": 214, "ctMax": 32768}
            }]
        if method == "steerClient":
            return [0, {"result": True, "output": ""}]
        if method == "topTalkers":
            return [0, {"since": int(time.time()) - 3600, "items": [
                {"mac": "aa:bb:cc:00:00:01", "band": "5 GHz", "rx": 1073741824, "tx": 52428800, "total": 1126170624},
                {"mac": "aa:bb:cc:00:00:02", "band": "2.4 GHz", "rx": 9437184, "tx": 1048576, "total": 10485760}
            ]}]
        if method == "topTalkersReset":
            return [0, {"result": True}]
        if method == "hwAccelGet":
            return [0, {"wedActive": NFT.get("wed", False), "wedConfigured": NFT.get("wed", False), "bridgerEnabled": NFT.get("bridger", False), "bridgerRunning": NFT.get("bridger", False)}]
        if method == "hwAccelSet":
            NFT["wed"] = bool(p.get("wed")); NFT["bridger"] = bool(p.get("bridger"))
            return [0, {"result": True, "rebootRequired": bool(p.get("wed"))}]
        if method == "sqmApply":
            return [0, {"result": True}]
        if method == "watchdogLog":
            return [0, {"log": "2026-12-05 01:30 recovered: 192.168.88.1 reachable"}]
        if method == "wschStatus":
            return [0, {"routerTime": time.strftime("%Y-%m-%d %H:%M:%S CET"), "routerEpoch": int(time.time()), "cronRunning": True, "wifiUp": True, "state": "on", "log": "2026-12-14 06:00 wifi ON (00:00-06:00)"}]
        if method in ("wschApply", "cronRestart"):
            return [0, {"result": True}]
    if obj == "file" and method == "exec":
        cmd = p.get("command"); a = p.get("params", [])
        out = {"/bin/ping": "PING %s: 56 data bytes\n64 bytes from %s: seq=0 ttl=117 time=8.1 ms\n\n--- ping statistics ---\n4 packets transmitted, 4 packets received, 0%% packet loss" % tuple((a[-1:] or ["?"]) * 2),
               "/sbin/logread": "Sun Nov 29 12:00:00 2026 daemon.info hostapd: phy1-ap0: AP-ENABLED\n"}.get(cmd, "ok (simulim)")
        return [0, {"code": 0, "stdout": out}]
    return [3]


class H(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *a, **k):
        super().__init__(*a, directory=ROOT, **k)

    def do_POST(self):
        if self.path == "/cgi-bin/cgi-upload":
            n = int(self.headers.get("Content-Length", 0))
            _ = self.rfile.read(n)
            b = json.dumps({"size": n}).encode()
            self.send_response(200); self.send_header("Content-Type", "application/json"); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b); return
        if self.path != "/ubus":
            self.send_error(404); return
        req = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
        if req.get("method") == "list":
            res = {"jsonrpc": "2.0", "id": req.get("id"), "result": {"hostapd.phy0-ap0": {}, "hostapd.phy1-ap0": {}}}
        else:
            sid, obj, method, params = req["params"]
            res = {"jsonrpc": "2.0", "id": req.get("id"), "result": call(sid, obj, method, params or {})}
        b = json.dumps(res).encode()
        self.send_response(200); self.send_header("Content-Type", "application/json"); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)

    def do_GET(self):
        if self.path == "/__state":
            b = json.dumps({"conf": CONF, "log": LOG, "cron": CRON, "nft": NFT}, indent=1).encode()
            self.send_response(200); self.send_header("Content-Type", "application/json"); self.end_headers(); self.wfile.write(b); return
        if self.path == "/kullabox" or self.path.startswith("/kullabox/"):
            self.send_response(302); self.send_header("Location", "/"); self.end_headers(); return
        return super().do_GET()

    def log_message(self, *a):
        pass


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 18300
    print("KullaBox simulation on http://127.0.0.1:%d/  (root / admin)" % port, flush=True)
    http.server.ThreadingHTTPServer(("127.0.0.1", port), H).serve_forever()
