use agent_cli_toolkit::cat;
use std;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    match args[1].as_str() {
        "cat" => {
            println!("use cat");
        }
        "tree" => {
            println!("use tree");
        }
        _ => {
            println!("unknown command");
        }
    }
}
