#[qexed_packet_macros::packet(id = 0x17)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ChatSuggestions {
//     // pub action:qexed_net::net_types::var_int::VarInt,
//     // pub entries:Vec<String>,
}
impl ChatSuggestions {
    pub fn new() -> Self {
        ChatSuggestions {
//             // action:qexed_net::net_types::var_int::VarInt(0),
//             // entries:vec![],
        }
    }
}
