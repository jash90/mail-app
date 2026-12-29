//! Which links of a mail may leave the app.

/// The link as the system gets it. `None` when it may not leave the app.
///
/// WebKit escapes what stands in a mail. Chromium does so only for pages: it
/// hands over `tel:+48 22 123` and `mailto:Jan <jan@example.com>` as they are,
/// which is what the URL standard says.
pub fn link_to_open(url: &str) -> Option<String> {
    let mut link = String::with_capacity(url.len());
    for c in url.chars() {
        match c {
            ' ' => link.push_str("%20"),
            '"' => link.push_str("%22"),
            '<' => link.push_str("%3C"),
            '>' => link.push_str("%3E"),
            _ => link.push(c),
        }
    }
    is_allowed_link(&link).then_some(link)
}

/// Whether the system may open the link: pages, mail and phone numbers.
pub fn is_allowed_link(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once(':') else {
        return false;
    };
    let leads_somewhere = match scheme.to_ascii_lowercase().as_str() {
        "http" | "https" => rest
            .strip_prefix("//")
            .is_some_and(|host| !host.is_empty() && !host.starts_with(['/', '?', '#'])),
        "mailto" | "tel" => !rest.is_empty(),
        _ => false,
    };
    // Left as they are, these could end the argument that the system hands to
    // another program
    let is_unsafe = |c: char| c.is_whitespace() || c.is_control() || "\"<>".contains(c);
    leads_somewhere && !url.contains(is_unsafe)
}
