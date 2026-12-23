use ikarita_model::{CodeFiles, CodeParser, CodeServer, ReadOf};

use crate::parse::{PhpFile, PhpParser, Script};

/// The code files of one run of the reader (31a).
pub(crate) type PhpFiles = CodeFiles<PhpParser>;
/// What the parse gives for one file.
pub(crate) type Read = ReadOf<PhpParser>;
/// The side of the reader in its parse child.
pub(crate) type PhpServer = CodeServer<PhpParser>;

impl CodeParser for PhpParser {
    type File = PhpFile;
    type Script = Script;

    const LANGUAGE: &'static str = "PHP";

    fn new() -> Result<Self, String> {
        PhpParser::new()
    }

    fn code(&mut self, source: &str) -> PhpFile {
        PhpParser::code(self, source)
    }

    fn script(&mut self, source: &str) -> Script {
        PhpParser::script(self, source)
    }
}
