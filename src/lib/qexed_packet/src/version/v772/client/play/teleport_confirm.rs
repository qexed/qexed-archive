#[qexed_packet_macros::packet(id = 0x00)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct TeleportConfirm {
//     // pub teleport_id:qexed_net::net_types::var_int::VarInt,
}
impl TeleportConfirm {
    pub fn new() -> Self {
        TeleportConfirm {
//             // teleport_id:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
