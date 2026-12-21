#[qexed_packet_macros::packet(id = 0x2b)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PlayerLoaded {
}
impl PlayerLoaded {
    pub fn new() -> Self {
        PlayerLoaded {
        }
    }
}
