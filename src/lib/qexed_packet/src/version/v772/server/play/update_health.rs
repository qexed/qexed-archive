#[qexed_packet_macros::packet(id = 0x61)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct UpdateHealth {
//     // pub health:f32,
//     // pub food:qexed_net::net_types::var_int::VarInt,
//     // pub food_saturation:f32,
}
impl UpdateHealth {
    pub fn new() -> Self {
        UpdateHealth {
//             // health:0.0,
//             // food:qexed_net::net_types::var_int::VarInt(0),
//             // food_saturation:0.0,
        }
    }
}
