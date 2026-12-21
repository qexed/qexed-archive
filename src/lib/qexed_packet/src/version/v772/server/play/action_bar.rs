#[qexed_packet_macros::packet(id = 0x50)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ActionBar {
}
impl ActionBar {
    pub fn new() -> Self {
        ActionBar {
        }
    }
}
