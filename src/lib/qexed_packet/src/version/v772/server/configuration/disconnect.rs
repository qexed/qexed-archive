#[qexed_packet_macros::packet(id = 0x02)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Disconnect {
}
impl Disconnect {
    pub fn new() -> Self {
        Disconnect {
        }
    }
}
