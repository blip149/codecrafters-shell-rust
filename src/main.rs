#[allow(unused_imports)]
use std::io::{self, Write};

mod builtin;
mod command;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        if io::stdin().read_line(&mut input).is_err() {
            eprintln!("Failed to read input");
            continue;
        }

        let raw_command = input.trim();
        if raw_command.is_empty(){
            continue;
        } 

        let tokenized = shell_words::split(raw_command).unwrap();
        let cmd: &str = &tokenized[0];
        let args:Vec<&str> = tokenized[1..].iter().map(|s|s.as_str()).collect();

        let command = command::Command{cmd, args:&args};

        match command.handle_cmd() {
            Ok(should_continue) => {
                if !should_continue{
                    break;
                }
            }
            Err(e) => eprintln!("{}", e)
        }

    }
}