#![allow(unused_imports)]
use std::error::Error;
use std::env;
use std::path::{Path, PathBuf};
use std::fs;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::process::CommandExt;


use codecrafters-shell-rust::Builtin;

pub struct Command<'a> {
    pub cmd: &'a str,
    pub args: &'a [&'a str], 
}

impl<'a> Command<'a> {
    pub fn handle_cmd(&self) -> Result<bool, Box<dyn Error>> {
        let builtin_cmd = match self.cmd {
            "echo" => Some(builtin::Builtins::Echo),
            "type" => Some(builtin::Builtins::Type),
            "pwd" => Some(builtin::Builtins::Pwd),
            "exit" => Some(builtin::Builtins::Exit),
            "cd" => Some(builtin::Builtins::Cd),
            _ => None,
        };

        if let Some(built) = builtin_cmd {
            match built {
                builtin::Builtins::Echo => {
                    println!("{}", self.args.join(" "));
                }
                builtin::Builtins::Type => {
                    if let Some(arg) = self.args.get(0) {
                        match *arg {
                            "echo" | "type" | "pwd" | "exit" | "cd" => {
                                println!("{} is a shell builtin", arg);
                            }
                            _ => {
                                if let Some(path) = self.find_in_path(arg) {
                                    println!("{} is {}", arg, path.display());
                                } else {
                                    println!("{}: not found", arg);
                                }
                            }
                        }
                    }
                }
                builtin::Builtins::Exit => {
                    return Ok(false);
                }
                builtin::Builtins::Pwd => {
                    match env::current_dir() {
                        Ok(path) => println!("{}", path.display()),
                        Err(e) => eprintln!("{}", e),
                    }
                }
                builtin::Builtins::Cd => {
                    let home = env::var("HOME").unwrap_or_else(|_| "/".to_string());
                    let target = if self.args.is_empty() || self.args[0] == "~" {
                        &home
                    } else {
                        self.args[0]
                    };

                    if let Err(_) = env::set_current_dir(target) {
                        eprintln!("cd: {}: No such file or directory", target);
                    }
                }
            }
        } else {
            self.exec()?;
        }

        Ok(true) 
    }

    fn find_in_path(&self, target_cmd: &str) -> Option<PathBuf> {
        let path_var = env::var("PATH").ok()?;
        env::split_paths(&path_var)
            .map(|path| path.join(target_cmd))
            .find(|full_path| Self::is_executable(full_path))
    }

    fn is_executable(path: &Path) -> bool {
        if !path.is_file() {
            return false;
        }
        #[cfg(unix)]
        {
            if let Ok(metadata) = fs::metadata(path) {
                return metadata.permissions().mode() & 0o111 != 0;
            }
        }
        true
    }

    fn exec(&self) -> Result<(), Box<dyn Error>> {
        if let Some(full_path) = self.find_in_path(self.cmd) {
            use std::process::Command;
            
            #[cfg(unix)]
            Command::new(&full_path).arg0(self.cmd).args(self.args).status()?;
            
            #[cfg(windows)]
            Command::new(&full_path).args(self.args).status()?;
            
            return Ok(());
        }
        println!("{}: command not found", self.cmd);
        Ok(())
    }
}



