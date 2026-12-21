#[qexed_packet_macros::packet(id = 0x7c)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EntityUpdateAttributes {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub properties:Vec<properties>,
}
impl EntityUpdateAttributes {
    pub fn new() -> Self {
        EntityUpdateAttributes {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // properties:vec![],
        }
    }
}
