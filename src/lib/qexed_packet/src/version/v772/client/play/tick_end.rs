#[qexed_packet_macros::packet(id = 0x0c)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct TickEnd {
}
impl TickEnd {
    pub fn new() -> Self {
        TickEnd {
        }
    }
}
