#[qexed_packet_macros::packet(id = 0x27)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Abilities {
//     // pub flags:i8,
}
impl Abilities {
    pub fn new() -> Self {
        Abilities {
//             // flags:0,
        }
    }
}
