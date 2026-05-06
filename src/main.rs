use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        if io::stdin().read_line(&mut input).is_err() {
            eprintln!("Failed to read input");
            continue;
        }

        let command = input.trim();

        if command == "exit" || command == "quit" {
            break;
        }

        if command.starts_with("echo ") {
            println!("{}", &command[5..].trim());
        } 
        else if command.starts_with("type ") {
            let arg = command[5..].trim();
            check_builtin(arg);
        } 
        else {
            println!("{}: command not found", command);
        }
    }
}

fn check_builtin(arg: &str) {
    let builtins = ["echo", "type", "exit", "quit"];

    if builtins.contains(&arg) {
        println!("{} is a shell builtin", arg);
    } else {
        println!("{}: not found", arg);
    }
}