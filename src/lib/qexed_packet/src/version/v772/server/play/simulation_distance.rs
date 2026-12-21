#[qexed_packet_macros::packet(id = 0x68)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SimulationDistance {
//     // pub distance:qexed_net::net_types::var_int::VarInt,
}
impl SimulationDistance {
    pub fn new() -> Self {
        SimulationDistance {
//             // distance:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
