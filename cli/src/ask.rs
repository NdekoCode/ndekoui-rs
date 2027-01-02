//! The questions of a command, asked in a terminal only.

use std::io::{self, BufRead, IsTerminal, Write};

pub fn is_terminal() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

pub fn ask(question: &str) -> Result<String, String> {
    print!("{question}");
    io::stdout()
        .flush()
        .map_err(|error| format!("Cannot write the question: {error}"))?;
    let mut answer = String::new();
    let length = io::stdin()
        .lock()
        .read_line(&mut answer)
        .map_err(|error| format!("Cannot read the answer: {error}"))?;
    if length == 0 {
        println!();
        return Err("Stopped before the end of the questions. Nothing was written.".to_string());
    }
    Ok(answer.trim().to_string())
}
