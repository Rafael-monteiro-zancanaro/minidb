#[derive(Debug, Clone)]
pub enum RegisterState {
    Valid(register::Register),
    Removed(fragmentation::Fragmentation),
}

pub mod traits {
    use std::fs::File;

    use crate::types::snapshot::Snapshot;

    pub trait ToBytes {
        fn to_bytes(&self) -> Vec<u8>;
    }

    pub trait FromBytes {
        fn from_bytes(bytes: &[u8]) -> Self;
    }

    pub trait ToSnapshot {
        fn to_snapshot(&self, file: &mut File) -> Snapshot;
    }
}

pub mod props {
    use crate::types::register::Register;

    pub struct ReadOperationProps {
        pub id: u16,
    }

    pub struct DeleteOperationProps {
        pub id: i32,
    }

    pub struct WriteOperationProps {
        register: Register,
    }

    mod actions {
        use crate::types::{
            props::{self, WriteOperationProps},
            register::Register,
        };

        impl From<i32> for props::DeleteOperationProps {
            fn from(id: i32) -> Self {
                Self { id }
            }
        }

        impl From<Register> for WriteOperationProps {
            fn from(register: Register) -> Self {
                Self { register }
            }
        }
    }
}

pub mod snapshot {
    use crate::types::register::Register;
    pub struct Snapshot {
        pub abs_offset: u64,
        pub from: Register,
        pub size: u16,
    }
}

pub mod register {
    #[derive(Debug, Clone)]
    pub struct Register {
        pub id: u16,
        pub title: String,
        pub director: String,
        pub year: i32,
        pub genres: String,
        pub duration: i32,
        pub cast: String,
    }

    pub mod actions {
        use std::{
            fs::File,
            io::{Seek, SeekFrom},
        };

        use crate::types::{props, register::Register, snapshot::Snapshot, traits};
        impl From<&str> for props::ReadOperationProps {
            fn from(id: &str) -> Self {
                Self {
                    id: id.parse().unwrap(),
                }
            }
        }
        impl traits::ToBytes for Register {
            fn to_bytes(&self) -> Vec<u8> {
                let as_str = self.to_string();
                return as_str.into_bytes();
            }
        }

        impl traits::FromBytes for Register {
            fn from_bytes(bytes: &[u8]) -> Self {
                let as_str = String::from_utf8_lossy(bytes);
                let parts: Vec<&str> = as_str.split('|').collect();
                Self {
                    id: parts[0].parse().unwrap(),
                    title: parts[1].to_string(),
                    director: parts[2].to_string(),
                    year: parts[3].parse().unwrap(),
                    genres: parts[4].to_string(),
                    duration: parts[5].parse().unwrap(),
                    cast: parts[6].to_string(),
                }
            }
        }

        impl ToString for Register {
            fn to_string(&self) -> String {
                return format!(
                    "{}|{}|{}|{}|{}|{}|{}",
                    self.id,
                    self.title,
                    self.director,
                    self.year,
                    self.genres,
                    self.duration,
                    self.cast
                );
            }
        }
        impl traits::ToSnapshot for Register {
            fn to_snapshot(&self, file: &mut File) -> Snapshot {
                let register_size = self.to_string().len();
                let current_pos =
                    file.seek(SeekFrom::Current(0)).unwrap() - (register_size + 1) as u64;
                return Snapshot {
                    abs_offset: current_pos,
                    from: self.clone(),
                    size: register_size as u16,
                };
            }
        }
    }
    impl Register {
        pub fn new() -> Self {
            let mut stdin_buffer = String::new();
            println!("Enter ID: ");
            std::io::stdin().read_line(&mut stdin_buffer).unwrap();
            let id = stdin_buffer.trim().parse().unwrap();
            println!("Enter Title: ");
            std::io::stdin().read_line(&mut stdin_buffer).unwrap();
            let title = stdin_buffer.trim().to_string();
            println!("Enter Director: ");
            std::io::stdin().read_line(&mut stdin_buffer).unwrap();
            let director = stdin_buffer.trim().to_string();
            println!("Enter Year: ");
            std::io::stdin().read_line(&mut stdin_buffer).unwrap();
            let year = stdin_buffer.trim().parse().unwrap();
            println!("Enter Genres: ");
            std::io::stdin().read_line(&mut stdin_buffer).unwrap();
            let genres = stdin_buffer.trim().to_string();
            println!("Enter Duration: ");
            std::io::stdin().read_line(&mut stdin_buffer).unwrap();
            let duration = stdin_buffer.trim().parse().unwrap();
            println!("Enter Cast: ");
            std::io::stdin().read_line(&mut stdin_buffer).unwrap();
            let cast = stdin_buffer.trim().to_string();
            return Self {
                id,
                title,
                director,
                year,
                genres,
                duration,
                cast,
            };
        }
    }
}

pub mod fragmentation {
    #[derive(Debug, Clone)]
    pub struct Fragmentation {
        pub next_offset: Option<u64>,
        pub size: u16,
    }
    pub mod actions {
        use crate::types::{fragmentation::Fragmentation, traits};

        impl traits::FromBytes for Fragmentation {
            fn from_bytes(bytes: &[u8]) -> Self {
                let as_str = String::from_utf8_lossy(bytes);
                println!("Raw fragmentation: [{}]", as_str);
                let parts: Vec<&str> = as_str.split('*').collect();
                println!("Parts at 0: [{}]", parts[0]);
                println!("Parts at 1: [{}]", parts[1].parse::<i32>().unwrap());
                let size = parts[0].parse().unwrap();
                let next_offset = if parts[1] == "-1" {
                    None
                } else {
                    Some(parts[1].parse().unwrap())
                };
                Self { next_offset, size }
            }
        }

        impl traits::ToBytes for Fragmentation {
            fn to_bytes(&self) -> Vec<u8> {
                let normalized_offset: i64 = self.next_offset.map_or_else(|| -1, |o| o as i64);
                return format!("{}*{}", self.size, normalized_offset).into_bytes();
            }
        }
    }
}
