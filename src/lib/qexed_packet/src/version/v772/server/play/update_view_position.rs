#[qexed_packet_macros::packet(id = 0x57)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct UpdateViewPosition {
//     // pub chunk_x:qexed_net::net_types::var_int::VarInt,
//     // pub chunk_z:qexed_net::net_types::var_int::VarInt,
}
impl UpdateViewPosition {
    pub fn new() -> Self {
        UpdateViewPosition {
//             // chunk_x:qexed_net::net_types::var_int::VarInt(0),
//             // chunk_z:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
