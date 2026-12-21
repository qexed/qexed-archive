#[qexed_packet_macros::packet(id = 0x6b)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetTitleText {
}
impl SetTitleText {
    pub fn new() -> Self {
        SetTitleText {
        }
    }
}
