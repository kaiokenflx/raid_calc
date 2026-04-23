use crate::core::raid::RaidType;

pub struct Calculator {
    n: u8,
    s: u8
}

impl Calculator {
    pub fn new(number_disks: u8, size_disks: u8) -> Self {
        Self {
            n: number_disks,
            s: size_disks
        }
    }

    pub fn calculate_capacity(&self, raid_type: RaidType) -> (RaidType, u8) {
        let capacity = match raid_type {
            RaidType::RAID0 => self.n * self.s,
            RaidType::RAID1 => self.s * 1,
            RaidType::RAID5 => (self.n - 1) * self.s,
            RaidType::RAID6 => (self.n - 2) * self.s,
            RaidType::RAID10 => (self.n * self.s) / 2
        };

        (raid_type, capacity)
    } 
}