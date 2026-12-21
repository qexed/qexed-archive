#[qexed_packet_macros::packet(id = 0x58)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct UpdateViewDistance {
//     // pub view_distance:qexed_net::net_types::var_int::VarInt,
}
impl UpdateViewDistance {
    pub fn new() -> Self {
        UpdateViewDistance {
//             // view_distance:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
