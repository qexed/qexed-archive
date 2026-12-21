#[qexed_packet_macros::packet(id = 0x34)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct OpenWindow {
//     // pub window_id:qexed_net::net_types::var_int::VarInt,
//     // pub inventory_type:qexed_net::net_types::var_int::VarInt,
}
impl OpenWindow {
    pub fn new() -> Self {
        OpenWindow {
//             // window_id:qexed_net::net_types::var_int::VarInt(0),
//             // inventory_type:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
