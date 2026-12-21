#[qexed_packet_macros::packet(id = 0x08)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct BlockChange {
//     // pub location:crate::version::v772::types::Position,
//     // pub r#type:qexed_net::net_types::var_int::VarInt,
}
impl BlockChange {
    pub fn new() -> Self {
        BlockChange {
//             // location:crate::version::v772::types::Position::new(),
//             // r#type:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
