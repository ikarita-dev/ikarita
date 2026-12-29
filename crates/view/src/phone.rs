//! The layout for a narrow screen (12h): `phone.css` and `phone.js`, which a
//! page loads by their address only in a window under 1024 px, and the loader
//! of them, `narrow.js`. The page of the local server and the view of the
//! share service have the loader in their head. A page in a file has none,
//! because it has no address to load from.

use crate::{comments, named};

/// The most bytes of the style and the script together, with no comment and
/// no minification.
pub const LIMIT: usize = 12_000;

/// The loader; `folder` is the address of the folder of the two files, with
/// its `/` at the end.
#[must_use]
pub(crate) fn loader(version: &str, folder: &str) -> String {
    let text = comments::script(include_str!("../files/narrow.js"));
    named(&text, version).replace("{{PHONE}}", folder)
}

/// The style.
#[must_use]
pub(crate) fn style(version: &str) -> String {
    named(
        &comments::style(include_str!("../files/phone/phone.css")),
        version,
    )
}

/// The script: a module, which gives `start`.
#[must_use]
pub(crate) fn script(version: &str) -> String {
    named(
        &comments::script(include_str!("../files/phone/phone.js")),
        version,
    )
}

#[cfg(test)]
mod tests {
    use super::{LIMIT, script, style};
    use crate::{local_page, served, served_page, service};

    #[test]
    fn the_style_and_the_script_of_a_narrow_screen_have_at_most_12_000_bytes() {
        let bytes = [style("0.1.0"), script("0.1.0")].map(|text| text.len());
        println!("phone.css and phone.js: {bytes:?} bytes");
        assert!(bytes.iter().sum::<usize>() <= LIMIT, "{bytes:?} bytes");
    }

    #[test]
    fn a_page_with_an_address_has_the_loader_and_a_page_in_a_file_has_none() {
        let service = "https://share.example";
        let (served, _) = served_page("0.1.0", "{}", service, &"0".repeat(64), None);
        assert!(served.contains("import('/phone.js')"));
        // The page asks for them itself: it has no tag of them.
        assert!(!served.contains("href=\"/phone.css\""));
        assert!(!served.contains("src=\"/phone.js\""));
        for service in [Some(service), None] {
            let page = local_page("0.1.0", "{}", service, None);
            assert!(!page.contains("phone.js") && !page.contains("phone.css"));
        }
        let [(_, html), (_, ground), .., (css, _), (js, _)] = service::files("0.1.0");
        assert!(ground.contains("import('/v/0.1.0/phone.js')"));
        assert!(ground.contains("href: '/v/0.1.0/phone.css'"));
        assert!(!html.contains("phone"));
        assert_eq!([css, js], ["phone.css", "phone.js"]);
        let names: Vec<&str> = served::files("0.1.0")
            .iter()
            .map(|file| file.path)
            .collect();
        assert!(names.contains(&"/phone.css") && names.contains(&"/phone.js"));
    }
}
