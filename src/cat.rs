// use std::fs;
// use std::path::Path;

// pub fn cat_is_option(option: &str, files: Vec<String>) {
//     match option {
//         "-r" => {
//             read_file(files);
//         }
//         "*" => {
//             read_all_file(files);
//         }
//         _ => {
//             println!("Opps!");
//         }
//     }
// }

// pub fn read_all_file(files: Vec<String>) {
//     let etries = fs::read_dir(files).unwrap();

//     for entry in etries {
//         let entry = entry.unwrap();
//         let file_type = entry.file_type().unwrap();

//         if file_type.is_file() {
//             let file_name = entry.file_name();
//             println!("----------------");
//             println!("      {}       ", file_name.to_string_lossy());
//             println!("----------------");

//             let content = fs::read_to_string(files).unwrap();
//             println!("{content}");
//         }
//     }
// }

// pub fn read_file(files: Vec<String>) {
//     if Path::new(files).is_file() {
//         let content = fs::read_to_string(file).unwrap();
//         println!("{content}");
//     } else {
//         println!("cat: {file}: Is a directory");
//     }
// }

// pub fn get_file_type(path: &Path) {
//     let entries = fs::read_dir(path).unwrap();

//     for entry in entries {
//         let entry = entry.unwrap();
//         let file_type = entry.file_type().unwrap();

//         if file_type.is_file() {
//             println!("File: {:?}", entry.file_name());
//         } else if file_type.is_dir() {
//             println!("Folder: {:?}", entry.file_name());
//         }
//     }
// }
