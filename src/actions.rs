use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    panic,
};

use crate::types::{self, FromBytes};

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

fn walk_by_file(file: &mut File) -> Option<Result<types::Register, types::Fragmentation>> {
    let mut reg_len_buff = [0u8; REGISTER_LENGTH_SIZE as usize];
    let read_len_op = file.read_exact(&mut reg_len_buff);
    if let Err(e) = read_len_op {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            return None;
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
        let frag = types::Fragmentation::from_bytes(&reg_buff);
        return Some(Err(frag));
    }
    let register = types::Register::from_bytes(&reg_buff);
    Some(Ok(register))
}

pub fn find_by_id(file: &mut File, props: types::ReadOperationProps) -> Option<types::Register> {
    jump_over_led_head_offset(file);
    loop {
        let register = walk_by_file(file);
        if let None = register {
            return None;
        } else {
            match register.unwrap() {
                Ok(reg) => {
                    if reg.id == props.id {
                        return Some(reg);
                    }
                }
                Err(_) => {
                    continue;
                }
            }
        }
    }
}
