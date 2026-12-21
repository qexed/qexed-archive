#[qexed_packet_macros::packet(id = 0x40)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct UseItem {
//     // pub hand:qexed_net::net_types::var_int::VarInt,
//     // pub sequence:qexed_net::net_types::var_int::VarInt,
//     // pub rotation:crate::version::v772::types::Vec2f,
}
impl UseItem {
    pub fn new() -> Self {
        UseItem {
//             // hand:qexed_net::net_types::var_int::VarInt(0),
//             // sequence:qexed_net::net_types::var_int::VarInt(0),
//             // rotation:crate::version::v772::types::Vec2f::new(),
        }
    }
}
