//! Offline MAC vendor (OUI) lookup and custom device nickname helpers (stored in UCI `kullabox.names`).
use crate::ui::s;
use serde_json::Value;

/// UCI option key for a MAC address (`m_aabbccddeeff`, valid UCI identifier).
pub fn mac_key(mac: &str) -> String {
    let hex: String = mac.chars().filter(|c| c.is_ascii_hexdigit()).map(|c| c.to_ascii_lowercase()).collect();
    format!("m_{hex}")
}

/// Custom nickname from `kullabox.names` if set.
pub fn custom_name(names: &Value, mac: &str) -> String {
    s(&names[&mac_key(mac)]).trim().to_string()
}

/// Preferred display name: custom nickname -> host lease/ARP name -> empty.
pub fn display_name(names: &Value, hosts: &Value, mac: &str) -> String {
    let cn = custom_name(names, mac);
    if !cn.is_empty() { return cn; }
    s(&hosts[mac]["name"]).trim().to_string()
}

/// Offline vendor lookup from the MAC OUI prefix (or "Private MAC" if locally administered).
pub fn vendor(mac: &str) -> &'static str {
    let clean: String = mac.chars().filter(|c| c.is_ascii_hexdigit()).map(|c| c.to_ascii_uppercase()).collect();
    if clean.len() < 6 { return "–"; }
    if let Ok(b0) = u8::from_str_radix(&clean[..2], 16) {
        if (b0 & 0x02) != 0 { return "Private MAC"; }
    }
    let oui = &clean[..6];
    for &(prefix, name) in OUI_TABLE {
        if prefix == oui { return name; }
    }
    "–"
}

const OUI_TABLE: &[(&str, &str)] = &[
    // Apple
    ("000393", "Apple"), ("001CB3", "Apple"), ("002500", "Apple"), ("040CCE", "Apple"), ("086698", "Apple"),
    ("10417F", "Apple"), ("147DDA", "Apple"), ("18AF61", "Apple"), ("2078F0", "Apple"), ("28CFE9", "Apple"),
    ("3C0754", "Apple"), ("40B395", "Apple"), ("542696", "Apple"), ("600308", "Apple"), ("705681", "Apple"),
    ("7C6D62", "Apple"), ("8866A5", "Apple"), ("9801A7", "Apple"), ("A45E60", "Apple"), ("ACBC32", "Apple"),
    ("B8E856", "Apple"), ("C82A14", "Apple"), ("D02598", "Apple"), ("DC2B2A", "Apple"), ("F01898", "Apple"),
    // Samsung
    ("001247", "Samsung"), ("001599", "Samsung"), ("001A8A", "Samsung"), ("002454", "Samsung"), ("08D42B", "Samsung"),
    ("1449E0", "Samsung"), ("1C5A3E", "Samsung"), ("244B81", "Samsung"), ("30D6C9", "Samsung"), ("38AA3C", "Samsung"),
    ("5001BB", "Samsung"), ("5C0A5B", "Samsung"), ("684898", "Samsung"), ("78471D", "Samsung"), ("8425DB", "Samsung"),
    ("94350A", "Samsung"), ("A0821F", "Samsung"), ("B407F9", "Samsung"), ("CC07AB", "Samsung"), ("E47CF9", "Samsung"),
    // Intel
    ("001B21", "Intel"), ("001E64", "Intel"), ("00216A", "Intel"), ("0024D7", "Intel"), ("0C8BFD", "Intel"),
    ("185E0F", "Intel"), ("340286", "Intel"), ("4851B7", "Intel"), ("5C514F", "Intel"), ("7C7A91", "Intel"),
    ("8C8D28", "Intel"), ("A44CC8", "Intel"), ("B4B676", "Intel"), ("D43D7E", "Intel"), ("F48C50", "Intel"),
    // Google
    ("001A11", "Google"), ("3C5AB4", "Google"), ("546009", "Google"), ("94EB2C", "Google"), ("A47733", "Google"),
    ("F4F5D8", "Google"), ("F88FCA", "Google"),
    // Xiaomi
    ("0C1DAF", "Xiaomi"), ("14F65A", "Xiaomi"), ("286C07", "Xiaomi"), ("34CE00", "Xiaomi"), ("508F4C", "Xiaomi"),
    ("640980", "Xiaomi"), ("7451BA", "Xiaomi"), ("7C1DD9", "Xiaomi"), ("98FAE3", "Xiaomi"), ("B0E235", "Xiaomi"),
    ("C40BCB", "Xiaomi"), ("F0B429", "Xiaomi"),
    // TP-Link / Cudy / MikroTik / Ubiquiti
    ("001D0F", "TP-Link"), ("14CC20", "TP-Link"), ("50C7BF", "TP-Link"), ("60E327", "TP-Link"), ("98DAC4", "TP-Link"),
    ("B04E26", "TP-Link"), ("C025E9", "TP-Link"), ("E8DE27", "TP-Link"),
    ("24A43C", "Ubiquiti"), ("44D9E7", "Ubiquiti"), ("687251", "Ubiquiti"), ("7483C2", "Ubiquiti"), ("802AA8", "Ubiquiti"),
    ("B4FBE4", "Ubiquiti"), ("F09FC2", "Ubiquiti"),
    ("000C42", "MikroTik"), ("488F5A", "MikroTik"), ("64D154", "MikroTik"), ("744D28", "MikroTik"), ("B869F4", "MikroTik"),
    ("CC2DE0", "MikroTik"), ("D401C3", "MikroTik"), ("E48D8C", "MikroTik"),
    ("C83A35", "Tenda/Cudy"), ("D83214", "Tenda/Cudy"), ("E865D4", "Cudy"),
    // Huawei / OnePlus / Motorola
    ("001882", "Huawei"), ("00259E", "Huawei"), ("04F938", "Huawei"), ("20A680", "Huawei"), ("4846FB", "Huawei"),
    ("70723C", "Huawei"), ("8828B3", "Huawei"), ("AC853D", "Huawei"), ("E0247F", "Huawei"),
    ("94652D", "OnePlus"), ("A091C8", "OnePlus"), ("C0EEFB", "OnePlus"),
    ("000A28", "Motorola"), ("1C56FE", "Motorola"), ("84100D", "Motorola"), ("E89120", "Motorola"),
    // Sony / Nintendo / LG / Microsoft
    ("001D0D", "Sony"), ("0024BE", "Sony"), ("280DFC", "Sony"), ("709E29", "Sony"), ("FC0FE6", "Sony"),
    ("001B7A", "Nintendo"), ("34AF2C", "Nintendo"), ("7CBB8A", "Nintendo"), ("98B6E9", "Nintendo"), ("E84ECE", "Nintendo"),
    ("001E75", "LG"), ("10683F", "LG"), ("388C50", "LG"), ("64BC0C", "LG"), ("A823FE", "LG"),
    ("0050F2", "Microsoft"), ("281878", "Microsoft"), ("6045BD", "Microsoft"), ("7C1E52", "Microsoft"),
    // IoT / SBC / Chipsets
    ("18FE34", "Espressif"), ("240AC4", "Espressif"), ("30AEA4", "Espressif"), ("4C11AE", "Espressif"), ("A4CF12", "Espressif"),
    ("B827EB", "Raspberry Pi"), ("DCA632", "Raspberry Pi"), ("E45F01", "Raspberry Pi"), ("28CDC1", "Raspberry Pi"),
    ("00E04C", "Realtek"), ("525400", "QEMU/KVM"), ("000C29", "VMware"), ("080027", "VirtualBox"),
    ("001018", "Broadcom"), ("000CE7", "MediaTek"), ("00037F", "Qualcomm"),
    // PC / NAS / Media
    ("001422", "Dell"), ("1866DA", "Dell"), ("549F35", "Dell"), ("B8AC6F", "Dell"), ("F8BC12", "Dell"),
    ("0017A4", "HP"), ("3C5282", "HP"), ("6C3BE5", "HP"), ("9457A5", "HP"),
    ("001558", "Lenovo"), ("28D244", "Lenovo"), ("54EE75", "Lenovo"), ("98FA9B", "Lenovo"),
    ("049226", "Asus"), ("1C872C", "Asus"), ("38D547", "Asus"), ("AC9E17", "Asus"),
    ("001132", "Synology"), ("001B2F", "Netgear"), ("20E52A", "Netgear"), ("00000C", "Cisco"),
    ("0C47C9", "Amazon"), ("44650D", "Amazon"), ("74C246", "Amazon"), ("F0272D", "Amazon"),
    ("000D4B", "Roku"), ("B0A737", "Roku"), ("D83134", "Roku"),
];
