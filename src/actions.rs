use std::{
    fs::File,
    io::{ErrorKind, Read, Seek, SeekFrom},
    panic,
};

use crate::{
    contexts,
    types::{
        self, RegisterState, fragmentation::Fragmentation, props::ReadOperationProps,
        register::Register, traits::FromBytes,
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
        let frag = Fragmentation::from_bytes(&reg_buff);
        return Ok(RegisterState::Removed(frag));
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
