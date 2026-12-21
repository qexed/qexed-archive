#[qexed_packet_macros::packet(id = 0x41)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct CustomClickAction {
}
impl CustomClickAction {
    pub fn new() -> Self {
        CustomClickAction {
        }
    }
}
