#[qexed_packet_macros::packet(id = 0x18)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct QueryEntityNbt {
//     // pub transaction_id:qexed_net::net_types::var_int::VarInt,
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
}
impl QueryEntityNbt {
    pub fn new() -> Self {
        QueryEntityNbt {
//             // transaction_id:qexed_net::net_types::var_int::VarInt(0),
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
