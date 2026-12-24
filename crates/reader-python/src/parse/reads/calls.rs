use tree_sitter::Node;

use super::super::collect::Collector;
use super::super::names::Names;
use super::super::{arguments, fixed_text};

/// The functions whose first argument is a path that they read, by their
/// full name.
const FUNCTIONS: [&str; 17] = [
    "open",
    "io.open",
    "codecs.open",
    "aiofiles.open",
    "os.listdir",
    "os.scandir",
    "os.walk",
    "glob.glob",
    "glob.iglob",
    "joblib.load",
    "torch.load",
    "numpy.load",
    "safetensors.torch.load_file",
    "safetensors.numpy.load_file",
    "onnxruntime.InferenceSession",
    "PIL.Image.open",
    "jinja2.FileSystemLoader",
];
/// The functions of pandas and polars.
const TABLES: [&str; 9] = [
    "read_csv",
    "read_parquet",
    "read_json",
    "read_excel",
    "read_table",
    "read_feather",
    "read_pickle",
    "scan_csv",
    "scan_parquet",
];
/// The methods of a path.
const METHODS: [&str; 6] = [
    "read_text",
    "read_bytes",
    "open",
    "iterdir",
    "glob",
    "rglob",
];

/// The words before `(` of the calls that can read a file.
const WORDS: [&str; 14] = [
    "open",
    "listdir",
    "scandir",
    "walk",
    "glob",
    "iglob",
    "rglob",
    "iterdir",
    "read_text",
    "read_bytes",
    "load_file",
    "load_dataset",
    "from_pretrained",
    "InferenceSession",
];

/// True when the text of a file can hold one of the calls: one look at the
/// word before each `(`.
pub(in crate::parse) fn has_read(source: &str) -> bool {
    let bytes = source.as_bytes();
    let loads = ["joblib", "torch", "numpy"]
        .iter()
        .any(|name| source.contains(name));
    source.match_indices('(').any(|(at, _)| {
        let word = bytes[..at]
            .iter()
            .rev()
            .take_while(|byte| byte.is_ascii_alphanumeric() || **byte == b'_')
            .count();
        let word = &source[at - word..at];
        WORDS.contains(&word)
            || TABLES.contains(&word)
            || word == "FileSystemLoader"
            || (loads && word == "load")
    })
}

/// True for the last word of a call that can read a file.
fn can_read(word: &str) -> bool {
    WORDS.contains(&word) || TABLES.contains(&word) || matches!(word, "load" | "FileSystemLoader")
}

/// The path that a call reads; true for a function that always reads a
/// file. A file that the code opens to write is no read.
pub(super) fn argument<'t>(
    collector: &Collector<'t, '_>,
    names: &Names,
    call: Node<'t>,
) -> Option<(bool, Node<'t>)> {
    let source = collector.source;
    let function = call.child_by_field_name("function")?;
    let last = collector.called(call);
    if !can_read(last) {
        return None;
    }
    let given = arguments(call, source);
    let full = names.full(function, source).unwrap_or_default();
    let mode = |at: usize| {
        let mode = given.at(at, &["mode"]);
        mode.is_none_or(|mode| {
            fixed_text(mode, source).is_some_and(|mode| !mode.contains(['w', 'a', 'x', '+']))
        })
    };
    if FUNCTIONS.contains(&full.as_str()) {
        let first = given.at(0, &["file", "path", "top", "filename"])?;
        let opens = full.ends_with("open") && !full.starts_with("PIL");
        return (!opens || mode(1)).then_some((true, first));
    }
    let library = full.split('.').next().unwrap_or_default();
    if TABLES.contains(&last) && matches!(library, "pandas" | "polars") {
        return Some((
            true,
            given.at(0, &["filepath_or_buffer", "path", "io", "source"])?,
        ));
    }
    match last {
        "load_dataset" => return Some((false, given.of(&["data_files", "data_dir"])?)),
        "from_pretrained" => {
            let first = given.plain.first().copied()?;
            let name = fixed_text(first, source);
            let local = name.is_none_or(|name| name.starts_with('.'));
            return local.then_some((false, first));
        }
        _ => {}
    }
    // A method of a path: `(HERE / "a.md").read_text()`.
    let object = function.child_by_field_name("object")?;
    (METHODS.contains(&last) && (last != "open" || mode(0))).then_some((false, object))
}
