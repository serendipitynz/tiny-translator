//! The CLI (doc-1 §15). An executable of its own rather than arguments to the app: the app is built
//! for Windows' GUI subsystem, whose processes have no console to write a translation to.

fn main() -> std::process::ExitCode {
    tiny_translator_lib::run_cli()
}
