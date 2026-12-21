#[qexed_packet_macros::packet(id = 0x79)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct StepTick {
//     // pub tick_steps:qexed_net::net_types::var_int::VarInt,
}
impl StepTick {
    pub fn new() -> Self {
        StepTick {
//             // tick_steps:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
