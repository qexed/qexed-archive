#[qexed_packet_macros::packet(id = 0x1b)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct KeepAlive {
    pub keep_alive_id:i64,
}
impl KeepAlive {
    pub fn new() -> Self {
        KeepAlive {
            keep_alive_id:0,
        }
    }
}
