#[qexed_packet_macros::packet(id = 0x3d)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Spectate {
//     // pub target:uuid::Uuid,
}
impl Spectate {
    pub fn new() -> Self {
        Spectate {
//             // target:uuid::Uuid::nil(),
        }
    }
}
