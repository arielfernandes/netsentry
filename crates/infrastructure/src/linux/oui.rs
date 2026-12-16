use netsentry_domain::shared::MacAddress;

pub fn vendor_for(mac: &MacAddress) -> Option<String> {
    if mac.is_locally_administered() {
        return Some("randomized (private)".into());
    }
    let [a, b, c] = mac.oui();
    let prefix = u32::from_be_bytes([0, a, b, c]);
    CATALOG
        .iter()
        .find(|(p, _)| *p == prefix)
        .map(|(_, name)| (*name).to_string())
}

const fn oui(a: u8, b: u8, c: u8) -> u32 {
    u32::from_be_bytes([0, a, b, c])
}

const CATALOG: &[(u32, &str)] = &[
    (oui(0xB8, 0x27, 0xEB), "Raspberry Pi"),
    (oui(0xDC, 0xA6, 0x32), "Raspberry Pi"),
    (oui(0xE4, 0x5F, 0x01), "Raspberry Pi"),
    (oui(0x00, 0x03, 0x93), "Apple"),
    (oui(0x3C, 0x07, 0x54), "Apple"),
    (oui(0xA4, 0xC3, 0x61), "Apple"),
    (oui(0xF0, 0x18, 0x98), "Apple"),
    (oui(0xD0, 0x03, 0x4B), "Apple"),
    (oui(0x00, 0x16, 0xCB), "Apple"),
    (oui(0x00, 0x1E, 0xC2), "Apple"),
    (oui(0x00, 0x1B, 0x21), "Intel"),
    (oui(0x3C, 0xFD, 0xFE), "Intel"),
    (oui(0x94, 0xC6, 0x91), "Intel"),
    (oui(0xA0, 0x88, 0xB4), "Intel"),
    (oui(0x00, 0x21, 0x6A), "Intel"),
    (oui(0x00, 0x16, 0x32), "Samsung"),
    (oui(0x34, 0x23, 0xBA), "Samsung"),
    (oui(0x5C, 0x0A, 0x5B), "Samsung"),
    (oui(0x78, 0x1F, 0xDB), "Samsung"),
    (oui(0x8C, 0x77, 0x12), "Samsung"),
    (oui(0x64, 0x09, 0x80), "Xiaomi"),
    (oui(0x28, 0x6C, 0x07), "Xiaomi"),
    (oui(0xF8, 0xA4, 0x5F), "Xiaomi"),
    (oui(0x00, 0xE0, 0xFC), "Huawei"),
    (oui(0x48, 0x46, 0xFB), "Huawei"),
    (oui(0xFC, 0x65, 0xDE), "Amazon"),
    (oui(0x68, 0x37, 0xE9), "Amazon"),
    (oui(0x44, 0x65, 0x0D), "Amazon"),
    (oui(0x3C, 0x5A, 0xB4), "Google"),
    (oui(0x00, 0x1A, 0x11), "Google"),
    (oui(0xF4, 0xF5, 0xE8), "Google"),
    (oui(0x50, 0xC7, 0xBF), "TP-Link"),
    (oui(0xA4, 0x2B, 0xB0), "TP-Link"),
    (oui(0xEC, 0x08, 0x6B), "TP-Link"),
    (oui(0x00, 0x23, 0x54), "ASUSTek"),
    (oui(0xAC, 0x22, 0x0B), "ASUSTek"),
    (oui(0x00, 0x50, 0x56), "VMware"),
    (oui(0x00, 0x0C, 0x29), "VMware"),
    (oui(0x08, 0x00, 0x27), "VirtualBox"),
    (oui(0x00, 0x15, 0x5D), "Microsoft"),
    (oui(0x00, 0x17, 0x88), "Philips Hue"),
    (oui(0x00, 0xE0, 0x4C), "Realtek"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_known_vendor() {
        let mac: MacAddress = "b8:27:eb:12:34:56".parse().unwrap();
        assert_eq!(vendor_for(&mac).as_deref(), Some("Raspberry Pi"));
    }

    #[test]
    fn flags_randomized_mac() {
        let mac: MacAddress = "b2:27:eb:12:34:56".parse().unwrap();
        assert_eq!(vendor_for(&mac).as_deref(), Some("randomized (private)"));
    }

    #[test]
    fn unknown_vendor_is_none() {
        let mac: MacAddress = "00:11:22:33:44:55".parse().unwrap();
        assert_eq!(vendor_for(&mac), None);
    }
}
