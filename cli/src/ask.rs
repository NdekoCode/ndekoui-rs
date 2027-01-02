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

/// An empty answer takes `default`.
pub fn confirm(question: &str, default: bool) -> Result<bool, String> {
    let mut choices = "[y/N]";
    if default {
        choices = "[Y/n]";
    }
    loop {
        let answer = ask(&format!("{question} {choices} "))?;
        match answer.to_lowercase().as_str() {
            "" => return Ok(default),
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("Type y or n."),
        }
    }
}
