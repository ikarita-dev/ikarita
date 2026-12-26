//! The version of a dependency in the one form of `cargo` (04a): `1.2` is
//! `^1.2`, and the parts have `, ` between them.

/// The version requirement, `*` when the manifest gives none.
pub(crate) fn requirement(written: Option<&str>) -> String {
    let Some(written) = written else {
        return "*".to_owned();
    };
    let parts: Vec<String> = written.split(',').map(part).collect();
    parts.join(", ")
}

fn part(written: &str) -> String {
    let written = written.trim();
    let version = written.trim_start_matches(['<', '>', '=', '~', '^']);
    let (sign, _) = written.split_at(written.len() - version.len());
    // The text after a `+` says nothing about the version.
    let version = version.trim().split('+').next().unwrap_or_default();
    let (numbers, before_release) = match version.split_once('-') {
        Some((numbers, rest)) => (numbers, format!("-{rest}")),
        None => (version, String::new()),
    };
    let numbers = numbers.replace(['x', 'X'], "*");
    // `1.*.*` is `1.*`.
    let numbers = match numbers.find('*') {
        Some(star) => numbers.get(..=star).unwrap_or_default().to_owned(),
        None => numbers,
    };
    let wildcard = numbers.ends_with('*');
    let sign = if sign.is_empty() && !wildcard && !numbers.is_empty() {
        "^"
    } else {
        sign
    };
    format!("{sign}{numbers}{before_release}")
}

#[cfg(test)]
mod tests {
    use super::requirement;

    #[test]
    fn a_version_has_the_form_of_cargo() {
        for (written, expected) in [
            ("1", "^1"),
            ("1.2.3-rc.1+x", "^1.2.3-rc.1"),
            (" >= 1.2 , <2.0.0+b", ">=1.2, <2.0.0"),
            ("=1", "=1"),
            ("~1.2", "~1.2"),
            ("1.x", "1.*"),
            ("1.*.*", "1.*"),
            ("*", "*"),
        ] {
            assert_eq!(requirement(Some(written)), expected, "{written}");
        }
        assert_eq!(requirement(None), "*");
    }
}
