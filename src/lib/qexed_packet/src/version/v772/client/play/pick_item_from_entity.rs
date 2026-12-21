#[qexed_packet_macros::packet(id = 0x24)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PickItemFromEntity {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub include_data:bool,
}
impl PickItemFromEntity {
    pub fn new() -> Self {
        PickItemFromEntity {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // include_data:false,
        }
    }
}
