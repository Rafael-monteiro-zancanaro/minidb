use std::fs::{File, OpenOptions};

use crate::types::ReadOperationProps;
mod actions;
mod types;

enum Operation {
    Read(types::ReadOperationProps),
    Write(types::WriteOperationProps),
    Insert(types::WriteOperationProps),
    Delete(types::DeleteOperationProps),
}

fn operation(file: &mut File) {
    let operations = vec!["i", "g", "d"];
    println!("Operations available: i(nsert) | g(et) | d(elete)");
    let mut operation_buffer = String::new();
    std::io::stdin().read_line(&mut operation_buffer).unwrap();
    let op = operation_buffer.trim();
    if !operations.contains(&op) {
        eprintln!("🚫 Invalid operation.");
        return;
    }
    match op {
        "i" => {
            panic!("Not implemented.")
        }
        "g" => {
            let mut id_buffer = String::new();
            println!("🔎 Which id? ");
            std::io::stdin().read_line(&mut id_buffer).unwrap();
            let id = id_buffer.trim();
            println!("id = {id}");
            let result = actions::find_by_id(file, types::ReadOperationProps::from(id));
            if let Some(reg) = result {
                println!("✅ Found: {:?}", reg.to_string());
            } else {
                println!("❌ Not found.");
            }
        }
        "d" => {
            panic!("Not implemented.")
        }
        _ => unreachable!(),
    }
}

fn main() {
    println!("🔎 Where is the file located? ");
    let mut stdin_buffer = String::new();
    std::io::stdin().read_line(&mut stdin_buffer).unwrap();
    let file_path = stdin_buffer.trim();
    let path = match std::fs::canonicalize(file_path) {
        Ok(path) => path,
        Err(_) => {
            eprintln!("🚫 Invalid file path.");
            return;
        }
    };
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .expect("Should have opened file");
    println!(
        "✅ [{}] File opened successfully.",
        path.file_name().unwrap().display()
    );

    operation(&mut file);
}
