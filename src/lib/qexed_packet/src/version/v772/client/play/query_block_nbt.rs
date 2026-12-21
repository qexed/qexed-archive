#[qexed_packet_macros::packet(id = 0x01)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct QueryBlockNbt {
//     // pub transaction_id:qexed_net::net_types::var_int::VarInt,
//     // pub location:crate::version::v772::types::Position,
}
impl QueryBlockNbt {
    pub fn new() -> Self {
        QueryBlockNbt {
//             // transaction_id:qexed_net::net_types::var_int::VarInt(0),
//             // location:crate::version::v772::types::Position::new(),
        }
    }
}
