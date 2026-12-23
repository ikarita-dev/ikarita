//! The requests of many files (03e, 27a; D490): the reader gives the same
//! facts with one file in each request, and a file that stops a child
//! costs only itself.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ikarita_model::{Facts, ParseBound as Bound, ParseChannel, ParseServer as _, ParseStop};

use super::{RbFiles, RbServer, Request};

/// A channel that serves each request with the server of the reader, as
/// the parse child does, except that it stops on each request that holds
/// a file of `stops`.
struct Fake {
    server: RbServer,
    stops: Vec<String>,
    requests: Requests,
}

type Requests = Arc<Mutex<Vec<(Vec<String>, Duration)>>>;

impl ParseChannel for Fake {
    fn ask(&mut self, request: &[u8], limit: Duration) -> Result<Vec<u8>, ParseStop> {
        let read: Request = serde_json::from_slice(request).expect("a request");
        let paths: Vec<String> = read.files.into_iter().map(|(path, _)| path).collect();
        let stops = paths.iter().any(|path| self.stops.contains(path));
        self.requests.lock().expect("the list").push((paths, limit));
        if stops {
            return Err(ParseStop::Stopped);
        }
        Ok(self.server.serve(request).reply)
    }
}

/// The files of a folder, from the folder, sorted.
fn tree(root: &Path) -> Vec<String> {
    fn walk(root: &Path, at: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(at).expect("a folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let relative = path.strip_prefix(root).expect("below the root");
                out.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

/// The facts of the tree through a fake channel with the bound, and the
/// requests.
fn read(root: &Path, bound: Bound, stops: &[&str]) -> (Facts, Vec<(Vec<String>, Duration)>) {
    let requests = Requests::default();
    let fake = Fake {
        server: RbServer::new(root.to_owned()),
        stops: stops.iter().map(|path| (*path).to_owned()).collect(),
        requests: Arc::clone(&requests),
    };
    let mut files = RbFiles::new(root.to_owned(), Some(Box::new(fake)));
    files.bound = bound;
    let facts = crate::read_files(&tree(root), &mut files).expect("the facts");
    let requests = requests.lock().expect("the list").clone();
    (facts, requests)
}

const ONE: Bound = Bound { files: 1, bytes: 0 };

fn examples() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/examples");
    let mut list: Vec<PathBuf> = std::fs::read_dir(&folder)
        .expect("the examples")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            name.starts_with("ruby-") || name == "services-ruby"
        })
        .map(|path| path.join("repo"))
        .collect();
    list.sort();
    list
}

#[test]
fn each_example_has_the_same_facts_with_one_file_in_each_request() {
    let list = examples();
    assert!(list.len() >= 12, "{list:?}");
    for root in list {
        let (one, singles) = read(&root, ONE, &[]);
        let (many, batches) = read(&root, Bound::DEFAULT, &[]);
        assert_eq!(one, many, "{}", root.display());
        assert!(singles.iter().all(|(paths, _)| paths.len() == 1));
        assert!(batches.len() <= singles.len(), "{}", root.display());
        for (paths, limit) in &batches {
            let files = u64::try_from(paths.len()).expect("a count");
            assert_eq!(*limit, Duration::from_secs(60 * files));
        }
    }
}

#[test]
fn a_file_that_stops_the_child_in_a_request_costs_only_itself() {
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/examples/ruby-rails-shop/repo");
    let bad = "app/models/order.rb";
    let (clean, _) = read(&root, Bound::DEFAULT, &[]);
    let (one, _) = read(&root, ONE, &[bad]);
    let (many, requests) = read(&root, Bound::DEFAULT, &[bad]);
    assert_eq!(one, many);
    assert_ne!(clean, many);
    // The request that holds the file stops; each of its files is then
    // sent alone, and only the file stops again.
    let at = requests
        .iter()
        .position(|(paths, _)| paths.len() > 1 && paths.iter().any(|path| path == bad))
        .expect("a request of many files with the file");
    let batch = &requests[at].0;
    let alone: Vec<&Vec<String>> = requests[at + 1..at + 1 + batch.len()]
        .iter()
        .map(|(paths, _)| paths)
        .collect();
    let expected: Vec<Vec<String>> = batch.iter().map(|path| vec![path.clone()]).collect();
    assert_eq!(alone, expected.iter().collect::<Vec<_>>());
    assert_eq!(
        requests
            .iter()
            .filter(|(paths, _)| paths.iter().any(|path| path == bad))
            .count(),
        2
    );
}

#[test]
fn a_request_holds_at_most_its_count_of_files_and_its_bytes() {
    let sizes = [100, 100, 300, 50, 50, 50, 1_000, 10];
    let bound = Bound {
        files: 3,
        bytes: 250,
    };
    // A file over the bytes is alone; the count ends a request too.
    assert_eq!(bound.split(&sizes), [0..2, 2..3, 3..6, 6..7, 7..8]);
    assert_eq!(ONE.split(&sizes[..3]), [0..1, 1..2, 2..3]);
    assert!(Bound::DEFAULT.split(&[]).is_empty());
}
