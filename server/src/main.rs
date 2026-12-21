use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    // Three things have to be right before a single page renders, and each one used to fail by
    // naming something else. `serve` is told which one is wrong instead.
    match app::startup::preflight() {
        Ok(hint) => {
            if let Some(hint) = hint {
                eprintln!("{hint}");
            }
        }
        Err(problem) => {
            eprintln!("{problem}");

            return ExitCode::FAILURE;
        }
    }

    app::configure().run()
}
