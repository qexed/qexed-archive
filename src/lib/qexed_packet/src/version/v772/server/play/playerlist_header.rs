#[qexed_packet_macros::packet(id = 0x73)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PlayerlistHeader {
}
impl PlayerlistHeader {
    pub fn new() -> Self {
        PlayerlistHeader {
        }
    }
}
