#[qexed_packet_macros::packet(id = 0x20)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Flying {
}
impl Flying {
    pub fn new() -> Self {
        Flying {
        }
    }
}
