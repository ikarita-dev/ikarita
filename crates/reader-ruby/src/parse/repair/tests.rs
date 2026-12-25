use super::super::{RbFile, RbParser};

fn code(source: &str) -> RbFile {
    RbParser::new().expect("parser").code(source)
}

/// The names of the constants with their lines; the file is read whole.
fn names(source: &str) -> Vec<(String, u32)> {
    let file = code(source);
    assert!(!file.partial, "read in part: {source}");
    let all = file.references.into_iter();
    all.map(|own| (own.name, own.line)).collect()
}

fn after(line: u32) -> Vec<(String, u32)> {
    vec![("After".to_owned(), line)]
}

#[test]
fn a_block_with_no_name_does_not_stop_the_reader() {
    for source in [
        "def a(&)\n  tag.div id: 1, &\nend\nAfter.b\n",
        "def a(&)\n  tag.div id: 1, & # A note.\nend\nAfter.b\n",
        "def a(&)\n  tag.div id: 1,\n    &\nend\nAfter.b\n",
    ] {
        let line = u32::try_from(source.lines().count()).expect("a line");
        assert_eq!(names(source), after(line), "{source}");
    }
    assert_eq!(names("def a(&)\n  x { b 1, & }\nend\nAfter.b\n"), after(4));
    // The other forms of an argument with no name parse as they are.
    for (own, call) in [
        ("&", "b(1, &)"),
        ("*", "b(*)"),
        ("*", "b 1, *"),
        ("**", "b(**)"),
        ("**", "b 1, **"),
        ("...", "b(1, ...)"),
    ] {
        let source = format!("def a({own})\n  {call}\nend\nAfter.b\n");
        assert_eq!(names(&source), after(4), "{source}");
    }
}

#[test]
fn a_method_of_one_line_can_call_with_no_parentheses() {
    let file = code(
        "class Notes < Base\n  def index = render json: Note.all\n  def self.bad(x = 1) = raise Fault, \"no #{x}\" # why\n  def two = log Red,\n    Blue\n  private def three = puts \"x\" if After\nend\n",
    );
    assert!(!file.partial);
    let defs: Vec<(&str, u32)> = file
        .defs
        .iter()
        .map(|d| (d.name.as_str(), d.line))
        .collect();
    assert_eq!(defs, [("index", 2), ("two", 4), ("three", 6)]);
    let found: Vec<(&str, u32)> = file
        .references
        .iter()
        .map(|own| (own.name.as_str(), own.line))
        .collect();
    let want = [
        ("Note", 2),
        ("Fault", 3),
        ("Red", 4),
        ("Blue", 5),
        ("After", 6),
    ];
    assert!(want.iter().all(|own| found.contains(own)), "{found:?}");
}

#[test]
fn a_text_and_a_comment_stay_as_they_are() {
    // The file has an error, and the first text looks like a block.
    let file = code("A = \"one, &;\" # two, &\nB::C.d 1, &\nx = )\n");
    assert!(file.partial);
    let text = "def a(&)\n  b \"https://x.example.com/a, &;\", &\nend\n";
    assert_eq!(code(text).addresses[0].host, "x.example.com");
}

#[test]
fn an_error_that_the_reader_does_not_know_is_still_an_error() {
    assert!(code("class A\n  def (\nend\n").partial);
    // Here `&` takes the name of the next line.
    assert!(!super::ends_the_call("\n  blk\nend"));
    assert!(!super::ends_the_call(" end_of_day"));
    assert!(super::ends_the_call(" # note\n\n end"));
}
