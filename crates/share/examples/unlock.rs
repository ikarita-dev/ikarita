//! Unlocks a file of locked bytes with the unlock of the tool (14d), for
//! the test of the lock in the browser (14d, "Tests", 8): the bytes that
//! the button `Share` of a page locks open with the code of the tool. It
//! prints the plain text. Only the tests run it.

use std::io::Write;
use std::process::ExitCode;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [file, key_text] = args.as_slice() else {
        eprintln!("usage: unlock <file of the locked bytes> <key text of a link>");
        return ExitCode::from(2);
    };
    let locked = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("unlock: {file}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let Some(key) = URL_SAFE_NO_PAD
        .decode(key_text)
        .ok()
        .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok())
        .map(ikarita_share::Key::from_bytes)
    else {
        eprintln!("unlock: the key is not 43 characters of base64url");
        return ExitCode::FAILURE;
    };
    match ikarita_share::unlock(&locked, &key) {
        Ok(plain) => {
            if std::io::stdout().write_all(&plain).is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("unlock: {error}");
            ExitCode::FAILURE
        }
    }
}
