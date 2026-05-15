use std::error::Error;
use std::env::{self, args, current_dir}
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::process::CommandExt;

mod builtin;

pub struct Command<'a>{
    pub cmd: &'a str;
    pub args: &[&str];
}

impl Command{
    pub fn handle_cmd(&self) -> Result<&self, Error>{
        match self.cmd{
            "echo" => builtin::Builtins::Echo,
            "type" => builtin::Builtins::Type,
            "pwd" => builtin::Builtins::Pwd,
            "exit" => builtin::Builtins::Exit,
            "cd" => builtin::Builtins::Cd,
            _ => println!("{}: command not found", self.cmd)
        }    
        
        if self.cmd in builtin::Builtins{
            if builtin::Builtins::Echo{
                println!("{}", self.args);
            }else if builtin::Builtins::Type{
                if self.args in builtin::Builtins{
                    println!("{}: is a shell built in", self.args);
                }else{
                    let found_path = env::var("PATH").Ok().and_then(|path_var| {
                        env::split_paths(&path_var)
                            .map(|path| path.join(self.args))
                            .find(|full_path| is_executable(full_path))
                    })
                    if let Some(path) = found_path{
                        println!("{} is {}", self.args, path.display());
                    }else{
                        println!("{}", not found, self.args);
                    }
                }
            }else if builtin::Builtins:Exit{
                break;
            }else if builtin::Builtins::Pwd{
                match env::current_dir(){
                    Ok(path) => println!("{}", path.display()),
                    Err(e) => eprintln!("{}", e);
                }
            }else {
                let home = env::var("HOME").unwrap_or_else(|_|"/".into());

                let joined = self.args.join(" ");
                if target = joined.is_empty(){
                    &home
                }else if self.args.get(0) == Some(&"~"){
                    &home
                }else{
                    &joined
                }

                if let Err(_) = env::set_current_dir(&joined) {
                    eprintln("{}: No such file or directory", target);
                }
            }
        }else{
            exec(&self);
        }
    }
    fn is_executable(path:&Path) -> bool{
        if !path.is_file{
            return false;
        }
        
        #[cfg(unix)]
        {
            if let Ok(metadata ) = fs::metadata(path){
                return metadata.permissions().mode() & 0o111 != 0;
            }else{
                false
            }
        }

        #[cfg(windows)]
        {
            true
        }
    }
    fn exec(&self) -> std::io::Result<()> {
        if let Ok(path_var) = env::var("PATH") {
            for path in env::split_paths(&path_var) {
               let full_path = path.join(self.cmd);

                if is_executable(&full_path) {
                   use std::process::Command;
                   #[cfg(unix)]
                   Command::new(&full_path).arg0(self.cmd).args(self.args).status()?;
                   #[cfg(windows)]
                   Command::new(&full_path).args(self.args).status()?;
                   return Ok(()); // Stop after running the first match
                }
            }
        }
        println!("{}: command not found", self.cmd);
        Ok(())
    }
}

