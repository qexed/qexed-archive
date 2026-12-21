#[qexed_packet_macros::packet(id = 0x30)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct MoveMinecart {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub steps:Vec<steps>,
}
impl MoveMinecart {
    pub fn new() -> Self {
        MoveMinecart {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // steps:vec![],
        }
    }
}
