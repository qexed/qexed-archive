#[qexed_packet_macros::packet(id = 0x3b)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EndCombatEvent {
//     // pub duration:qexed_net::net_types::var_int::VarInt,
}
impl EndCombatEvent {
    pub fn new() -> Self {
        EndCombatEvent {
//             // duration:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
