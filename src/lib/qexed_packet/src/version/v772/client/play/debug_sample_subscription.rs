#[qexed_packet_macros::packet(id = 0x16)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct DebugSampleSubscription {
//     // pub r#type:qexed_net::net_types::var_int::VarInt,
}
impl DebugSampleSubscription {
    pub fn new() -> Self {
        DebugSampleSubscription {
//             // r#type:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
