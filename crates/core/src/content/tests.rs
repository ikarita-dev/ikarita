//! The content of each part (07a): the hash of each file and of each
//! span, with each file read one time.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use ikarita_model::{PartFact, Place, Span, StableName};

use super::contents;
use crate::hash::sha256_hex;
use crate::source::{FileBytes, NotRead, ReadFile};
use crate::tests::kinds::{CRATE, MODULE};
use crate::tests::{MemoryFiles, name, part};

/// Files in memory that count the reads of each path.
struct Counted {
    files: MemoryFiles,
    reads: Mutex<HashMap<String, usize>>,
}

impl Counted {
    fn new(files: MemoryFiles) -> Self {
        Counted {
            files,
            reads: Mutex::new(HashMap::new()),
        }
    }

    fn reads(&self) -> HashMap<String, usize> {
        self.reads.lock().expect("the counts").clone()
    }
}

impl FileBytes for Counted {
    fn bytes(&self, path: &str) -> io::Result<Vec<u8>> {
        *self
            .reads
            .lock()
            .expect("the counts")
            .entry(path.to_owned())
            .or_default() += 1;
        self.files.bytes(path)
    }
}

/// A module written inside `src/lib.rs`, with its span and parent.
fn inline(stable_name: &str, parent: &str, first_line: u32, last_line: u32) -> PartFact {
    let mut module = part(stable_name, &MODULE, "src/lib.rs");
    module.code = Place::line("src/lib.rs", first_line);
    module.parent = Some(name(parent));
    module.span = Some(Span {
        path: "src/lib.rs".to_owned(),
        first_line,
        last_line,
    });
    module
}

fn owned(list: &[(&str, &[&str])]) -> BTreeMap<StableName, Vec<String>> {
    list.iter()
        .map(|(part, files)| (name(part), files.iter().map(|f| (*f).to_owned()).collect()))
        .collect()
}

/// The span hash of each part that has one.
fn span_hashes(parts: &[PartFact], bytes: &[u8]) -> BTreeMap<String, String> {
    let refs: Vec<&PartFact> = parts.iter().collect();
    let files = MemoryFiles::default().with("src/lib.rs", bytes);
    let owners = owned(&[("crate:a", &["src/lib.rs"])]);
    contents(&refs, &owners, &files)
        .expect("the contents")
        .into_iter()
        .filter_map(|content| content.span.map(|span| (content.part.to_string(), span)))
        .collect()
}

#[test]
fn two_modules_on_one_line_do_not_hide_each_other() {
    let bytes = b"//! A.\nmod a { } mod b { }\n";
    let parts = [
        part("crate:a", &CRATE, "Cargo.toml"),
        inline("module:a::a", "crate:a", 2, 2),
        inline("module:a::b", "crate:a", 2, 2),
    ];
    let line = sha256_hex(b"mod a { } mod b { }\n");
    let hashes = span_hashes(&parts, bytes);
    assert_eq!(hashes["module:a::a"], line);
    assert_eq!(hashes["module:a::b"], line);
}

#[test]
fn a_module_inside_a_module_on_one_line_is_left_out_of_its_span() {
    let bytes = b"//! A.\nmod a { mod b { } }\n";
    let parts = [
        part("crate:a", &CRATE, "Cargo.toml"),
        inline("module:a::a", "crate:a", 2, 2),
        inline("module:a::a::b", "module:a::a", 2, 2),
    ];
    let hashes = span_hashes(&parts, bytes);
    assert_eq!(hashes["module:a::a"], sha256_hex(b""));
    assert_eq!(
        hashes["module:a::a::b"],
        sha256_hex(b"mod a { mod b { } }\n")
    );
}

#[test]
fn only_the_descendants_are_left_out_at_any_depth() {
    let bytes = b"1\nmod a {\nmod b {\nmod c {\n}\n}\n}\nmod d {\n}\n";
    let parts = [
        part("crate:a", &CRATE, "Cargo.toml"),
        inline("module:a::a", "crate:a", 2, 7),
        inline("module:a::a::b", "module:a::a", 3, 6),
        inline("module:a::a::b::c", "module:a::a::b", 4, 5),
        // Not a descendant of a, though its span is inside the span of a.
        inline("module:a::d", "crate:a", 4, 4),
    ];
    let hashes = span_hashes(&parts, bytes);
    assert_eq!(hashes["module:a::a"], sha256_hex(b"mod a {\n}\n"));
    assert_eq!(hashes["module:a::a::b"], sha256_hex(b"mod b {\n}\n"));
    assert_eq!(hashes["module:a::a::b::c"], sha256_hex(b"mod c {\n}\n"));
}

#[test]
fn each_file_is_read_one_time() {
    let bytes = b"1\nmod a {\n}\nmod b {\n}\n";
    let parts = [
        part("crate:a", &CRATE, "Cargo.toml"),
        inline("module:a::a", "crate:a", 2, 3),
        inline("module:a::b", "crate:a", 4, 5),
    ];
    let refs: Vec<&PartFact> = parts.iter().collect();
    let files = Counted::new(
        MemoryFiles::default()
            .with("src/lib.rs", bytes)
            .with("Cargo.toml", b"[package]\n"),
    );
    let owners = owned(&[("crate:a", &["Cargo.toml", "src/lib.rs"])]);
    let made = contents(&refs, &owners, &files).expect("the contents");
    assert_eq!(made[0].files[1].sha256, sha256_hex(b"1\n"));
    assert_eq!(
        files.reads(),
        HashMap::from([("Cargo.toml".to_owned(), 1), ("src/lib.rs".to_owned(), 1)])
    );
}

#[test]
fn many_modules_written_inside_one_file_are_fast() {
    const COUNT: u32 = 2_000;
    let mut text = String::from("//! A.\n");
    // COUNT modules side by side, then COUNT modules each inside the one
    // before.
    for n in 0..COUNT {
        text.push_str(&format!("mod s{n} {{ }}\n"));
    }
    for n in 0..COUNT {
        text.push_str(&format!("mod n{n} {{\n"));
    }
    for _ in 0..COUNT {
        text.push_str("}\n");
    }
    let mut parts = vec![part("crate:a", &CRATE, "Cargo.toml")];
    for n in 0..COUNT {
        parts.push(inline(&format!("module:a::s{n}"), "crate:a", 2 + n, 2 + n));
    }
    let first = 2 + COUNT;
    let last = first + 2 * COUNT - 1;
    let mut parent = "crate:a".to_owned();
    for n in 0..COUNT {
        let module = format!("module:a::n{n}");
        parts.push(inline(&module, &parent, first + n, last - n));
        parent = module;
    }
    let start = Instant::now();
    let hashes = span_hashes(&parts, text.as_bytes());
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(hashes.len(), 2 * COUNT as usize);
    assert_eq!(hashes["module:a::n0"], sha256_hex(b"mod n0 {\n}\n"));
}

/// Files that give their bytes only as a stream: `bytes` fails.
struct StreamOnly(MemoryFiles);

impl FileBytes for StreamOnly {
    fn bytes(&self, _: &str) -> io::Result<Vec<u8>> {
        Err(io::Error::other("the whole file must not be read"))
    }

    fn each(&self, paths: &[&str], read: &mut ReadFile<'_>) -> Result<(), NotRead> {
        self.0.each(paths, read)
    }
}

#[test]
fn a_file_with_no_span_is_hashed_as_a_stream() {
    // 5 MiB that is not code, in a part with no span.
    let large: Vec<u8> = (0..5u32 << 20).map(|n| (n % 251) as u8).collect();
    let files = StreamOnly(MemoryFiles::default().with("data/blob.bin", &large));
    let parts = [part("crate:a", &CRATE, "Cargo.toml")];
    let refs: Vec<&PartFact> = parts.iter().collect();
    let made =
        contents(&refs, &owned(&[("crate:a", &["data/blob.bin"])]), &files).expect("the contents");
    assert_eq!(made[0].files[0].sha256, sha256_hex(&large));
}
