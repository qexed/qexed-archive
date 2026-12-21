#[qexed_packet_macros::packet(id = 0x54)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct WorldBorderWarningDelay {
//     // pub warning_time:qexed_net::net_types::var_int::VarInt,
}
impl WorldBorderWarningDelay {
    pub fn new() -> Self {
        WorldBorderWarningDelay {
//             // warning_time:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
