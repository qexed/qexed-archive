#[qexed_packet_macros::packet(id = 0x08)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct CustomClickAction {
}
impl CustomClickAction {
    pub fn new() -> Self {
        CustomClickAction {
        }
    }
}
