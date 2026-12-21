#[qexed_packet_macros::packet(id = 0x47)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct RemoveEntityEffect {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub effect_id:qexed_net::net_types::var_int::VarInt,
}
impl RemoveEntityEffect {
    pub fn new() -> Self {
        RemoveEntityEffect {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // effect_id:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
