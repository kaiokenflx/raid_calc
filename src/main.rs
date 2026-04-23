mod core;

use crate::core::{
    calculator::Calculator, 
    input::InputParser, 
    raid::RaidType
};

fn main() {
    loop {
        let input = InputParser::new();
        let (Some(n), Some(s), Some(raid_type_raw)) = 
            (input.number_disks, input.size_disks, input.raid_type) else {
            continue;
        };

        let raid = match raid_type_raw {
            0 => RaidType::RAID0,
            1 => RaidType::RAID1,
            5 => RaidType::RAID5,
            6 => RaidType::RAID6,
            10 => RaidType::RAID10,
            _ => {
                eprintln!("Invalid RAID type: {raid_type_raw}");
                continue;
            }
        };

        println!("---");

        let calculator = Calculator::new(n, s);
        let (raid_type, capacity) = calculator.calculate_capacity(raid);
        
        println!("{}x {} TB ({:#?}) = {} TB capacity", n, s, raid_type, capacity);
        println!();
    }
}
