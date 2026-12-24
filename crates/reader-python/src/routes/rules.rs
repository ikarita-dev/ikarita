/// The path of a regular expression: no `^` and `$`, and `<id>` for a group
/// with the name `id`. The rest stays as the code writes it.
pub(super) fn clean(rule: &str) -> String {
    let rule = rule.strip_prefix('^').unwrap_or(rule);
    let rule = rule.strip_suffix("\\Z").unwrap_or(rule);
    let rule = rule.strip_suffix('$').unwrap_or(rule);
    let mut out = String::with_capacity(rule.len());
    let mut rest = rule;
    while let Some(start) = rest.find("(?P<") {
        let (before, group) = rest.split_at(start);
        out.push_str(before);
        let inner = &group["(?P<".len()..];
        let (Some(name), Some(end)) = (inner.find('>'), end_of_group(group)) else {
            out.push_str(group);
            return out;
        };
        out.push('<');
        out.push_str(&inner[..name]);
        out.push('>');
        rest = &group[end..];
    }
    out.push_str(rest);
    out.replace("\\.", ".")
        .replace("\\-", "-")
        .replace("\\/", "/")
}

/// The end of the group at the start of a text.
fn end_of_group(text: &str) -> Option<usize> {
    let (mut depth, mut class, mut escaped) = (0_usize, false, false);
    for (at, sign) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match sign {
            '\\' => escaped = true,
            '[' => class = true,
            ']' => class = false,
            '(' if !class => depth += 1,
            ')' if !class => {
                depth -= 1;
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn a_rule_becomes_a_path() {
        for (rule, path) in [
            ("^orders/(?P<id>[0-9]+)/$", "orders/<id>/"),
            (r"^(?P<a>(x|[)]\))+)-(?P<b>\w+)\Z", "<a>-<b>"),
            (r"^\.well\-known/([^/]*)$", ".well-known/([^/]*)"),
            ("(?P<open", "(?P<open"),
            ("^$", ""),
        ] {
            assert_eq!(clean(rule), path, "{rule}");
        }
    }
}
