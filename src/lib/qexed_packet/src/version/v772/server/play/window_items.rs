#[qexed_packet_macros::packet(id = 0x12)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct WindowItems {
//     // pub window_id:crate::version::v772::types::Containerid,
//     // pub state_id:qexed_net::net_types::var_int::VarInt,
//     // pub items:Vec<crate::version::v772::types::Slot>,
//     // pub carried_item:crate::version::v772::types::Slot,
}
impl WindowItems {
    pub fn new() -> Self {
        WindowItems {
//             // window_id:crate::version::v772::types::Containerid::new(),
//             // state_id:qexed_net::net_types::var_int::VarInt(0),
//             // items:vec![],
//             // carried_item:crate::version::v772::types::Slot::new(),
        }
    }
}
