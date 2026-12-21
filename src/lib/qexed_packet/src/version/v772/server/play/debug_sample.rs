#[qexed_packet_macros::packet(id = 0x1a)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct DebugSample {
//     // pub sample:Vec<i64>,
//     // pub r#type:qexed_net::net_types::var_int::VarInt,
}
impl DebugSample {
    pub fn new() -> Self {
        DebugSample {
//             // sample:vec![],
//             // r#type:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
