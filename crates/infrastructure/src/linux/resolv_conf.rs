use std::net::IpAddr;

const PATH: &str = "/etc/resolv.conf";

pub fn read_resolvers() -> Vec<IpAddr> {
    std::fs::read_to_string(PATH)
        .map(|text| parse(&text))
        .unwrap_or_default()
}

fn parse(text: &str) -> Vec<IpAddr> {
    let mut resolvers = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("nameserver")
            && let Some(addr) = rest.split_whitespace().next()
            && let Ok(ip) = addr.parse::<IpAddr>()
            && !resolvers.contains(&ip)
        {
            resolvers.push(ip);
        }
    }
    resolvers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nameservers_and_skips_comments() {
        let text =
            "# generated\nnameserver 192.168.0.1\n;comment\nnameserver 1.1.1.1\noptions edns0\n";
        let resolvers = parse(text);
        assert_eq!(resolvers.len(), 2);
        assert_eq!(resolvers[0], "192.168.0.1".parse::<IpAddr>().unwrap());
        assert_eq!(resolvers[1], "1.1.1.1".parse::<IpAddr>().unwrap());
    }
}
