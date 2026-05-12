#![allow(unused_imports)]
use std::io::{self, Write};
use std::env::{self, args, current_dir};
use std::path::Path;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::process::CommandExt;

static BUILTINS: &[&str] = &["echo", "type", "exit", "quit","pwd", "cd"];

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
        let parts: Vec<&str> = command.split_whitespace().collect();
        let cmd = parts[0];
        let args = &parts[1..];

        if command.starts_with("echo ") {
            println!("{}", command[5..].trim());
        }else if command.starts_with("type ") {
            let arg = command[5..].trim();
            handle_cmd(arg);
        }else if cmd == "pwd"{
            pwd();
        }else if !BUILTINS.iter().any(|&b| cmd.starts_with(b)) {
            if let Err(err) = exec(cmd, args) {
                eprintln!("{}: {}", cmd, err);
                continue;
            }
        }else if cmd.starts_with("cd"){
            cd(args);
        } else {
            println!("{}: command not found", command);
        }
    }
}

fn exec(cmd: &str, args:&[&str]) -> std::io::Result<()> {
    if let Ok(path_var) = env::var("PATH") {
        for path in env::split_paths(&path_var) {
            let full_path = path.join(cmd);

            if is_executable(&full_path) {
                use std::process::Command;
                #[cfg(unix)]
                Command::new(&full_path).arg0(cmd).args(args).status()?;
                #[cfg(windows)]
                Command::new(&full_path).args(args).status()?;
                return Ok(()); // Stop after running the first match
            }
        }
    }
    println!("{}: command not found", cmd);
    Ok(())
}


fn handle_cmd(arg: &str) {

    if BUILTINS.contains(&arg) {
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

fn pwd() {
    match env::current_dir(){
        Ok(path) => println!("{}", path.display()),
        Err(e) => eprintln!("Error: {}", e)
    }
}


fn cd(args: &[&str]) {
    let home = env::var("HOME").unwrap_or_else(|_| "/".into());

    let joined_path = args.join(" ");

    let target = if joined_path.is_empty(){
        &home
    }else if (args.get(0) == Some(&"~")){
        &home
    }else{
        &joined_path
    };


    if let Err(_) = env::set_current_dir(target) {
        println!("{}: No such file or directory", target);
    }
}
