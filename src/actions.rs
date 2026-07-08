use std::{
    fs::File,
    io::{ErrorKind, Read, Seek, SeekFrom, Write},
    panic,
};

use crate::{
    contexts,
    types::{
        self, RegisterState,
        fragmentation::Fragmentation,
        props::ReadOperationProps,
        register::Register,
        snapshot::Snapshot,
        traits::{FromBytes, ToSnapshot},
    },
};

const OFFSET_SIZE: u64 = 4;
const REGISTER_LENGTH_SIZE: u64 = 2;

fn jump_over_led_head_offset(file: &mut File) -> () {
    match file.seek(SeekFrom::Start(OFFSET_SIZE)) {
        Ok(_) => {}
        Err(_) => {
            panic!("Failed to seek to offset");
        }
    }
}

fn walk_by_file(file: &mut File) -> Result<types::RegisterState, ErrorKind> {
    let mut reg_len_buff = [0u8; REGISTER_LENGTH_SIZE as usize];
    let read_len_op = file.read_exact(&mut reg_len_buff);
    if let Err(e) = read_len_op {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            return Err(ErrorKind::UnexpectedEof);
        }
        panic!("Failed to read register length: {}", e)
    }

    let register_length = u16::from_be_bytes(reg_len_buff);

    let mut reg_buff = vec![0u8; register_length as usize];
    let read_reg_op = file.read_exact(&mut reg_buff);
    if let Err(e) = read_reg_op {
        panic!("Failed to read register: {}", e)
    }

    if reg_buff.contains(&b'*') {
        // FIXME: Fragmentation isnt being handled correctly
        // let frag = Fragmentation::from_bytes(&reg_buff);
        return Ok(RegisterState::Removed(Fragmentation {
            next_offset: None,
            size: register_length,
        }));
    }
    let register = Register::from_bytes(&reg_buff);
    Ok(RegisterState::Valid(register))
}

pub fn find(context: contexts::types::ById, file: &mut File) -> Option<Register> {
    let id = context.id;
    jump_over_led_head_offset(file);
    while let Ok(reg_type) = walk_by_file(file) {
        match reg_type {
            RegisterState::Valid(reg) => {
                if reg.id == id {
                    return Some(reg);
                }
            }
            RegisterState::Removed(_) => {
                continue;
            }
        }
    }
    return None;
}

fn mark_as_removed(snapshot: Snapshot, file: &mut File) {
    let mut removed_reg_buff = Vec::new();
    let filler = vec![b'\0'; (snapshot.size - 4) as usize];
    removed_reg_buff.push(b'*');
    removed_reg_buff.extend_from_slice(&(-1_i32).to_be_bytes());
    removed_reg_buff.extend_from_slice(&filler);
    file.seek(std::io::SeekFrom::Start(snapshot.abs_offset))
        .unwrap();
    file.write_all(&mut removed_reg_buff).unwrap();
}

pub fn delete(context: contexts::types::ById, file: &mut File) -> Option<()> {
    let id = context.id;
    jump_over_led_head_offset(file);
    while let Ok(reg_type) = walk_by_file(file) {
        match reg_type {
            RegisterState::Valid(reg) => {
                if reg.id == id {
                    println!("Encontrou algo: {:?}", reg);
                    mark_as_removed(reg.to_snapshot(file), file);
                    return Some(());
                }
            }
            RegisterState::Removed(_) => {
                continue;
            }
        }
    }
    return None;
}
