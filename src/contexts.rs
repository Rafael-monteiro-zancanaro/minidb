pub enum Context {
    Find(Result<types::ById, types::All>),
    Remove(types::ById),
}

pub mod types {

    pub struct ById {
        pub id: u16,
    }

    pub struct All {}

    impl Default for All {
        fn default() -> Self {
            Self {}
        }
    }

    impl Default for ById {
        fn default() -> Self {
            let mut id_buffer = String::new();
            println!("🔎 Which id? ");
            std::io::stdin().read_line(&mut id_buffer).unwrap();
            let id = id_buffer.trim();
            Self {
                id: id.parse().unwrap(),
            }
        }
    }
}
