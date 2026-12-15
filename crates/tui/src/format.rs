use netsentry_domain::shared::Bandwidth;

pub fn compact_rate(bw: Bandwidth) -> String {
    let bits = bw.bits_per_second();
    match bits {
        b if b >= 1e9 => format!("{:.1}G", b / 1e9),
        b if b >= 1e6 => format!("{:.1}M", b / 1e6),
        b if b >= 1e3 => format!("{:.0}K", b / 1e3),
        b => format!("{b:.0}b"),
    }
}
