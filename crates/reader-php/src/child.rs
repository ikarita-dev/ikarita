use ikarita_model::{CodeFiles, CodeParser, CodeRead, CodeServer};

use crate::parse::{PhpFile, PhpParser};

/// The code files of one run of the reader (31a).
pub(crate) type PhpFiles = CodeFiles<PhpParser>;
/// What the parse gives for one file.
pub(crate) type Read = CodeRead<PhpFile>;
/// The side of the reader in its parse child.
pub(crate) type PhpServer = CodeServer<PhpParser>;

impl CodeParser for PhpParser {
    type File = PhpFile;

    const LANGUAGE: &'static str = "PHP";

    fn new() -> Result<Self, String> {
        PhpParser::new()
    }

    fn code(&mut self, source: &str) -> PhpFile {
        PhpParser::code(self, source)
    }
}
