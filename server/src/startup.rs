//! What the server needs before it can answer, said in words instead of a 500.
//!
//! Three things have to be right for this app to serve a single page, and none of them was said
//! anywhere a person starting the server would read it. Each one produced a failure that named
//! something else:
//!
//! - started from the repository root instead of `server/`, every Inertia route answers 500 with
//!   "the view `app` doesn't exist", which reads like a missing template rather than a wrong
//!   directory, because views are found relative to the working directory;
//! - an `APP_KEY` that is not 32 bytes answers "isn't valid base64" and then "43 bytes, but
//!   AES-256-CBC needs 32", neither of which names the variable or says what shape it wants;
//! - a request whose `Host` is not the authority in `APP_URL` answers a bare 400 with an empty body
//!   on every path except `/up`, which looks like a broken router rather than a host that was
//!   refused.
//!
//! The checks run before `serve` starts answering and stop it with a sentence that names the thing
//! to fix. They are deliberately not run for other commands: `migrate` needs none of this, and a
//! preflight that blocks the command that would fix the problem is worse than none.

use std::path::{Path, PathBuf};

/// The file whose absence means the working directory is wrong: the root view every page renders.
const ROOT_VIEW: &str = "resources/views/app.html";

/// Everything wrong with the way this server is about to start. Empty means it can answer.
///
/// `app_key` is passed in rather than read here so the rules can be tested without a process, and
/// `cwd` for the same reason.
pub fn problems(cwd: &Path, app_key: Option<&str>) -> Vec<String> {
    let mut problems = Vec::new();

    if !cwd.join(ROOT_VIEW).is_file() {
        problems.push(format!(
            "there is no {ROOT_VIEW} in {}: the server must be started from the `server/` directory, \
             because views and migrations are found relative to where it starts, not to the binary",
            cwd.display()
        ));
    }

    match app_key.map(str::trim) {
        None | Some("") => problems.push(
            "APP_KEY is not set: copy `server/.env.example` to `server/.env` and run \
             `cargo run -- key:generate`, which writes one in the shape this server reads"
                .to_owned(),
        ),
        Some(key) => {
            if let Err(why) = key_shape(key) {
                problems.push(format!("APP_KEY {why}: `cargo run -- key:generate` writes a valid one"));
            }
        }
    }

    problems
}

/// What an application key has to look like: 32 bytes, written either as `base64:` and then base64,
/// or as 32 raw bytes. Both forms are what the framework accepts, and the difference between them is
/// the thing that produced "43 bytes, but AES-256-CBC needs 32" with no mention of the variable.
fn key_shape(key: &str) -> Result<(), String> {
    if let Some(encoded) = key.strip_prefix("base64:") {
        let decoded = decode_base64(encoded).ok_or_else(|| {
            "starts with `base64:` but what follows is not base64 that decodes to 32 bytes".to_owned()
        })?;

        return if decoded == 32 {
            Ok(())
        } else {
            Err(format!(
                "decodes to {} bytes, but this server needs exactly 32",
                decoded
            ))
        };
    }

    if key.len() == 32 {
        Ok(())
    } else {
        Err(format!(
            "is {} characters, but this server needs exactly 32, or a `base64:` value that decodes to 32",
            key.len()
        ))
    }
}

/// How many bytes a base64 string decodes to, or `None` when it is not base64 at all.
///
/// Only the length matters here, so this counts the decoded bytes rather than producing them.
fn decode_base64(encoded: &str) -> Option<usize> {
    let trimmed = encoded.trim_end_matches('=');

    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/')
    {
        return None;
    }

    if trimmed.len() % 4 == 1 {
        return None;
    }

    let remainder = trimmed.len() % 4;

    Some(trimmed.len() / 4 * 3 + remainder.saturating_sub(1))
}

/// The authority requests must arrive with, as `APP_URL` names it.
///
/// The server answers a bare 400 to every request for any other host, so saying which one it expects
/// at start-up is the difference between a five-minute fix and an afternoon.
pub fn expected_authority(app_url: &str) -> String {
    app_url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// Read a variable the way the framework does: the process environment first, then `.env` in the
/// directory the server started in.
pub fn setting(cwd: &Path, name: &str) -> Option<String> {
    if let Ok(value) = std::env::var(name)
        && !value.trim().is_empty()
    {
        return Some(value);
    }

    let env_file = cwd.join(".env");
    let contents = std::fs::read_to_string(env_file).ok()?;

    contents.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;

        if key.trim() != name {
            return None;
        }

        let value = value.trim().trim_matches('"').trim_matches('\'');

        (!value.is_empty()).then(|| value.to_owned())
    })
}

/// The whole check, for the `serve` command only: the problems, or a line saying which host this
/// server will answer for.
pub fn preflight() -> Result<Option<String>, String> {
    let mut args = std::env::args();
    let _binary = args.next();

    if args.next().as_deref() != Some("serve") {
        return Ok(None);
    }

    let cwd: PathBuf =
        std::env::current_dir().map_err(|why| format!("the server cannot read its own working directory: {why}"))?;
    let app_key = setting(&cwd, "APP_KEY");
    let problems = problems(&cwd, app_key.as_deref());

    if !problems.is_empty() {
        let listed = problems
            .iter()
            .map(|problem| format!("  - {problem}"))
            .collect::<Vec<_>>()
            .join("\n");

        return Err(format!("the server cannot start:\n{listed}"));
    }

    Ok(setting(&cwd, "APP_URL").map(|url| {
        format!(
            "answering only for host `{}` (APP_URL); any other Host gets a bare 400",
            expected_authority(&url)
        )
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A directory that removes itself, because this crate has no test-only dependencies.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("pharma-broker-startup-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("a temporary directory");

            Scratch(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn a_directory_with_the_root_view() -> Scratch {
        let directory = Scratch::new("views");
        let views = directory.path().join("resources/views");
        std::fs::create_dir_all(&views).expect("the views directory");
        std::fs::write(views.join("app.html"), "<html></html>").expect("the root view");

        directory
    }

    const GOOD_KEY: &str = "base64:Z5NNh9nBKCr/h+q8XLsi4YoVtpQZBoaBXggLriy1GEk=";

    #[test]
    fn a_server_started_from_the_wrong_directory_is_told_which_one_to_use() {
        let elsewhere = Scratch::new("elsewhere");

        let problems = problems(elsewhere.path(), Some(GOOD_KEY));

        assert_eq!(problems.len(), 1, "{problems:#?}");
        assert!(
            problems[0].contains("server/"),
            "the message has to name the directory: {}",
            problems[0]
        );
        assert!(
            problems[0].contains("resources/views/app.html"),
            "the message has to name the file it looked for: {}",
            problems[0]
        );
    }

    #[test]
    fn a_correct_setup_has_nothing_to_report() {
        let directory = a_directory_with_the_root_view();

        assert_eq!(problems(directory.path(), Some(GOOD_KEY)), Vec::<String>::new());
        assert_eq!(problems(directory.path(), Some(&"k".repeat(32))), Vec::<String>::new());
    }

    // The two failures the framework reports without naming APP_KEY: "isn't valid base64" and
    // "43 bytes, but AES-256-CBC needs 32".
    #[test]
    fn an_application_key_of_the_wrong_shape_names_the_variable_and_the_shape() {
        let directory = a_directory_with_the_root_view();

        for key in ["base64:not base64!", "short", &"k".repeat(43), "base64:aGVsbG8="] {
            let problems = problems(directory.path(), Some(key));

            assert_eq!(problems.len(), 1, "{key} produced {problems:#?}");
            assert!(
                problems[0].starts_with("APP_KEY"),
                "the message has to name the variable: {}",
                problems[0]
            );
            assert!(
                problems[0].contains("32"),
                "the message has to say the shape: {}",
                problems[0]
            );
            assert!(
                problems[0].contains("key:generate"),
                "the message has to say how to fix it: {}",
                problems[0]
            );
        }
    }

    #[test]
    fn a_missing_key_says_which_file_to_copy() {
        let directory = a_directory_with_the_root_view();

        let problems = problems(directory.path(), None);

        assert_eq!(problems.len(), 1, "{problems:#?}");
        assert!(problems[0].contains("APP_KEY"), "{}", problems[0]);
        assert!(problems[0].contains(".env.example"), "{}", problems[0]);
    }

    #[test]
    fn the_key_is_read_from_the_file_when_the_environment_does_not_have_it() {
        let directory = Scratch::new("dotenv");
        std::fs::write(directory.path().join(".env"), "APP_ENV=local\nAPP_KEY=abc\n").expect("the file");

        assert_eq!(setting(directory.path(), "APP_KEY").as_deref(), Some("abc"));
        assert_eq!(setting(directory.path(), "NOT_SET"), None);
    }

    #[test]
    fn the_authority_is_the_host_and_port_and_nothing_else() {
        assert_eq!(expected_authority("http://127.0.0.1:8000"), "127.0.0.1:8000");
        assert_eq!(
            expected_authority("https://pharma.example.test/"),
            "pharma.example.test"
        );
        assert_eq!(expected_authority("localhost:8000"), "localhost:8000");
    }

    #[test]
    fn base64_is_counted_the_way_the_framework_decodes_it() {
        assert_eq!(decode_base64("Z5NNh9nBKCr/h+q8XLsi4YoVtpQZBoaBXggLriy1GEk="), Some(32));
        assert_eq!(decode_base64("aGVsbG8="), Some(5));
        assert_eq!(decode_base64("not base64!"), None);
    }
}
