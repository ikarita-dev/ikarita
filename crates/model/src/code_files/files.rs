use std::collections::HashMap;
use std::io::Read as _;
use std::path::PathBuf;

use super::{CODE_LIMIT, CodeParser, CodeRead, CodeServer, Failure, Request};
use crate::parse::{ParseChannel, ParseServer as _, ParseStop, time_limit};
use crate::parse_bound::ParseBound;
use crate::runner::ReaderError;

/// The files of one run of the reader: each code file is parsed one time,
/// with many files in each request to the parse child (D490).
pub struct CodeFiles<P: CodeParser> {
    channel: Option<Box<dyn ParseChannel>>,
    here: CodeServer<P>,
    /// The texts of the files of a unit test, in place of the disk.
    memory: Option<HashMap<String, Vec<u8>>>,
    done: HashMap<String, CodeRead<P::File>>,
    /// The most files and bytes of one request.
    pub bound: ParseBound,
}

impl<P: CodeParser> CodeFiles<P> {
    /// The files below the folder, parsed by the child of the channel; with
    /// no channel, here.
    #[must_use]
    pub fn new(root: PathBuf, channel: Option<Box<dyn ParseChannel>>) -> Self {
        CodeFiles {
            channel,
            here: CodeServer::new(root),
            memory: None,
            done: HashMap::new(),
            bound: ParseBound::DEFAULT,
        }
    }

    /// The files of a unit test of a reader: the texts in memory, parsed
    /// here.
    #[must_use]
    pub fn in_memory(files: &[(&str, &str)]) -> Self {
        let mut this = CodeFiles::new(PathBuf::from("."), None);
        this.memory = Some(
            files
                .iter()
                .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
                .collect(),
        );
        this
    }

    /// The bytes of a file that the reader reads as data, at most `limit`
    /// and one more.
    ///
    /// # Errors
    ///
    /// `ReadFailed` when the system does not give the file.
    pub fn bytes(&self, path: &str, limit: usize) -> Result<Vec<u8>, ReaderError> {
        if let Some(memory) = &self.memory {
            return Ok(memory.get(path).cloned().unwrap_or_default());
        }
        let mut bytes = Vec::new();
        let most = u64::try_from(limit).map_or(u64::MAX, |limit| limit.saturating_add(1));
        std::fs::File::open(self.here.root.join(path))
            .and_then(|file| file.take(most).read_to_end(&mut bytes))
            .map_err(|error| ReaderError::ReadFailed {
                path: path.to_owned(),
                message: error.to_string(),
            })?;
        Ok(bytes)
    }

    /// Parses the files that are not parsed yet, in their order.
    ///
    /// # Errors
    ///
    /// `ReadFailed` for the first file that cannot be read; `Internal` when
    /// a child fails.
    pub fn read_all<'p>(
        &mut self,
        paths: impl IntoIterator<Item = &'p String>,
    ) -> Result<(), ReaderError> {
        let mut todo: Vec<String> = paths
            .into_iter()
            .filter(|path| !self.done.contains_key(*path))
            .cloned()
            .collect();
        todo.dedup();
        let sizes: Vec<u64> = todo.iter().map(|path| self.size(path)).collect();
        for range in self.bound.split(&sizes) {
            self.parse(&todo[range])?;
        }
        Ok(())
    }

    /// The reply of a code file that is already parsed.
    #[must_use]
    pub fn reply(&self, path: &str) -> Option<&CodeRead<P::File>> {
        self.done.get(path)
    }

    /// The facts of a code file that is already parsed.
    #[must_use]
    pub fn code(&self, path: &str) -> Option<&P::File> {
        match self.reply(path) {
            Some(CodeRead::Code { file, .. }) => Some(file),
            _ => None,
        }
    }

    /// The bytes of a file on the disk; 0 when the system does not give it
    /// (the child then says why).
    fn size(&self, path: &str) -> u64 {
        if self.memory.is_some() {
            return 0;
        }
        std::fs::metadata(self.here.root.join(path))
            .map_or(0, |meta| meta.len().min(CODE_LIMIT + 1))
    }

    /// Parses the files of one request. When the child stops, each file
    /// goes again alone: a file that stops a child alone is refused (D163).
    fn parse(&mut self, files: &[String]) -> Result<(), ReaderError> {
        let reads = match self.ask(files)? {
            Some(reads) => reads,
            None if files.len() == 1 => vec![CodeRead::Refused],
            None => {
                for file in files {
                    self.parse(std::slice::from_ref(file))?;
                }
                return Ok(());
            }
        };
        if reads.len() != files.len() {
            return Err(internal(format!(
                "the parse child of the {} reader gave a reply with another count of files",
                P::LANGUAGE
            )));
        }
        self.done.extend(files.iter().cloned().zip(reads));
        Ok(())
    }

    /// One request; `None` when its child stopped.
    fn ask(&mut self, files: &[String]) -> Result<Option<Vec<CodeRead<P::File>>>, ReaderError> {
        if let Some(memory) = &self.memory {
            let mut reads = Vec::with_capacity(files.len());
            for path in files {
                let bytes = memory.get(path).cloned().unwrap_or_default();
                reads.push(self.here.content(&bytes).0?);
            }
            return Ok(Some(reads));
        }
        let request = serde_json::to_vec(&Request {
            files: files.to_vec(),
        })
        .map_err(internal)?;
        let reply = match &mut self.channel {
            None => self.here.serve(&request).reply,
            Some(channel) => match channel.ask(&request, time_limit(files.len())) {
                Ok(reply) => reply,
                Err(ParseStop::Stopped) => return Ok(None),
                Err(ParseStop::Failed { message }) => {
                    return Err(ReaderError::Internal { message });
                }
            },
        };
        let reply: Result<Vec<CodeRead<P::File>>, Failure> = serde_json::from_slice(&reply)
            .map_err(|error| {
                internal(format!(
                    "the parse child of the {} reader gave a reply that is not valid: {error}",
                    P::LANGUAGE
                ))
            })?;
        reply.map(Some).map_err(ReaderError::from)
    }
}

fn internal(error: impl ToString) -> ReaderError {
    ReaderError::Internal {
        message: error.to_string(),
    }
}
