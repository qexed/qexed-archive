#[qexed_packet_macros::packet(id = 0x1b)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct HideMessage {
//     // pub id:qexed_net::net_types::var_int::VarInt,
//     // pub signature:signature,
}
impl HideMessage {
    pub fn new() -> Self {
        HideMessage {
//             // id:qexed_net::net_types::var_int::VarInt(0),
//             // signature:signature::new(),
        }
    }
}
