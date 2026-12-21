#[qexed_packet_macros::packet(id = 0x10)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ServerLinks {
}
impl ServerLinks {
    pub fn new() -> Self {
        ServerLinks {
        }
    }
}
