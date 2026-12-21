#[qexed_packet_macros::packet(id = 0x71)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct StoreCookie {
}
impl StoreCookie {
    pub fn new() -> Self {
        StoreCookie {
        }
    }
}
