//! One output pipe of a program: its bytes so far, and the pipe until it
//! closes.

use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

/// The most bytes of one read.
const BUFFER: usize = 64 * 1024;

/// The standard output or the standard error of a running program.
pub struct Pipe {
    open: Option<File>,
    bytes: Vec<u8>,
}

impl Pipe {
    pub fn new(pipe: Option<impl Into<OwnedFd>>) -> Self {
        Pipe {
            open: pipe.map(|pipe| File::from(pipe.into())),
            bytes: Vec::new(),
        }
    }

    /// The pipe, while it is open.
    pub fn fd(&self) -> Option<BorrowedFd<'_>> {
        self.open.as_ref().map(AsFd::as_fd)
    }

    pub fn is_closed(&self) -> bool {
        self.open.is_none()
    }

    /// Reads once from a pipe that `poll` gave as ready, so the read does
    /// not wait. The end of the pipe closes it.
    pub fn read_once(&mut self) -> io::Result<()> {
        let Some(pipe) = &mut self.open else {
            return Ok(());
        };
        let mut buffer = [0_u8; BUFFER];
        match pipe.read(&mut buffer) {
            Ok(0) => self.open = None,
            Ok(count) => self.bytes.extend_from_slice(&buffer[..count]),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
        Ok(())
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}
