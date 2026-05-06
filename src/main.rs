#![allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop{
       print!("$ ");
       io::stdout().flush().unwrap();

       let mut command = String::new();

       if io::stdin().read_line(&mut command).is_err(){
           eprintln!("Failed to read line");
           continue;
        }
        command = command.trim().to_string();
        if command == "exit"{
            break;
        }
        if command.starts_with("echo"){
            println!("{}", &command[5..]);
        }else{
            println!("{}: command not found", command);
        }

    }
}