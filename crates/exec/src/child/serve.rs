//! The parse child, on the side of the child (03e, "The parse child"): it
//! limits its own memory where the system enforces it, writes its first
//! line, serves the requests of one reader one at a time, and ends after
//! the reply in which its work reaches `CHILD_WORK`.

use std::io::{self, BufRead, Write};

use ikarita_model::{CHILD_WORK, ParseServer, on_large_stack};

use sha2::{Digest, Sha256};

use super::first_line;

/// The most memory of a parse child on Linux: the address space, which
/// holds the stack of 1 GiB of the Rust reader, the stack of 256 MiB of
/// the Go reader, and about 1 GB for a file of 2 000 000 tokens (03e).
pub const MEMORY: u64 = 4 << 30;

/// Serves the requests from `input` with the server and writes the
/// replies to `output`, until the end of the input or of the work of the
/// child. `test` is the value of the variable of the tests (03e). Gives
/// the exit code of the child.
pub fn serve(
    mut server: Box<dyn ParseServer>,
    version: &str,
    test: Option<&str>,
    input: &mut (dyn BufRead + Send),
    output: &mut (dyn Write + Send),
) -> i32 {
    limit_memory();
    let stack = server.stack();
    let served = on_large_stack("parse-child", stack, || {
        serve_all(server.as_mut(), version, test, input, output)
    });
    match served {
        Ok(Ok(())) => 0,
        _ => 1,
    }
}

fn serve_all(
    server: &mut dyn ParseServer,
    version: &str,
    test: Option<&str>,
    input: &mut (dyn BufRead + Send),
    output: &mut (dyn Write + Send),
) -> io::Result<()> {
    writeln!(output, "{}", first_line(version))?;
    output.flush()?;
    let mut work = 0_usize;
    let mut request = Vec::new();
    loop {
        request.clear();
        if input.read_until(b'\n', &mut request)? == 0 {
            return Ok(());
        }
        if request.last() == Some(&b'\n') {
            request.pop();
        }
        act_for_test(test, &request);
        let served = server.serve(&request);
        work = work.saturating_add(served.work);
        let ends = work >= CHILD_WORK;
        output.write_all(if ends { b"." } else { b"+" })?;
        if let Some(bytes) = &served.source {
            output.write_all(b"#")?;
            for byte in Sha256::digest(bytes) {
                write!(output, "{byte:02x}")?;
            }
            output.write_all(b" ")?;
        }
        output.write_all(&served.reply)?;
        output.write_all(b"\n")?;
        output.flush()?;
        if ends {
            return Ok(());
        }
    }
}

/// The acts of the variable of the tests: `abort:<text>`, `hang:<text>`
/// or `memory:<text>`, for a request that holds the text (03e).
fn act_for_test(test: Option<&str>, request: &[u8]) {
    let Some((act, text)) = test.and_then(|test| test.split_once(':')) else {
        return;
    };
    let holds = !text.is_empty()
        && request
            .windows(text.len())
            .any(|window| window == text.as_bytes());
    if !holds {
        return;
    }
    match act {
        "abort" => std::process::abort(),
        "hang" => loop {
            std::thread::sleep(std::time::Duration::from_secs(3600));
        },
        // More than the limit of the memory: on Linux the allocation
        // fails and the child stops.
        "memory" => {
            let size = usize::try_from(MEMORY * 2).unwrap_or(usize::MAX);
            let block: Vec<u8> = Vec::with_capacity(size);
            std::hint::black_box(&block);
        }
        _ => {}
    }
}

/// Limits the address space of the child on Linux (03e). macOS refuses a
/// limit of the address space or of the data (`EINVAL`, measured on
/// macOS 27.2) and does not enforce one, so the child there has no limit
/// of memory: it ends after its work, and the system takes its memory
/// back.
fn limit_memory() {
    #[cfg(target_os = "linux")]
    {
        use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
        let now = getrlimit(Resource::As);
        let wanted = now.maximum.map_or(MEMORY, |maximum| maximum.min(MEMORY));
        let _ = setrlimit(
            Resource::As,
            Rlimit {
                current: Some(wanted),
                maximum: now.maximum,
            },
        );
    }
}
