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

    /// A provider, a kernel, a plugin class and a route file are read in both
    /// ways: they are parsed one time (31f).
    fn both(&mut self, path: &str, source: &str) -> (PhpFile, Option<Script>) {
        PhpParser::both(self, source, has_calls(path))
    }
}

/// True for a code file or a configuration file whose calls the reader needs
/// too: a provider, a kernel, a plugin class or a route file.
fn has_calls(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    ["ServiceProvider.php", "Plugin.php"]
        .iter()
        .any(|end| name.ends_with(end))
        || matches!(name, "Kernel.php" | "Application.php")
        || path.ends_with("config/routes.php")
        || path.contains("config/routes/")
}
