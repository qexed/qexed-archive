#[qexed_packet_macros::packet(id = 0x1c)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct KickDisconnect {
    pub reason:crab_nbt::Nbt,
}
impl KickDisconnect {
    pub fn new() -> Self {
        KickDisconnect {
            reason:crab_nbt::Nbt::default()
        }
    }
}
