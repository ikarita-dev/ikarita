use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ikarita_model::{ParseChannel, ParseServer, ParseStop, ReaderError};

use super::*;

/// The example of the pattern `net-http-route`.
fn root() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/examples/go-pattern-net-http-route/repo")
}

/// A channel that serves each request with the server of the reader, as
/// the parse child does, except that it stops on each request that reads
/// a file of `stops`.
struct Fake {
    server: GoServer,
    stops: Vec<&'static str>,
    requests: Arc<Mutex<Vec<(Request, Duration)>>>,
}

impl ParseChannel for Fake {
    fn ask(&mut self, request: &[u8], limit: Duration) -> Result<Vec<u8>, ParseStop> {
        let read: Request = serde_json::from_slice(request).expect("a request");
        let stops = read
            .files
            .iter()
            .any(|(path, refused)| !refused && self.stops.contains(&path.as_str()));
        self.requests.lock().expect("the list").push((read, limit));
        if stops {
            return Err(ParseStop::Stopped);
        }
        Ok(self.server.serve(request).reply)
    }
}

type Requests = Arc<Mutex<Vec<(Request, Duration)>>>;

fn packages(stops: Vec<&'static str>) -> (GoPackages, Requests) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let fake = Fake {
        server: GoServer::new(root()),
        stops,
        requests: Arc::clone(&requests),
    };
    (GoPackages::new(root(), Some(Box::new(fake))), requests)
}

/// The files of one package.
fn read(
    packages: &mut GoPackages,
    name: &str,
    built: &[String],
) -> Result<PackageFiles, ReaderError> {
    let mut all = packages.read_all(&[(name, built)])?;
    assert_eq!(all.len(), 1);
    Ok(all.remove(0))
}

fn api() -> Vec<String> {
    vec!["api/api.go".to_owned()]
}

#[test]
fn a_package_through_the_channel_gives_the_same_files_and_entry_points() {
    let (mut through, requests) = packages(Vec::new());
    let mut here = GoPackages::new(root(), None);
    let a = read(&mut through, "api", &api()).expect("the package");
    let b = read(&mut here, "api", &api()).expect("the package");
    assert_eq!(a, b);
    assert_eq!(a.content.len(), 1);
    assert!(!a.content[0].1.outline.functions.is_empty());
    let requests = requests.lock().expect("the list");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].1, Duration::from_secs(60));
}

#[test]
fn a_file_that_stops_the_child_is_refused_and_the_others_are_read() {
    // Two files of two packages, read as one package of name "": each
    // file is first sent alone, then the package without the file that
    // stops.
    let built = vec!["admin/admin.go".to_owned(), "api/api.go".to_owned()];
    let (mut packages, requests) = packages(vec!["admin/admin.go"]);
    let files = read(&mut packages, "", &built).expect("the package");
    assert_eq!(files.refused, ["admin/admin.go"]);
    assert_eq!(files.content.len(), 1);
    let requests = requests.lock().expect("the list");
    let sizes: Vec<(usize, Duration)> = requests
        .iter()
        .map(|(request, limit)| (request.files.len(), *limit))
        .collect();
    let minute = Duration::from_secs(60);
    assert_eq!(
        sizes,
        [(2, minute * 2), (1, minute), (1, minute), (2, minute)]
    );
    assert_eq!(
        requests[3].0.files,
        [
            ("admin/admin.go".to_owned(), true),
            ("api/api.go".to_owned(), false)
        ]
    );
}

#[test]
fn a_package_that_still_stops_has_each_file_refused() {
    let (mut packages, _) = packages(vec!["api/api.go"]);
    let files = read(&mut packages, "api", &api()).expect("the package");
    assert_eq!(files.refused, api());
    assert!(files.content.is_empty() && files.entry_points.is_empty());
}

/// A channel with one fixed answer.
struct Fixed(Result<Vec<u8>, ParseStop>);

impl ParseChannel for Fixed {
    fn ask(&mut self, _: &[u8], _: Duration) -> Result<Vec<u8>, ParseStop> {
        self.0.clone()
    }
}

#[test]
fn a_failed_child_a_reply_that_is_not_valid_and_a_read_error_stop_the_reader() {
    let failed = ParseStop::Failed {
        message: "the parse child did not start: x".to_owned(),
    };
    let mut packages = GoPackages::new(root(), Some(Box::new(Fixed(Err(failed)))));
    assert_eq!(
        read(&mut packages, "api", &api()),
        Err(ReaderError::Internal {
            message: "the parse child did not start: x".to_owned()
        })
    );
    let mut packages = GoPackages::new(root(), Some(Box::new(Fixed(Ok(b"[]".to_vec())))));
    assert!(matches!(
        read(&mut packages, "api", &api()),
        Err(ReaderError::Internal { message }) if message.contains("not valid")
    ));
    let mut here = GoPackages::new(root(), None);
    assert!(matches!(
        read(&mut here, "api", &["api/missing.go".to_owned()]),
        Err(ReaderError::ReadFailed { path, .. }) if path == "api/missing.go"
    ));
}

#[test]
fn the_server_counts_the_tokens_of_the_files() {
    let mut server = GoServer::new(root());
    let served = server.serve(br#"{"name":"api","files":[["api/api.go",false]]}"#);
    assert!(served.work > 20);
    let served = server.serve(br#"{"name":"api","files":[["api/api.go",true]]}"#);
    assert_eq!(served.work, 0);
    let reply: Result<PackageFiles, Failure> = serde_json::from_slice(&served.reply).expect("JSON");
    assert_eq!(reply.expect("files").refused, api());
}
