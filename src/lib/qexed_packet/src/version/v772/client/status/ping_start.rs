#[qexed_packet_macros::packet(id = 0x00)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PingStart {
}
impl PingStart {
    pub fn new() -> Self {
        PingStart {
        }
    }
}
