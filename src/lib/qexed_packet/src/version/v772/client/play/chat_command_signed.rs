#[qexed_packet_macros::packet(id = 0x07)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ChatCommandSigned {
//     // pub command:String,
//     // pub timestamp:i64,
//     // pub salt:i64,
//     // pub argument_signatures:Vec<argumentSignatures>,
//     // pub message_count:qexed_net::net_types::var_int::VarInt,
//     // pub acknowledged:[u8; 3],
//     // pub checksum:i8,
}
impl ChatCommandSigned {
    pub fn new() -> Self {
        ChatCommandSigned {
//             // command:"".to_string(),
//             // timestamp:0,
//             // salt:0,
//             // argument_signatures:vec![],
//             // message_count:qexed_net::net_types::var_int::VarInt(0),
//             // acknowledged:[0u8; 3],
//             // checksum:0,
        }
    }
}
