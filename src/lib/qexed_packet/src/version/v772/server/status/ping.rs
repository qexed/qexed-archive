#[qexed_packet_macros::packet(id = 0x01)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Ping {
    pub time:i64,
}
impl Ping {
    pub fn new() -> Self {
        Ping {
            time:0,
        }
    }
}
