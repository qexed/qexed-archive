#[qexed_packet_macros::packet(id = 0x52)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct WorldBorderLerpSize {
//     // pub old_diameter:f64,
//     // pub new_diameter:f64,
//     // pub speed:qexed_net::net_types::var_int::VarInt,
}
impl WorldBorderLerpSize {
    pub fn new() -> Self {
        WorldBorderLerpSize {
//             // old_diameter:0.0,
//             // new_diameter:0.0,
//             // speed:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
