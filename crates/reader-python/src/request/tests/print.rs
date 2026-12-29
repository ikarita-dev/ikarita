use super::{facts_in, short, starts, steps, tables, ways};

/// Prints the path of the requests of a repository on the disk, to read it
/// against the code: `PATH_OF=<folder> FILES_OF=<list of its files> cargo test -p … the_path_of -- --ignored
/// --nocapture`.
#[test]
#[ignore = "a person reads what it prints"]
fn the_path_of_a_repository() {
    let root = std::path::PathBuf::from(std::env::var("PATH_OF").expect("PATH_OF"));
    let list = std::env::var("FILES_OF").expect("FILES_OF");
    let list = std::fs::read_to_string(list).expect("the list");
    let texts: Vec<(&str, String)> = list
        .lines()
        .filter_map(|path| Some((path, std::fs::read_to_string(root.join(path)).ok()?)))
        .collect();
    let files: Vec<(&str, &str)> = texts.iter().map(|own| (own.0, own.1.as_str())).collect();
    let facts = facts_in(&files);
    let print = |word: &str, all: Vec<String>| all.iter().for_each(|own| println!("{word} {own}"));
    print("WAY", ways(&facts));
    print("START", starts(&facts));
    print("STEP", steps(&facts));
    print("TABLE", tables(&facts));
    for own in &facts.open_queries {
        println!("OPEN {} {:?}", short(&own.from), own.place);
    }
    for own in &facts.not_followed {
        println!("UNREAD {:?} {:?}", own.app, own.unread);
    }
    for own in &facts.not_looked_for {
        println!("ENTRY {} {:?}", own.text, own.place);
    }
}
