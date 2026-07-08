use std::{
    fs::{File, OpenOptions},
    ops::DerefMut,
};

use crate::{
    contexts::{Context, types::ById},
    types::props::{DeleteOperationProps, ReadOperationProps, WriteOperationProps},
};

mod actions;
mod contexts;
mod types;

enum Operation {
    Read(ReadOperationProps),
    Write(WriteOperationProps),
    Insert(WriteOperationProps),
    Delete(DeleteOperationProps),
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
            let result = actions::find(ById::default(), file);
            if let Some(reg) = result {
                println!("✅ Found: {:?}", reg.to_string());
            } else {
                println!("❌ Not found.");
            }
        }
        "d" => {
            let result = actions::delete(ById::default(), file);
            if let Some(()) = result {
                println!("✅ deleted");
            } else {
                println!("❌ Not found.");
            }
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
