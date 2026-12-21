#[qexed_packet_macros::packet(id = 0x0e)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct TabComplete {
//     // pub transaction_id:qexed_net::net_types::var_int::VarInt,
//     // pub text:String,
}
impl TabComplete {
    pub fn new() -> Self {
        TabComplete {
//             // transaction_id:qexed_net::net_types::var_int::VarInt(0),
//             // text:"".to_string(),
        }
    }
}
