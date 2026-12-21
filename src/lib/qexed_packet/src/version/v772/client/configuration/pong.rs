#[qexed_packet_macros::packet(id = 0x05)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Pong {
    pub id:i32,
}
impl Pong {
    pub fn new() -> Self {
        Pong {
            id:0,
        }
    }
}
