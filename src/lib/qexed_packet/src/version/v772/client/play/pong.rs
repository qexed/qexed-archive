#[qexed_packet_macros::packet(id = 0x2c)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Pong {
//     // pub id:i32,
}
impl Pong {
    pub fn new() -> Self {
        Pong {
//             // id:0,
        }
    }
}
