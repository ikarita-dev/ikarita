//! The requests of the reader (03e, 27a): it gives the same facts when the
//! replies come in another order, and a file that stops a child costs only
//! itself.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ikarita_model::{Facts, Give, ParseChannel, ParseServer as _, ParseStop, ParseUnit};

use super::{RbFiles, RbServer, Request};

/// A channel that serves each request with the server of the reader, as
/// the parse child does, except that it stops on each request that holds
/// a file of `stops`.
struct Fake {
    server: RbServer,
    stops: Vec<String>,
    requests: Requests,
}

type Requests = Arc<Mutex<Vec<String>>>;

impl ParseChannel for Fake {
    fn ask(&mut self, request: &[u8], _: Duration) -> Result<Vec<u8>, ParseStop> {
        let read: Request = serde_json::from_slice(request).expect("a request");
        let stops = self.stops.contains(&read.path);
        self.requests.lock().expect("the list").push(read.path);
        if stops {
            return Err(ParseStop::Stopped);
        }
        Ok(self.server.serve(request).reply)
    }

    fn ask_all(&mut self, units: &[ParseUnit], give: &mut Give) {
        for (at, unit) in units.iter().enumerate().rev() {
            give(at, self.ask(&unit.request, Duration::from_secs(60)));
        }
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

/// The facts of the tree through a fake channel, and the paths of the
/// requests.
fn read(root: &Path, stops: &[&str]) -> (Facts, Vec<String>) {
    let requests = Requests::default();
    let fake = Fake {
        server: RbServer::new(root.to_owned()),
        stops: stops.iter().map(|path| (*path).to_owned()).collect(),
        requests: Arc::clone(&requests),
    };
    let mut files = RbFiles::new(root.to_owned(), Some(Box::new(fake)));
    let facts = crate::read_files(&tree(root), &mut files).expect("the facts");
    let requests = requests.lock().expect("the list").clone();
    (facts, requests)
}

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
fn each_example_has_the_same_facts_in_this_process_and_through_a_channel() {
    let list = examples();
    assert!(list.len() >= 12, "{list:?}");
    for root in list {
        let mut here = RbFiles::new(root.clone(), None);
        let one = crate::read_files(&tree(&root), &mut here).expect("the facts");
        let (many, _) = read(&root, &[]);
        assert_eq!(one, many, "{}", root.display());
    }
}

#[test]
fn a_file_that_stops_the_child_costs_only_itself() {
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/examples/ruby-rails-shop/repo");
    let bad = "app/models/order.rb";
    let (clean, all) = read(&root, &[]);
    let (facts, requests) = read(&root, &[bad]);
    assert_ne!(clean, facts);
    assert_eq!(requests.iter().filter(|path| *path == bad).count(), 1);
    // Each other file is asked as before.
    assert_eq!(all, requests);
}
