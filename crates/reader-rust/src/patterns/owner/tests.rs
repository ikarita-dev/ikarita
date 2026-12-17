use ikarita_model::{Span, StableName};

use super::*;

fn part(name: &str, files: &[&str], span: Option<(&str, u32, u32)>) -> PartFact {
    let mut part = PartFact::new(
        StableName::from_text(name),
        &crate::kinds::MODULE,
        name,
        Place::file("x"),
    );
    part.own_files = files.iter().map(|file| (*file).to_owned()).collect();
    part.span = span.map(|(path, first_line, last_line)| Span {
        path: path.to_owned(),
        first_line,
        last_line,
    });
    part
}

#[test]
fn the_deepest_part_owns_the_place() {
    let parts = vec![
        part("crate:a", &["Cargo.toml", "src/lib.rs"], None),
        part("module:a::x", &["src/x.rs"], None),
        part("module:a::x::in", &[], Some(("src/x.rs", 10, 40))),
        part("module:a::x::in::deep", &[], Some(("src/x.rs", 12, 20))),
        part("module:a::x::later", &[], Some(("src/x.rs", 50, 60))),
        part("module:a::top", &[], Some(("src/lib.rs", 3, 5))),
    ];
    let owners = Owners::new(&parts);
    let places = [
        Place::line("src/x.rs", 15),
        Place::line("src/x.rs", 25),
        Place::line("src/x.rs", 45),
        Place::line("src/x.rs", 55),
        Place::line("src/x.rs", 9),
        Place::line("src/lib.rs", 4),
        Place::line("src/lib.rs", 6),
        Place::line("src/main.rs", 1),
        Place::file("src/x.rs"),
        Place::line("src/x.rs", 12),
        Place::line("src/x.rs", 20),
    ];
    assert_eq!(
        owners.owners(&places),
        vec![3, 2, 1, 4, 1, 5, 0, 0, 1, 3, 3]
    );
}
