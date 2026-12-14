use std::fs;

fn read_directory() {
    let entries = fs::read_dir(".").unwrap();

    for entry in entries {
        let entry = entry.unwrap();
        let path = entry.path();

        println!("{}", path.display());
    }
}

fn main() {
    read_directory();
}
