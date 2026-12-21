#[qexed_packet_macros::packet(id = 0x06)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct TileEntityData {
//     // pub location:crate::version::v772::types::Position,
//     // pub action:qexed_net::net_types::var_int::VarInt,
}
impl TileEntityData {
    pub fn new() -> Self {
        TileEntityData {
//             // location:crate::version::v772::types::Position::new(),
//             // action:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
