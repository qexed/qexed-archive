#[qexed_packet_macros::packet(id = 0x0b)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ClientCommand {
//     // pub action_id:qexed_net::net_types::var_int::VarInt,
}
impl ClientCommand {
    pub fn new() -> Self {
        ClientCommand {
//             // action_id:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
