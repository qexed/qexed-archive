#[qexed_packet_macros::packet(id = 0x69)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetTitleSubtitle {
}
impl SetTitleSubtitle {
    pub fn new() -> Self {
        SetTitleSubtitle {
        }
    }
}
