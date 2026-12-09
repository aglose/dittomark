//! The `greenlight` binary: the command line lives in the library (`greenlight::cli`), so that a crate
//! with rules of its own can build a `greenlight` that includes them (`greenlight::cli::run_with`).

fn main() {
    std::process::exit(greenlight::cli::run(std::env::args().collect()));
}
