//! Talks to the router the same way its web page does: JSON-RPC to /ubus (rpcd sessions), over HTTPS.
//!
//! The router makes its own certificate, so no CA can vouch for it. KullaBox remembers each router's certificate
//! (SHA-256) the first time it connects and refuses the connection if it ever changes ("trust on first use", as SSH
//! does). The list is kept in %APPDATA%\KullaBox\known-routers.txt. Plain HTTP is used only for an address given
//! as http://...
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const NULL_SID: &str = "00000000000000000000000000000000";

#[derive(Debug)]
struct Tofu { seen: Mutex<Option<String>>, provider: Arc<rustls::crypto::CryptoProvider> }

impl ServerCertVerifier for Tofu {
    fn verify_server_cert(&self, end: &CertificateDer<'_>, _i: &[CertificateDer<'_>], _n: &ServerName<'_>, _o: &[u8], _t: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
        let fp: Vec<String> = Sha256::digest(end.as_ref()).iter().map(|b| format!("{b:02X}")).collect();
        *self.seen.lock().unwrap() = Some(fp.join(":"));
        Ok(ServerCertVerified::assertion()) // checked against the remembered fingerprint right after the handshake
    }
    fn verify_tls12_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(m, c, d, &self.provider.signature_verification_algorithms)
    }
    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(m, c, d, &self.provider.signature_verification_algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> { self.provider.signature_verification_algorithms.supported_schemes() }
}

pub fn data_dir() -> std::path::PathBuf {
    let base = std::env::var("APPDATA").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    let d = base.join("KullaBox");
    let _ = std::fs::create_dir_all(&d);
    d
}
fn known_file() -> std::path::PathBuf { data_dir().join("known-routers.txt") }
fn known(addr: &str) -> Option<String> {
    std::fs::read_to_string(known_file()).ok()?.lines().find_map(|l| l.strip_prefix(&format!("{addr} ")).map(str::to_string))
}
fn remember(addr: &str, fp: &str) {
    let mut t: String = std::fs::read_to_string(known_file()).unwrap_or_default().lines().filter(|l| !l.starts_with(&format!("{addr} "))).map(|l| format!("{l}\n")).collect();
    t += &format!("{addr} {fp}\n");
    let _ = std::fs::write(known_file(), t);
}
/// Forget a router's certificate (after a reset the router makes a new one).
pub fn forget(addr: &str) {
    let t: String = std::fs::read_to_string(known_file()).unwrap_or_default().lines().filter(|l| !l.starts_with(&format!("{addr} "))).map(|l| format!("{l}\n")).collect();
    let _ = std::fs::write(known_file(), t);
}

pub struct Client { pub addr: String, plain: bool, pub sid: String, pub user: String, pass: String, cfg: Arc<rustls::ClientConfig>, tofu: Arc<Tofu> }

impl Client {
    pub fn new(addr: &str) -> Client {
        let provider = Arc::new(rustls_rustcrypto::provider());
        let tofu = Arc::new(Tofu { seen: Mutex::new(None), provider: provider.clone() });
        let mut cfg = rustls::ClientConfig::builder_with_provider(provider).with_safe_default_protocol_versions().expect("TLS versions")
            .dangerous().with_custom_certificate_verifier(tofu.clone()).with_no_client_auth();
        cfg.resumption = rustls::client::Resumption::disabled(); // every connection must show the certificate
        let a = addr.trim();
        let plain = a.starts_with("http://");
        let addr = a.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/').to_string();
        Client { addr, plain, sid: NULL_SID.into(), user: String::new(), pass: String::new(), cfg: Arc::new(cfg), tofu }
    }

    fn post(&self, body: &str) -> Result<Value, String> {
        let (code, b) = self.http("/ubus", "application/json", body.as_bytes())?;
        if !(200..300).contains(&code) { return Err(format!("HTTP {code}")); }
        serde_json::from_slice(&b).map_err(|e| format!("bad answer: {e}"))
    }

    /// files to and from the router through cgi-io (backup download, file upload), with this session's rights
    pub fn cgi(&self, path: &str, ctype: &str, body: &[u8]) -> Result<Vec<u8>, String> {
        let (code, b) = self.http(path, ctype, body)?;
        if !(200..300).contains(&code) { return Err(format!("HTTP {code}")); }
        Ok(b)
    }

    /// one HTTP POST: (status, body)
    fn http(&self, path: &str, ctype: &str, body: &[u8]) -> Result<(u16, Vec<u8>), String> {
        let port = if self.plain { 80 } else { 443 };
        let host_port = if self.addr.contains(':') { self.addr.clone() } else { format!("{}:{port}", self.addr) };
        let host = host_port.rsplit_once(':').map(|x| x.0).unwrap_or(&host_port).to_string();
        let sa = host_port.to_socket_addrs().map_err(|e| format!("{}: {e}", self.addr))?.next().ok_or("no address")?;
        let tcp = TcpStream::connect_timeout(&sa, Duration::from_secs(5)).map_err(|e| format!("cannot connect to {}: {e}", self.addr))?;
        tcp.set_read_timeout(Some(Duration::from_secs(60))).ok();
        let mut req = format!("POST {path} HTTP/1.1\r\nHost: {host}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes();
        req.extend_from_slice(body);
        let mut resp = Vec::new();
        if self.plain {
            let mut s = tcp;
            s.write_all(&req).map_err(|e| format!("send: {e}"))?;
            let _ = s.read_to_end(&mut resp);
        } else {
            let name = ServerName::try_from(host.clone()).map_err(|_| format!("bad address {host}"))?;
            let conn = rustls::ClientConnection::new(self.cfg.clone(), name).map_err(|e| e.to_string())?;
            let mut tls = rustls::StreamOwned::new(conn, tcp);
            *self.tofu.seen.lock().unwrap() = None;
            while tls.conn.is_handshaking() { tls.conn.complete_io(&mut tls.sock).map_err(|e| format!("TLS with {}: {e}", self.addr))?; }
            let fp = self.tofu.seen.lock().unwrap().clone().ok_or("the router sent no certificate")?;
            match known(&self.addr) {
                Some(k) if k != fp => return Err(format!("CERT: The certificate of {} has changed. If the router was reset or reinstalled, press \"Forget certificate\" and connect again; otherwise someone may be in between.", self.addr)),
                Some(_) => {}
                None => remember(&self.addr, &fp),
            }
            tls.write_all(&req).and_then(|_| tls.flush()).map_err(|e| format!("send: {e}"))?;
            match tls.read_to_end(&mut resp) {
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {}
                Err(e) => return Err(format!("receive: {e}")),
            }
        }
        let split = resp.windows(4).position(|w| w == b"\r\n\r\n").ok_or("bad answer from the router")?;
        let head = String::from_utf8_lossy(&resp[..split]).to_string();
        let mut body = resp[split + 4..].to_vec();
        if head.to_ascii_lowercase().contains("transfer-encoding: chunked") { body = unchunk(&body); }
        let code: u16 = head.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
        Ok((code, body))
    }

    fn raw_call(&self, obj: &str, method: &str, args: &Value) -> Result<(i64, Value), String> {
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "call", "params": [self.sid, obj, method, args] }).to_string();
        let v = self.post(&body)?;
        if let Some(e) = v.get("error") { return Err(format!("{obj}.{method}: {}", e["message"].as_str().unwrap_or("error"))); }
        let r = &v["result"];
        Ok((r[0].as_i64().unwrap_or(-1), r.get(1).cloned().unwrap_or(Value::Null)))
    }

    pub fn login(&mut self, user: &str, pass: &str) -> Result<(), String> {
        self.sid = NULL_SID.into();
        let (c, d) = self.raw_call("session", "login", &json!({ "username": user, "password": pass }))?;
        if c != 0 { return Err("Wrong user name or password".into()); }
        self.sid = d["ubus_rpc_session"].as_str().ok_or("no session")?.to_string();
        self.user = user.into();
        self.pass = pass.into();
        Ok(())
    }

    /// One ubus call; logs in again once if the session expired.
    pub fn call(&mut self, obj: &str, method: &str, args: Value) -> Result<Value, String> {
        let (mut c, mut d) = self.raw_call(obj, method, &args)?;
        if c == 6 && !self.pass.is_empty() {
            let (u, p) = (self.user.clone(), self.pass.clone());
            self.login(&u, &p)?;
            (c, d) = self.raw_call(obj, method, &args)?;
        }
        match c {
            0 => Ok(d),
            2 => Err(format!("{obj}.{method}: invalid argument")),
            4 => Err(format!("{obj}.{method}: not found")),
            5 => Ok(Value::Null), // no data / nothing to apply
            6 => Err("Access denied (session)".into()),
            7 => Err(format!("{obj}.{method}: timeout")),
            _ => Err(format!("{obj}.{method}: error {c}")),
        }
    }

    /// The objects whose names match a pattern (e.g. "hostapd.*").
    pub fn list(&self, pat: &str) -> Result<Vec<String>, String> {
        let v = self.post(&json!({ "jsonrpc": "2.0", "id": 1, "method": "list", "params": [self.sid, pat] }).to_string())?;
        Ok(v["result"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default())
    }
}

fn unchunk(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let Some(nl) = b[i..].windows(2).position(|w| w == b"\r\n") else { break };
        let n = usize::from_str_radix(String::from_utf8_lossy(&b[i..i + nl]).trim().split(';').next().unwrap_or("0"), 16).unwrap_or(0);
        if n == 0 { break; }
        let s = i + nl + 2;
        out.extend_from_slice(&b[s..(s + n).min(b.len())]);
        i = s + n + 2;
    }
    out
}
