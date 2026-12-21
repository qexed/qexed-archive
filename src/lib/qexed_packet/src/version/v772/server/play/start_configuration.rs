#[qexed_packet_macros::packet(id = 0x6f)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct StartConfiguration {
}
impl StartConfiguration {
    pub fn new() -> Self {
        StartConfiguration {
        }
    }
}
