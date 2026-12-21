#[qexed_packet_macros::packet(id = 0x3c)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EnterCombatEvent {
}
impl EnterCombatEvent {
    pub fn new() -> Self {
        EnterCombatEvent {
        }
    }
}
