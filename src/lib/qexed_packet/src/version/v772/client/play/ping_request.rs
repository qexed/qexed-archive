#[qexed_packet_macros::packet(id = 0x25)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PingRequest {
//     // pub id:i64,
}
impl PingRequest {
    pub fn new() -> Self {
        PingRequest {
//             // id:0,
        }
    }
}
