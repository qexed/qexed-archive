#[qexed_packet_macros::packet(id = 0x28)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct BlockDig {
//     // pub status:qexed_net::net_types::var_int::VarInt,
//     // pub location:crate::version::v772::types::Position,
//     // pub face:i8,
//     // pub sequence:qexed_net::net_types::var_int::VarInt,
}
impl BlockDig {
    pub fn new() -> Self {
        BlockDig {
//             // status:qexed_net::net_types::var_int::VarInt(0),
//             // location:crate::version::v772::types::Position::new(),
//             // face:0,
//             // sequence:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
