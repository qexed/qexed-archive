#[qexed_packet_macros::packet(id = 0x04)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct AcknowledgePlayerDigging {
//     // pub sequence_id:qexed_net::net_types::var_int::VarInt,
}
impl AcknowledgePlayerDigging {
    pub fn new() -> Self {
        AcknowledgePlayerDigging {
//             // sequence_id:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
