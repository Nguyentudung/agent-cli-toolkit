use agent_cli_toolkit::cat;
use std::{env, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();
    let cat_help_path = "./docs/cat-help.txt";

    // act [TOOL]... [OPTION]... [FILE]
    let tool = args[1].as_str();
    let mut option = "-r";
    let mut files: Vec<String> = Vec::new();

    if args[2].starts_with('-') {
        option = args[2].as_str();

        for i in 3..args.len() {
            if Path::new(&args[i]).is_file() {
                files.push(args[i].clone());
            }
        }
    } else {
        for i in 2..args.len() {
            if Path::new(&args[i]).is_file() {
                files.push(args[i].clone());
            }
        }
    }

    // debug
    // println!("tool: {tool}\noption: {option}\npath: {:?}", files);
    // end debug

    match tool {
        "cat" => {
            cat::cat_is_option(option, files, cat_help_path);
        }
        "tree" => {
            println!("use tree");
        }
        _ => {
            println!("unknown command");
        }
    }
}
