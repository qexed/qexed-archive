#[qexed_packet_macros::packet(id = 0x32)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SelectTrade {
//     // pub slot:qexed_net::net_types::var_int::VarInt,
}
impl SelectTrade {
    pub fn new() -> Self {
        SelectTrade {
//             // slot:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
