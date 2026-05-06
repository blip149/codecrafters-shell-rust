#[allow(unused_imports)]
use std::io::{self, Write};
use std::env;
use std::path::Path;
use std::fs;
use std::os::unix::fs::PermissionExt;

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
    }
    if let Ok(path_var) = env::var("PATH") {
        for path in env::split_paths(&path_var) {
            let full_path = path.join(arg);

            if is_executable(&full_path) {
                println!("{} is {}", arg, full_path.display());

            }
        }

    }
    println!("{}: not found", arg);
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
