#[qexed_packet_macros::packet(id = 0x37)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PingResponse {
//     // pub id:i64,
}
impl PingResponse {
    pub fn new() -> Self {
        PingResponse {
//             // id:0,
        }
    }
}
