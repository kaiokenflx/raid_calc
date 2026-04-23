use std::io::{self, Write};

pub struct InputParser {
    pub number_disks: Option<u8>,
    pub size_disks: Option<u8>,
    pub raid_type: Option<u8>
}

impl InputParser {
    pub fn new() -> Self {
        Self { 
            number_disks: Self::prompt("Number of disks"), 
            size_disks: Self::prompt("Size of each disk"), 
            raid_type: Self::prompt("RAID type") 
        }
    }

    fn read_int_stdin() -> Result<u8, String> {
        let mut input = String::new();
        
        io::stdin()
            .read_line(&mut input)
            .map_err(|err| err.to_string())?;

        input
            .trim()
            .parse::<u8>()
            .map_err(|err| err.to_string())
    }

    fn prompt(text: &str) -> Option<u8> {
        print!("{}: ", text);
        io::stdout().flush().unwrap();

        match Self::read_int_stdin() {
            Ok(value) => Some(value),
            Err(err) => {
                eprintln!("Error: {}", err);
                return None;
            }
        }
    }
}