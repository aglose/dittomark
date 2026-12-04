//! The `lintel` binary: the command line lives in the library (`lintel::cli`), so that a crate
//! with rules of its own can build a `lintel` that includes them (`lintel::cli::run_with`).

fn main() {
    std::process::exit(lintel::cli::run(std::env::args().collect()));
}
