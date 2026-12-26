// Concatenate FILE(s), or standard input, to standard output
// With no FILE, or when FILE is -, read standard input.

// Usage: cat [OPTION]... [FILE]...

// Options:
//   -A, --show-all          equivalent to -vET
//   -b, --number-nonblank   number nonempty output lines, overrides -n
//   -e                      equivalent to -vE
//   -E, --show-ends         display $ at end of each line
//   -n, --number            number all output lines
//   -s, --squeeze-blank     suppress repeated empty output lines
//   -t                      equivalent to -vT
//   -T, --show-tabs         display TAB characters at ^I
//   -v, --show-nonprinting  use ^ and M- notation, except for LF (\n) and TAB (\t)
//   -u                      (ignored)
//   -h, --help              Print help
//   -V, --version           Print version

use std::fs;
use std::path::Path;

pub fn cat_is_option(option: &str, files: Vec<String>, cat_help_path: &str) {
    match option {
        "-r" => {
            if files.len() < 2 {
                read_file(&files[0]);
            } else {
                read_all_file(files);
            }
        }
        "-h" => {
            let content = fs::read_to_string(cat_help_path).expect("Cannot read file");

            println!("{content}");
        }
        _ => {
            println!("Opps!");
        }
    }
}

pub fn read_all_file(files: Vec<String>) {
    for file in &files {
        let path = Path::new(file);
        let file_type = path.metadata().unwrap().file_type();

        if file_type.is_file() {
            let file_name = path.file_name().unwrap();
            file_header(&file_name.to_string_lossy());

            let content = fs::read_to_string(path).unwrap();
            println!("{content}");
        }
    }
}

pub fn read_file(file: &str) {
    if Path::new(file).is_file() {
        let content = match fs::read_to_string(file) {
            Ok(content) => content,
            Err(_) => match read_byte(file) {
                Ok(content) => content,
                Err(error) => {
                    eprint!("Error reading bytecode (read_byte): {error}");
                    return;
                }
            },
        };
        println!("{content}");
    } else {
        println!("cat: {file}: Is a directory");
    }
}

pub fn file_header(file_name: &str) {
    let len_file_name = file_name.chars().count();
    let border = "-".repeat(12 + len_file_name);
    let content = " ".repeat(6) + file_name;

    println!("{border}");
    println!("{content}");
    println!("{border}");
}

// Read a file containing bytecode
pub fn read_byte(file: &str) -> Result<String, std::io::Error> {
    let content = fs::read(file)?;
    Ok(String::from_utf8_lossy(&content).to_string())
}
