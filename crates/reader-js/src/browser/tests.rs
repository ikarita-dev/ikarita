//! The scripts of a package that only builds browser code (D423).

use super::{Command, command, only_builds};

fn scripts(list: &[&str]) -> Vec<String> {
    list.iter().map(|text| (*text).to_owned()).collect()
}

#[test]
fn a_build_tool_a_test_and_a_call_of_a_script_are_no_program() {
    assert_eq!(
        command("esbuild app/javascript/*.* --bundle --outdir=app/assets/builds"),
        Command::Build
    );
    assert_eq!(command("bin/rails tailwindcss:build"), Command::Build);
    assert_eq!(
        command("NODE_ENV=production npx tailwindcss -i in.css -o out.css"),
        Command::Build
    );
    assert_eq!(
        command("pnpm exec esbuild app/javascript/application.js"),
        Command::Build
    );
    assert_eq!(
        command("node --test test/javascript/**/*.test.mjs"),
        Command::Other
    );
    assert_eq!(command("pnpm run build"), Command::Other);
    assert_eq!(command("yarn build:css"), Command::Other);
    assert_eq!(command("vitest run"), Command::Other);
}

#[test]
fn a_server_or_an_agent_is_a_program() {
    assert_eq!(command("node server.js"), Command::Program);
    assert_eq!(
        command("node --import ./env.mjs node_modules/eve/bin/eve.js start"),
        Command::Program
    );
    assert_eq!(command("eve build"), Command::Program);
    assert_eq!(command("tsx watch src/index.ts"), Command::Program);
}

#[test]
fn the_scripts_only_build_when_one_builds_and_none_starts_a_program() {
    let rails = scripts(&[
        "esbuild app/javascript/*.* --bundle --sourcemap --format=esm --outdir=app/assets/builds",
        "tailwindcss -i ./app/assets/stylesheets/application.tailwind.css -o ./app/assets/builds/application.css",
        "node --test test/javascript/**/*.test.mjs",
    ]);
    assert!(only_builds(&rails));
    assert!(!only_builds(&scripts(&["node --test test/a.test.mjs"])));
    assert!(!only_builds(&scripts(&[])));
    let agent = scripts(&[
        "esbuild app/javascript/*.*",
        "node agent/main.js && echo done",
    ]);
    assert!(!only_builds(&agent));
}
