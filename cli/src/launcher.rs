use std::env;

const PROGRAM: &str = "ndekoui";
const NPM_RUNNER: &str = "npx";
const NPM_WORDS: [&str; 2] = ["-y", PROGRAM];
// NOTE: packaging/npm/ndekoui/bin/cli.js sets it: the program is then in npm's own folder, not on PATH.
const NPM_VARIABLE: &str = "NDEKOUI_FROM_NPM";

pub fn command() -> &'static str {
    if is_from_npm() {
        return NPM_RUNNER;
    }
    PROGRAM
}

pub fn leading_words() -> &'static [&'static str] {
    if is_from_npm() {
        return &NPM_WORDS;
    }
    &[]
}

/// How a person takes the latest version of the command.
pub fn latest() -> &'static str {
    if is_from_npm() {
        return "npx ndekoui@latest";
    }
    "cargo install ndekoui"
}

pub fn command_line() -> String {
    let mut words = vec![command()];
    words.extend(leading_words());
    words.join(" ")
}

fn is_from_npm() -> bool {
    env::var_os(NPM_VARIABLE).is_some()
}
