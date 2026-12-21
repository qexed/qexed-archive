#[qexed_packet_macros::packet(id = 0x1c)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct LockDifficulty {
//     // pub locked:bool,
}
impl LockDifficulty {
    pub fn new() -> Self {
        LockDifficulty {
//             // locked:false,
        }
    }
}
