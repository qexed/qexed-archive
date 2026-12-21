#[qexed_packet_macros::packet(id = 0x39)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Abilities {
//     // pub flags:i8,
//     // pub flying_speed:f32,
//     // pub walking_speed:f32,
}
impl Abilities {
    pub fn new() -> Self {
        Abilities {
//             // flags:0,
//             // flying_speed:0.0,
//             // walking_speed:0.0,
        }
    }
}
