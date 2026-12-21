#[qexed_packet_macros::packet(id = 0x36)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Ping {
//     // pub id:i32,
}
impl Ping {
    pub fn new() -> Self {
        Ping {
//             // id:0,
        }
    }
}
