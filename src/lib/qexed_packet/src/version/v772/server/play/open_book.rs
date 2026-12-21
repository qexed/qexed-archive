#[qexed_packet_macros::packet(id = 0x33)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct OpenBook {
//     // pub hand:qexed_net::net_types::var_int::VarInt,
}
impl OpenBook {
    pub fn new() -> Self {
        OpenBook {
//             // hand:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
