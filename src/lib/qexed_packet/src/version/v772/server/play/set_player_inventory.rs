#[qexed_packet_macros::packet(id = 0x65)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetPlayerInventory {
//     // pub slot_id:qexed_net::net_types::var_int::VarInt,
//     // pub contents:crate::version::v772::types::Slot,
}
impl SetPlayerInventory {
    pub fn new() -> Self {
        SetPlayerInventory {
//             // slot_id:qexed_net::net_types::var_int::VarInt(0),
//             // contents:crate::version::v772::types::Slot::new(),
        }
    }
}
