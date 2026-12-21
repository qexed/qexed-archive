#[qexed_packet_macros::packet(id = 0x42)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PlayerRotation {
//     // pub yaw:f32,
//     // pub pitch:f32,
}
impl PlayerRotation {
    pub fn new() -> Self {
        PlayerRotation {
//             // yaw:0.0,
//             // pitch:0.0,
        }
    }
}
