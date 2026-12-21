#[qexed_packet_macros::packet(id = 0x1f)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Look {
//     // pub yaw:f32,
//     // pub pitch:f32,
}
impl Look {
    pub fn new() -> Self {
        Look {
//             // yaw:0.0,
//             // pitch:0.0,
        }
    }
}
