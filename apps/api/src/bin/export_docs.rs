use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root exists")
}

fn write_or_check(path: &Path, contents: &str, check: bool) -> Result<(), String> {
    if check {
        let existing = fs::read_to_string(path).map_err(|err| {
            format!(
                "missing generated file {}: {err}\nRun `make docs-api` and commit the result.",
                path.display()
            )
        })?;
        if existing != contents {
            return Err(format!(
                "stale generated file {}\nRun `make docs-api` and commit the result.",
                path.display()
            ));
        }
        return Ok(());
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            format!("failed to create {}: {err}", parent.display())
        })?;
    }
    fs::write(path, contents)
        .map_err(|err| format!("failed to write {}: {err}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(())
}

fn main() -> ExitCode {
    let check = env::args().any(|arg| arg == "--check");
    let root = workspace_root();
    let openapi_path = root.join("docs/generated/openapi.json");
    let schema_path = root.join("docs/generated/schema.graphql");
    let checked_in_schema = root.join("apps/api/schema.graphql");

    let openapi_json = match serde_json::to_string_pretty(&api::openapi_spec()) {
        Ok(mut json) => {
            json.push('\n');
            json
        }
        Err(err) => {
            eprintln!("failed to serialize OpenAPI: {err}");
            return ExitCode::FAILURE;
        }
    };

    let mut graphql_sdl = api::graphql::graphql_sdl();
    if !graphql_sdl.ends_with('\n') {
        graphql_sdl.push('\n');
    }

    let results = [
        write_or_check(&openapi_path, &openapi_json, check),
        write_or_check(&schema_path, &graphql_sdl, check),
        write_or_check(&checked_in_schema, &graphql_sdl, check),
    ];

    let mut failed = false;
    for result in results {
        if let Err(message) = result {
            eprintln!("{message}");
            failed = true;
        }
    }

    if failed {
        ExitCode::FAILURE
    } else {
        if check {
            println!("docs/generated is up to date");
        }
        ExitCode::SUCCESS
    }
}
