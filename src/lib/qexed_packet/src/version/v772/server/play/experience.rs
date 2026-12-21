#[qexed_packet_macros::packet(id = 0x60)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Experience {
//     // pub experience_bar:f32,
//     // pub level:qexed_net::net_types::var_int::VarInt,
//     // pub total_experience:qexed_net::net_types::var_int::VarInt,
}
impl Experience {
    pub fn new() -> Self {
        Experience {
//             // experience_bar:0.0,
//             // level:qexed_net::net_types::var_int::VarInt(0),
//             // total_experience:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
