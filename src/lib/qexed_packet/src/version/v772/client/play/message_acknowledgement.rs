#[qexed_packet_macros::packet(id = 0x05)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct MessageAcknowledgement {
//     // pub count:qexed_net::net_types::var_int::VarInt,
}
impl MessageAcknowledgement {
    pub fn new() -> Self {
        MessageAcknowledgement {
//             // count:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
