//! One address at two points of the code (36b): the names of its parameters do not count.

/// The address with no names of its parameters: the names of `{id}`, of
/// `{id:[0-9]+}` and of `:id` change nothing for a person.
pub(crate) fn plain(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    let mut rest = label;
    while let Some(first) = rest.chars().next() {
        let after = &rest[first.len_utf8()..];
        let starts_step = out.ends_with('/');
        rest = match first {
            '{' if after.contains('}') => {
                let (name, after) = after.split_once('}').unwrap_or((after, ""));
                out.push_str(if name.starts_with('*') { "{*}" } else { "{}" });
                if name.ends_with('?') {
                    out.push('?');
                }
                after
            }
            ':' if starts_step => {
                out.push_str("{}");
                after.trim_start_matches(|c: char| c.is_alphanumeric() || c == '_')
            }
            first => {
                out.push(first);
                after
            }
        };
    }
    out
}
