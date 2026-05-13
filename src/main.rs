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

        // let tokens = tokenize(command);

        // let cmd = &tokens[0];       
        // let args = &tokens[1..]; 

        let tokenized = shell_words::split(command).unwrap();
        let cmd: &str = &tokenized[0];
        let args:Vec<&str> = tokenized[1..].iter().map(|s|s.as_str()).collect();
        
        match cmd{
            "echo" => {
               println!("{}", &args.join(" "));
            }
            "type" => {
                if let Some(first_arg) = args.first(){
                    handle_cmd(first_arg);
                }else{
                    eprintln!("missing operand");
                }
                
            }
            "pwd" => {
                pwd();
            }
            "cd" =>{
                cd(&args);
            }
            _ => {
                if !BUILTINS.iter().any(|&b|cmd.starts_with(b)){
                    if let Err(e) = exec(cmd, &args){
                        eprintln!("{}: {}", cmd, e);
                        continue;
                    }
                }else{
                    println!("{}: command not found", command);
                }
            }
        }


        // if command.starts_with("echo ") {
        //     println!("{}", args);
        // }else if command.starts_with("type ") {
        //     handle_cmd(args);
        // }else if cmd == "pwd"{
        //     pwd();
        // }else if !BUILTINS.iter().any(|&b| cmd.starts_with(b)) {
        //     if let Err(err) = exec(cmd, args) {
        //         eprintln!("{}: {}", cmd, err);
        //         continue;
        //     }
        // }else if cmd.starts_with("cd"){
        //     cd(args);
        // } else {
        //     println!("{}: command not found", command);
        // }
    }
}

// fn tokenize(cmd: &str) -> Vec<&str> {
//     let mut tokens = Vec::new();
//     let mut current_token = String::new();
//     let mut in_quotes = false;

//     for c in cmd.chars() {
//         match c {
//             '"' => in_quotes = !in_quotes,
//             ' ' if !in_quotes => {        
//                 if !current_token.is_empty() {
//                     tokens.push(current_token.clone());
//                     current_token.clear();
//                 }
//             }
//             _ => current_token.push(c),  
//         }
//     }
//     if !current_token.is_empty() {
//         tokens.push(current_token);
//     }
//     tokens
// }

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
    }else if args.get(0) == Some(&"~"){
        &home
    }else{
        &joined_path
    };


    if let Err(_) = env::set_current_dir(target) {
        println!("{}: No such file or directory", target);
    }
}
