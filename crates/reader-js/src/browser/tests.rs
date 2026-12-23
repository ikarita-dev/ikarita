//! The scripts of a package that only builds browser code (D423).

use super::{Command, command, only_builds};

fn scripts(list: &[&str]) -> Vec<String> {
    list.iter().map(|text| (*text).to_owned()).collect()
}

#[test]
fn a_build_tool_a_test_and_a_call_of_a_script_are_no_program() {
    assert_eq!(
        command(
            "esbuild app/javascript/*.* --bundle --outdir=app/assets/builds",
            false
        ),
        Command::Build
    );
    assert_eq!(
        command("bin/rails tailwindcss:build", false),
        Command::Build
    );
    assert_eq!(
        command(
            "NODE_ENV=production npx tailwindcss -i in.css -o out.css",
            false
        ),
        Command::Build
    );
    assert_eq!(
        command("pnpm exec esbuild app/javascript/application.js", false),
        Command::Build
    );
    assert_eq!(
        command("node --test test/javascript/**/*.test.mjs", false),
        Command::Other
    );
    assert_eq!(command("pnpm run build", false), Command::Other);
    assert_eq!(command("yarn build:css", false), Command::Other);
    assert_eq!(command("vitest run", false), Command::Other);
}

#[test]
fn a_server_or_an_agent_is_a_program() {
    assert_eq!(command("node server.js", false), Command::Program);
    assert_eq!(
        command(
            "node --import ./env.mjs node_modules/eve/bin/eve.js start",
            false
        ),
        Command::Program
    );
    assert_eq!(command("eve build", false), Command::Program);
    assert_eq!(command("tsx watch src/index.ts", false), Command::Program);
}

#[test]
fn the_scripts_only_build_when_one_builds_and_none_starts_a_program() {
    let rails = scripts(&[
        "esbuild app/javascript/*.* --bundle --sourcemap --format=esm --outdir=app/assets/builds",
        "tailwindcss -i ./app/assets/stylesheets/application.tailwind.css -o ./app/assets/builds/application.css",
        "node --test test/javascript/**/*.test.mjs",
    ]);
    assert!(only_builds(&rails, false));
    assert!(!only_builds(
        &scripts(&["node --test test/a.test.mjs"]),
        false
    ));
    assert!(!only_builds(&scripts(&[]), false));
    let agent = scripts(&[
        "esbuild app/javascript/*.*",
        "node agent/main.js && echo done",
    ]);
    assert!(!only_builds(&agent, false));
}

#[test]
fn the_tools_of_a_backend_build_only_with_a_host() {
    for text in [
        "vite build",
        "vp dev",
        "mix --production",
        "encore dev --watch",
    ] {
        assert_eq!(command(text, false), Command::Program, "{text}");
        assert_eq!(command(text, true), Command::Build, "{text}");
    }
}

#[test]
fn the_browser_code_of_an_import_map() {
    use super::importmap_folder;
    let folder = |path| importmap_folder(path);
    assert_eq!(
        folder("config/importmap.rb").as_deref(),
        Some("app/javascript")
    );
    assert_eq!(folder("api/importmap.php").as_deref(), Some("api/assets"));
    assert_eq!(folder("my-importmap.php"), None);
}
