use std::fs;
use std::path::Path;

pub fn cat_is_option(option: &str, files: Vec<String>) {
    match option {
        "-r" => {
            if files.len() < 2 {
                read_file(&files[0]);
            } else {
                read_all_file(files);
            }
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
            println!("----------------");
            println!("      {}       ", file_name.to_string_lossy());
            println!("----------------");

            let content = fs::read_to_string(path).unwrap();
            println!("{content}");
        }
    }
}

pub fn read_file(file: &str) {
    if Path::new(file).is_file() {
        let content = fs::read_to_string(file).unwrap();
        println!("{content}");
    } else {
        println!("cat: {file}: Is a directory");
    }
}
