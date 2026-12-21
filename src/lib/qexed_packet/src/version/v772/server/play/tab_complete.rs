#[qexed_packet_macros::packet(id = 0x0f)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct TabComplete {
//     // pub transaction_id:qexed_net::net_types::var_int::VarInt,
//     // pub start:qexed_net::net_types::var_int::VarInt,
//     // pub length:qexed_net::net_types::var_int::VarInt,
//     // pub matches:Vec<matches>,
}
impl TabComplete {
    pub fn new() -> Self {
        TabComplete {
//             // transaction_id:qexed_net::net_types::var_int::VarInt(0),
//             // start:qexed_net::net_types::var_int::VarInt(0),
//             // length:qexed_net::net_types::var_int::VarInt(0),
//             // matches:vec![],
        }
    }
}
