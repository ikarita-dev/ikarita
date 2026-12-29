//! The tables of the frameworks on the site and in the README (39b), from
//! the table of the code, which a test compares with example repositories.

use ikarita_core::{Answer, Framework, MapFact, columns};

/// The facts of the short table, with the words of its head.
const SHORT: [(MapFact, &str); 3] = [
    (MapFact::Path, "Path of a request"),
    (MapFact::ToCheck, "URLs to check"),
    (MapFact::Follow, "Follow one URL"),
];

/// One word for an answer: the page of the frameworks says for which code.
fn short(answer: Answer) -> String {
    match answer {
        Answer::Yes | Answer::For(_) => "yes".to_owned(),
        Answer::NotYet => "not yet".to_owned(),
        Answer::No(_) => "no".to_owned(),
    }
}

/// The table of the page of the frameworks: a row for each fact.
pub fn table() -> String {
    let columns = columns();
    let head = columns.iter();
    let head = head.map(|own| format!("<th scope=\"col\">{}</th>", own.column));
    let row = |fact: MapFact| {
        let cells = columns.iter().map(|own| own.answer(fact).words());
        let cells: String = cells.map(|words| format!("<td>{words}</td>")).collect();
        format!("<tr><th scope=\"row\">{}</th>{cells}</tr>", fact.words())
    };
    let rows: Vec<String> = MapFact::ALL.map(row).to_vec();
    format!(
        "<table class=\"g-table\">\n<thead><tr><td></td>{}</tr></thead>\n<tbody>\n{}\n</tbody>\n</table>",
        head.collect::<String>(),
        rows.join("\n")
    )
}

/// The short table of the guide: a row for each framework.
pub fn short_table() -> String {
    let head = SHORT.map(|(_, words)| format!("<th scope=\"col\">{words}</th>"));
    let row = |own: Framework| {
        let cells = SHORT.map(|(fact, _)| {
            let answer = own.answer(fact);
            let class = if answer.is_yes() { "" } else { " class=\"no\"" };
            format!("<td{class}>{}</td>", short(answer))
        });
        format!(
            "<tr><th scope=\"row\">{}</th>{}</tr>",
            own.column,
            cells.concat()
        )
    };
    let rows: Vec<String> = columns().into_iter().map(row).collect();
    format!(
        "<table class=\"g-table\">\n<thead><tr><th scope=\"col\">Framework</th>{}</tr></thead>\n<tbody>\n{}\n</tbody>\n</table>",
        head.concat(),
        rows.join("\n")
    )
}

/// The rows of the short table in the README.
#[cfg(test)]
pub fn readme_rows() -> String {
    let row = |own: Framework| {
        let cells = SHORT.map(|(fact, _)| short(own.answer(fact)));
        format!("| {} | {} |\n", own.column, cells.join(" | "))
    };
    columns().into_iter().map(row).collect()
}
