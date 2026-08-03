use std::env;
use std::fs;
use std::path::Path;


struct  Paths {
    path :  String,
    command  : String,
}

enum Commands {
    READCONTENT ,
    FOLDERNAME ,
    UNKNOW,
}

fn main() {
    println!("------------------------WELCOME TO MY FIRST RUST PROGRAM-----------");

    let userPrompts  =  Paths {
        path :  std::env::args()
            .nth(1)
            .expect("please enter your file path"),
        command  : std::env::args().nth(2).expect("please enter command")
    };

    let command = match userPrompts.command.as_str() {
       "READ_CONTENT" => Commands::READCONTENT,
       "FOLDER_NAME" => Commands::FOLDERNAME,
       _ => Commands::UNKNOW,
    };



    if userPrompts.command == "READ_CONTENT" {
        println!("read folder...");

        let paths = fs::read_dir(userPrompts.path).unwrap();

        for entry in paths {
            if let Ok(entry) = entry {
                println!("{}" , entry.path().display());
            }
         }

      return ;
    }

    if userPrompts.command == "FOLDER_NAME" {
        let foldername = Path::new(&userPrompts.path).file_name();

        println!("{}" , "get folder name..");

        if let Some(namefolder) = foldername {
            println!("{:?}",namefolder);
        }
    }
    else {
        println!("\x1b[1;91m------------------------ERROR-----------\x1b[0m");

        println!("\x1b[31mUnknow command\x1b[0m");

        println!("\x1b[1;91m------------------------ERROR-----------\x1b[0m");

    }

}
