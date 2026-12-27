use std::thread;

use ikarita_model::ParseStop;

use super::{Added, BYTES_FOR_A_CHILD, LARGE, MOST};
use crate::child::first_line;
use crate::child::tests::{VERSION, child, replies, starts};
use crate::support::TempDir;

/// One test, because all the calls of this process share the count of the
/// added children.
#[test]
fn more_children_do_a_large_work_and_give_each_reply_at_its_place() {
    let cores = thread::available_parallelism().map_or(1, usize::from);
    let most = cores.min(MOST);
    let mut requests: Vec<String> = (0..400).map(|at| format!("r{at}")).collect();
    requests[7] = "bad".to_owned();
    let texts: Vec<&str> = requests.iter().map(String::as_str).collect();
    let check = |replies: Vec<Result<String, ParseStop>>| {
        for (request, reply) in requests.iter().zip(replies) {
            if request == "bad" {
                assert_eq!(reply, Err(ParseStop::Stopped));
            } else {
                assert_eq!(reply.as_ref(), Ok(request));
            }
        }
    };
    let body = "case $line in bad) exit 1;; esac; sleep 0.001; printf '+%s\\n' \"$line\"";
    let folder = TempDir::new();
    let mut channel = child(folder.path(), &first_line(VERSION), body);
    check(replies(&mut channel, &texts, 10_000));
    // `bad` needs two more children.
    // (A busy computer can start fewer children before the work is done.)
    let count = starts(folder.path());
    assert!((most.min(2) + 2..=most + 2).contains(&count), "{count}");

    // Only the first child can start: it does the work of the others.
    let folder = TempDir::new();
    let first = format!(
        "'$(mkdir one 2>/dev/null || echo other)'{}",
        first_line(VERSION)
    );
    let mut channel = child(folder.path(), &first, body);
    assert_eq!(replies(&mut channel, &["a"], 10), [Ok("a".to_owned())]);
    let few = vec!["a"; 100];
    let some = replies(&mut channel, &few, 10_000);
    assert!(some.iter().all(|reply| reply.as_deref() == Ok("a")));
    let count = starts(folder.path());
    assert!((most.min(2)..=4).contains(&count), "{count}");

    // A small work, and large files, have one child.
    for (count, bytes) in [(10, 10_000), (20, LARGE)] {
        let folder = TempDir::new();
        let mut channel = child(
            folder.path(),
            &first_line(VERSION),
            "printf '+%s\\n' \"$line\"",
        );
        assert_eq!(replies(&mut channel, &few[..count], bytes).len(), count);
        assert_eq!(starts(folder.path()), 1);
    }

    // The count of all the readers has one limit, and it is given back.
    let one = Added::for_work(u64::MAX);
    let two = Added::for_work(u64::MAX);
    assert_eq!((one.0, two.0), (most - 1, 0));
    drop(one);
    assert_eq!(Added::for_work(BYTES_FOR_A_CHILD).0, 1.min(most - 1));
}
