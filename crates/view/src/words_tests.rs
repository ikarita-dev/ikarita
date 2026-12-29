//! The words of the views as text (12c, 13a, 12e): the marks, the summary
//! of the change view, the sentence of the impact view, the compared
//! point, the legend, and no list of limits on the map (D184, D186).

use std::fs;
use std::path::Path;

use ikarita_model::NAME;

use super::all_scripts;

fn read(path: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("files")
            .join(path),
    )
    .expect("a view file")
}

#[test]
fn the_script_has_the_words_of_the_marks_the_summary_and_the_compared_point() {
    let code = all_scripts("0.1.0");
    for words in [
        // 12c, "The marks".
        "'+ new'",
        "'~ changed'",
        "'~ changed inside'",
        "'− removed'",
        "'! may be affected'",
        "'description not updated'",
        "'▲ used by'",
        "'▼ uses'",
        // 12c, "The change view" and "The impact view".
        "'Boxes in this picture, c'",
        "'Select a part to see what can break if you change it.'",
        // 12c, "The sentence of the impact view".
        "' If you change '",
        "'part that uses it', 'parts that use it')} may break${",
        "`, and ${users.more} more through them`",
        "'Select a part to see its lines.'",
        "'Nothing in this picture uses '",
        "' It uses no other part in this picture.'",
        // 12e, "Not looked for here".
        "'Not looked for here'",
        // 13a, "The words".
        "your last look on ",
        "the parent of HEAD. No earlier look at an older commit of this branch.",
        "since: `Compared with ${compared.since}.`",
        "'HEAD is the first commit.'",
        "'the parent of HEAD is not in this clone (a shallow clone).'",
        "'the repository has no commit yet.'",
        "`Nothing to compare: ",
        "No change to show: the map of ",
        " could not be made. ",
        "' The map of now includes changes that are not committed.'",
        // 12c, "The legend panel" and "The legend of each view".
        "'Marks in this view'",
        "'no description yet'",
        "`The part has no description. This map has ${n} of ${plural(code.length, 'part')} with no description.`",
        // 20b, "The legend".
        "'The frame holds the parts of this picture. The boxes above it are the path: each one contains the next.'",
        "'`contains`'",
        "'A related part outside this picture.'",
        "'A folder of the repository. `N inside ›` opens it.'",
        "'An exact relation: \"A uses B\". The arrow is at the part that is used.'",
        "'An approximate relation: the map found it by a name, and it can be wrong.'",
        "'~ changed, or a part inside it changed'",
        "'! may be affected: it directly uses a changed part, or it is a data store that a changed part uses'",
        "'The part changed, and its description did not.'",
        "'a new relation: a \"+\" sign on the line'",
        "'a removed relation: a \"−\" sign, and the line is dashed'",
        "'a part or a relation that did not change: quieter, or hidden in a picture with many lines'",
        "'▲ used by, direct: it uses the selected part'",
        "'▲ used by, indirect: through other parts. Point at it to see the way.'",
        "'▼ uses, direct: the selected part uses it'",
        "'▼ uses, indirect: through other parts'",
    ] {
        assert!(code.contains(words), "the script has no {words}");
    }
}

/// 12c, "The legend panel" (D345): the last line of the legend names the
/// tool and the version of the view that runs.
#[test]
fn the_legend_names_the_version_of_its_view() {
    for version in ["0.1.0", "0.2.0-alpha.1"] {
        let words = format!("'Version: {NAME} {version}'");
        assert!(
            all_scripts(version).contains(&words),
            "the script has no {words}"
        );
    }
}

/// 12a, "The line of facts", and 12c, "The legend panel" (D184): what the
/// map did not look for is not in the line of facts and not in the
/// legend; the legend has only the marks of the view.
#[test]
fn the_legend_and_the_line_of_facts_have_no_list_of_limits() {
    let code = all_scripts("0.1.0");
    for words in [
        "The map did not look for ",
        "'The map did not look for'",
        "'This map'",
    ] {
        assert!(!code.contains(words), "the script has {words}");
    }
    for file in ["js/legend.js", "js/stage.js"] {
        assert!(!read(file).contains("notLookedFor"), "{file}");
    }
}
