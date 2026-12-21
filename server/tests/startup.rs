//! What the server says when it cannot start, proved against the real binary.
//!
//! These run the built executable rather than calling `startup::problems`, because the thing that
//! was wrong was never the rules: it was that nothing ran them, so a wrong directory produced a 500
//! on every page and a wrong key produced "isn't valid base64". A unit test over the rules would have
//! been green the whole time.

use std::path::{Path, PathBuf};
use std::process::Command;

/// A directory that removes itself: this crate has no test-only dependencies.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("pharma-broker-bin-{name}-{}", std::process::id()));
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

/// What `serve` printed and how it exited, started from `directory`.
fn serve_from(directory: &Path, app_key: &str) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_pharma-broker"))
        .arg("serve")
        .current_dir(directory)
        .env("APP_KEY", app_key)
        // A port nothing is listening on: if the checks ever stop stopping it, this test would hang
        // on a server that started, and the timeout below turns that into a failure.
        .env("SERVER_PORT", "9")
        .output()
        .expect("the built binary");

    (
        output.status.code(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

const GOOD_KEY: &str = "base64:Z5NNh9nBKCr/h+q8XLsi4YoVtpQZBoaBXggLriy1GEk=";

#[test]
fn serve_from_the_wrong_directory_names_the_directory_instead_of_answering_500() {
    let elsewhere = Scratch::new("wrong-dir");

    let (code, stderr) = serve_from(elsewhere.path(), GOOD_KEY);

    assert_eq!(code, Some(1), "the server started anyway: {stderr}");
    assert!(
        stderr.contains("server/"),
        "the message has to name the directory to start from: {stderr}"
    );
    assert!(
        stderr.contains("resources/views/app.html"),
        "the message has to name the file it looked for: {stderr}"
    );
}

#[test]
fn serve_with_an_application_key_of_the_wrong_shape_names_the_variable() {
    let directory = Scratch::new("bad-key");
    let views = directory.path().join("resources/views");
    std::fs::create_dir_all(&views).expect("the views directory");
    std::fs::write(views.join("app.html"), "<html></html>").expect("the root view");

    // 43 bytes, which is the shape that answers "43 bytes, but AES-256-CBC needs 32" with no mention
    // of APP_KEY anywhere in it.
    let (code, stderr) = serve_from(directory.path(), &"k".repeat(43));

    assert_eq!(code, Some(1), "the server started anyway: {stderr}");
    assert!(
        stderr.contains("APP_KEY"),
        "the message has to name the variable: {stderr}"
    );
    assert!(stderr.contains("32"), "the message has to say the shape: {stderr}");
    assert!(
        stderr.contains("key:generate"),
        "the message has to say how to fix it: {stderr}"
    );
}

// The check runs for `serve` and nothing else, because the command that fixes a missing key or a
// missing migration must not be the one the check refuses to run.
#[test]
fn the_other_commands_still_run_from_a_directory_that_cannot_serve() {
    let elsewhere = Scratch::new("other-command");

    let output = Command::new(env!("CARGO_BIN_EXE_pharma-broker"))
        .arg("list")
        .current_dir(elsewhere.path())
        .env("APP_KEY", GOOD_KEY)
        // `list` boots the application, which validates the gateway settings; the point here is only
        // that the serve check did not stop it.
        .env("WHATSCLAW_BASE_URL", "http://127.0.0.1:9")
        .env("WHATSCLAW_SESSION_KEY", "dev")
        .env("WHATSCLAW_WEBHOOK_SECRET", "dev")
        .output()
        .expect("the built binary");

    assert!(
        output.status.success(),
        "`list` was blocked by the serve check: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("migrate"),
        "`list` did not print the commands"
    );
}
