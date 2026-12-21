#[qexed_packet_macros::packet(id = 0x62)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct HeldItemSlot {
//     // pub slot:qexed_net::net_types::var_int::VarInt,
}
impl HeldItemSlot {
    pub fn new() -> Self {
        HeldItemSlot {
//             // slot:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
