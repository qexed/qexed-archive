#[qexed_packet_macros::packet(id = 0x4b)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Respawn {
//     // pub copy_metadata:u8,
}
impl Respawn {
    pub fn new() -> Self {
        Respawn {
//             // copy_metadata:0,
        }
    }
}
