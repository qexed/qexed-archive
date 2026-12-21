#[qexed_packet_macros::packet(id = 0xfe)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct LegacyServerListPing {
    pub payload:u8,
}
impl LegacyServerListPing {
    pub fn new() -> Self {
        LegacyServerListPing {
            payload:0,
        }
    }
}
