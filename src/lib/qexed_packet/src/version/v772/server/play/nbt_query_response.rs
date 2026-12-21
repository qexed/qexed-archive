#[qexed_packet_macros::packet(id = 0x74)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct NbtQueryResponse {
//     // pub transaction_id:qexed_net::net_types::var_int::VarInt,
}
impl NbtQueryResponse {
    pub fn new() -> Self {
        NbtQueryResponse {
//             // transaction_id:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
