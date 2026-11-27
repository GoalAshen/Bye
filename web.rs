//! Website blocking through the Windows hosts file.
pub const BEGIN: &str = "# >>> COZMO BLOCK >>>";
pub const END: &str = "# <<< COZMO BLOCK <<<";
/// Maintained porn-only hosts list (downloaded daily by the service).
pub const DEFAULT_ADULT_LIST_URL: &str =
    "https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn-only/hosts";

/// Accepts hosts-format ("0.0.0.0 domain") or one domain per line.
pub fn parse_blocklist(text: &str) -> Vec<String> {
    text.lines().filter_map(|l| {
        let l = l.split('#').next()?.trim();
        if l.is_empty() { return None; }
        let mut it = l.split_whitespace();
        let first = it.next()?;
        let dom = if first.parse::<std::net::IpAddr>().is_ok() { it.next()? } else { first };
        if dom.contains("localhost") || !dom.contains('.') { None } else { Some(dom.to_lowercase()) }
    }).collect()
}

pub fn strip_block(existing: &str) -> String {
    let (mut out, mut skip) = (String::new(), false);
    for line in existing.lines() {
        if line.trim() == BEGIN { skip = true; continue; }
        if line.trim() == END { skip = false; continue; }
        if !skip { out.push_str(line); out.push('\n'); }
    }
    out
}

/// `list` entries are written as-is; `extra` (parent-added sites) also get a www. variant.
pub fn apply_block(existing: &str, list: &[String], extra: &[String]) -> String {
    let mut out = strip_block(existing);
    if list.is_empty() && extra.is_empty() { return out; }
    out.push_str(BEGIN); out.push('\n');
    for s in list { out.push_str(&format!("0.0.0.0 {s}\n")); }
    for s in extra {
        out.push_str(&format!("0.0.0.0 {s}\n"));
        if !s.starts_with("www.") { out.push_str(&format!("0.0.0.0 www.{s}\n")); }
    }
    out.push_str(END); out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_and_apply() {
        let l = parse_blocklist("# c\n127.0.0.1 localhost\n0.0.0.0 bad.example\nother.example # x\n");
        assert_eq!(l, vec!["bad.example", "other.example"]);
        let base = "127.0.0.1 localhost\n";
        let applied = apply_block(base, &l, &["site.com".to_string()]);
        assert!(applied.contains("0.0.0.0 www.site.com"));
        assert_eq!(strip_block(&applied), base);
        assert_eq!(strip_block(&apply_block(&applied, &[], &[])), base);
    }
}
