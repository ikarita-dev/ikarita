//! The search of a program by the texts that git runs with `sh` (11b): the
//! hook scripts, the line of a hook manager and the merge driver. A folder
//! of the `PATH` that is empty or relative names a folder of the repository,
//! so a file of the repository could run as the tool at each commit. The
//! texts take it out first, as `ikarita_exec::find_program` does. The result
//! of `command -v` is no help: some shells make it absolute.

/// The commands for `sh` that leave only the absolute folders in the `PATH`.
/// They start no program, and hold no `'` and no `%`. With no such folder,
/// the `PATH` is `/`: an empty one names the current folder.
pub const ONLY_ABSOLUTE: &str = "folders=; IFS=:; for folder in $PATH; do case \"$folder\" in /*) folders=\"${folders:+$folders:}$folder\";; esac; done; unset IFS; PATH=\"${folders:-/}\"";

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use super::ONLY_ABSOLUTE;

    fn cleaned(shell: &str, path: &str) -> String {
        let text = format!("{ONLY_ABSOLUTE}; echo \"$PATH\"");
        let done = ikarita_exec::Call::new(shell, Path::new("/"), Duration::from_secs(20))
            .env_clear()
            .env("PATH", path)
            .args(["-e", "-c", &text])
            .run()
            .expect("a shell");
        assert!(done.success(), "{shell}");
        String::from_utf8_lossy(&done.stdout).trim_end().to_owned()
    }

    #[test]
    fn only_the_absolute_folders_stay_in_each_shell() {
        let shells = ["/bin/sh", "/bin/dash", "/bin/bash", "/bin/ksh"];
        for shell in shells.iter().filter(|shell| Path::new(shell).exists()) {
            for (path, left) in [
                ("/usr/bin:/a b:/bin", "/usr/bin:/a b:/bin"),
                ("./x:/usr/bin::y/z:.:/bin:", "/usr/bin:/bin"),
                ("node_modules/.bin", "/"),
                ("", "/"),
            ] {
                assert_eq!(cleaned(shell, path), left, "{shell} {path}");
            }
        }
    }
}
