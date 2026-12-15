//! Locks the bytes of standard input with the lock of the tool (14d), for
//! the test of the unlock in the browser (14d, "Tests", 3). It writes the
//! locked bytes to the file of its one argument, and prints the key as in
//! a link. Only the tests run it.

use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(out) = std::env::args_os().nth(1) else {
        eprintln!("usage: lock <file of the locked bytes> < plain text");
        return ExitCode::from(2);
    };
    let mut plain = Vec::new();
    if let Err(error) = std::io::stdin().read_to_end(&mut plain) {
        eprintln!("lock: standard input: {error}");
        return ExitCode::FAILURE;
    }
    let locked = match ikarita_share::lock(&plain) {
        Ok(locked) => locked,
        Err(error) => {
            eprintln!("lock: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = std::fs::write(&out, &locked.bytes) {
        eprintln!("lock: {}: {error}", out.to_string_lossy());
        return ExitCode::FAILURE;
    }
    println!("{}", locked.key.text());
    ExitCode::SUCCESS
}
