#[qexed_packet_macros::packet(id = 0x08)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ChatMessage {
//     // pub message:String,
//     // pub timestamp:i64,
//     // pub salt:i64,
//     // pub offset:qexed_net::net_types::var_int::VarInt,
//     // pub acknowledged:[u8; 3],
//     // pub checksum:i8,
}
impl ChatMessage {
    pub fn new() -> Self {
        ChatMessage {
//             // message:"".to_string(),
//             // timestamp:0,
//             // salt:0,
//             // offset:qexed_net::net_types::var_int::VarInt(0),
//             // acknowledged:[0u8; 3],
//             // checksum:0,
        }
    }
}
