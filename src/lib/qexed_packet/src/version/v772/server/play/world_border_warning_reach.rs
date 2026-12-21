#[qexed_packet_macros::packet(id = 0x55)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct WorldBorderWarningReach {
//     // pub warning_blocks:qexed_net::net_types::var_int::VarInt,
}
impl WorldBorderWarningReach {
    pub fn new() -> Self {
        WorldBorderWarningReach {
//             // warning_blocks:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
