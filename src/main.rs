#![allow(unused_imports)]
use std::io::{self, Write};
use std::env;
use std::path::Path;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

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
        if command.is_empty(){
            continue;
        }

        if command.starts_with("echo ") {
            println!("{}", &command[5..].trim());
        }else if command.starts_with("type ") {
            let arg = command[5..].trim();
            handle_cmd(arg);
        }else {
            println!("{}: command not found", command);
        }
    }
}

fn handle_cmd(arg: &str) {
    let builtins = ["echo", "type", "exit", "quit"];

    if builtins.contains(&arg) {
        println!("{} is a shell builtin", arg);
        return;
    }

    let found_path = env::var("PATH").ok().and_then(|path_var| {
        env::split_paths(&path_var)
            .map(|path| path.join(arg))
            .find(|full_path| is_executable(full_path))
    });

    if let Some(path) = found_path {
        println!("{} is {}", arg, path.display());
    } else {
        println!("{}: not found", arg);
    }
}

fn is_executable(path:&Path) -> bool{
    if !path.is_file() {
        return false;
    }

    #[cfg(unix)]
    {
        if let Ok(metadata) = fs::metadata(path) {
            return metadata.permissions().mode() & 0o111 != 0;
        }else{
            false
        }
    }

    #[cfg(windows)]
    {
        return true;
    }
}
