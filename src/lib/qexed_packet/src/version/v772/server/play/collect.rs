#[qexed_packet_macros::packet(id = 0x75)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Collect {
//     // pub collected_entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub collector_entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub pickup_item_count:qexed_net::net_types::var_int::VarInt,
}
impl Collect {
    pub fn new() -> Self {
        Collect {
//             // collected_entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // collector_entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // pickup_item_count:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
