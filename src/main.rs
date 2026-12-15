use std::fs;

fn read_directory() {
    let entries = fs::read_dir(".").unwrap();

    for entry in entries {
        let entry = entry.unwrap();
        let path = entry.path();
        let file_type = entry.file_type().unwrap();

        if file_type.is_dir() {
            println!("directory name:{}", path.display())
        } else {
            println!("file name:{}", path.display())
        }
    }
}

fn main() {
    read_directory();
}
