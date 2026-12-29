//! The view of the share service (16a, "The view"; 14b, "The views"):
//! six files at `/v/<version>/`, with no inline script and no inline
//! style, so that the content policy of the service needs no hash (14e).
//! The script is the one of the mode `shared` (D335).

use crate::{GROUND, HTML, Mode, licence_line, named, phone, script, style};

/// The names of the six files of the view, in the order of `files`. A page
/// loads the last two only on a narrow screen (12h).
pub const VIEW_FILES: [&str; 6] = [
    "view.html",
    "ground.js",
    "view.css",
    "view.js",
    "phone.css",
    "phone.js",
];

/// The licence line as a script comment (12g): `/* ` + the text between
/// `<!-- ` and ` -->` + ` */`.
#[must_use]
pub fn licence_comment(version: &str) -> String {
    let line = licence_line(version);
    let text = line
        .strip_prefix("<!-- ")
        .and_then(|rest| rest.strip_suffix(" -->"))
        .unwrap_or(&line);
    format!("/* {text} */")
}

/// The script of the ground, one line with no line end (12g): also the
/// first script of the pages of the service (14e).
#[must_use]
pub fn ground(version: &str) -> String {
    named(GROUND, version).trim_end().to_owned()
}

/// The six files of the view of `version`: their names and their texts.
#[must_use]
pub fn files(version: &str) -> [(&'static str, String); 6] {
    let base = format!("/v/{version}");
    let html = named(HTML, version)
        .replace("{{LICENCE}}", &licence_line(version))
        .replace("{{POLICY}}\n", "")
        .replace(
            "{{GROUND}}",
            &format!("<script src=\"{base}/ground.js\"></script>"),
        )
        .replace(
            "{{STYLE}}",
            &format!("<link rel=\"stylesheet\" href=\"{base}/view.css\">"),
        )
        .replace("{{DATA}}\n", "")
        .replace(
            "{{SCRIPT}}",
            &format!("<script src=\"{base}/view.js\"></script>"),
        );
    let comment = licence_comment(version);
    let ground = format!(
        "{comment}\n{}\n{}",
        ground(version),
        phone::loader(version, &format!("{base}/"))
    );
    let script = format!("{comment}\n{}", script(version, Mode::Shared));
    [
        (VIEW_FILES[0], html),
        (VIEW_FILES[1], ground),
        (VIEW_FILES[2], style(version)),
        (VIEW_FILES[3], script),
        (VIEW_FILES[4], phone::style(version)),
        (VIEW_FILES[5], phone::script(version)),
    ]
}

#[cfg(test)]
mod tests {
    use super::{files, licence_comment};
    use ikarita_model::NAME;

    #[test]
    fn the_view_of_the_service_has_no_inline_script_and_no_inline_style() {
        let [(_, html), (_, ground), _, (_, script), ..] = files("0.1.0");
        assert!(html.starts_with(&format!("<!doctype html>\n<!-- {NAME} 0.1.0 ")));
        assert!(!html.contains("{{"), "no token is left");
        assert!(!html.contains("<style"));
        assert!(!html.contains("Content-Security-Policy"));
        assert!(
            !html.contains("share-service"),
            "no Share to a service (D192)"
        );
        assert!(!html.contains(&format!("{NAME}-data")));
        // Each script has a src: no inline script.
        assert_eq!(html.matches("<script").count(), 2);
        assert_eq!(html.matches("<script src=\"/v/0.1.0/").count(), 2);
        assert!(html.contains("<link rel=\"stylesheet\" href=\"/v/0.1.0/view.css\">"));
        let head = &html[..html.find("</head>").unwrap_or(0)];
        assert!(
            head.find("ground.js") < head.find("view.css"),
            "the ground loads first"
        );
        assert!(!head.contains("defer") && !head.contains("async"));
        assert!(ground.starts_with(&
            format!(
                "{}\ntry {{ if (localStorage.getItem('{NAME}.ground') === 'paper') document.documentElement.dataset.ground = 'paper'; }} catch (e) {{}}\n\n// A frame of this name has its own bar around it (12b).\nif (window.self !== window.top && window.name === 'bare-map') document.documentElement.classList.add('bare-map');\n",
                licence_comment("0.1.0")
            )
        ));
        assert!(script.starts_with(&format!("{}\n\"use strict\";", licence_comment("0.1.0"))));
    }

    #[test]
    fn the_licence_comment_is_the_licence_line_in_a_script_comment() {
        assert_eq!(
            licence_comment("0.1.0"),
            format!(
                "/* {NAME} 0.1.0 (https://github.com/{NAME}-dev/{NAME}) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. */"
            )
        );
    }
}
