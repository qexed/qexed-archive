#[qexed_packet_macros::packet(id = 0x11)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ClearDialog {
}
impl ClearDialog {
    pub fn new() -> Self {
        ClearDialog {
        }
    }
}
