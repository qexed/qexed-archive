#[qexed_packet_macros::packet(id = 0x13)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetSlotState {
//     // pub slot_id:qexed_net::net_types::var_int::VarInt,
//     // pub window_id:crate::version::v772::types::Containerid,
//     // pub state:bool,
}
impl SetSlotState {
    pub fn new() -> Self {
        SetSlotState {
//             // slot_id:qexed_net::net_types::var_int::VarInt(0),
//             // window_id:crate::version::v772::types::Containerid::new(),
//             // state:false,
        }
    }
}
