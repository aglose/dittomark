//! The `dittomark` binary: the command line lives in the library (`dittomark::cli`), so that a crate
//! with rules of its own can build a `dittomark` that includes them (`dittomark::cli::run_with`).

fn main() {
    std::process::exit(dittomark::cli::run(std::env::args().collect()));
}
