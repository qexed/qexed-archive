#[qexed_packet_macros::packet(id = 0x3d)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct DeathCombatEvent {
//     // pub player_id:qexed_net::net_types::var_int::VarInt,
}
impl DeathCombatEvent {
    pub fn new() -> Self {
        DeathCombatEvent {
//             // player_id:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
