#[qexed_packet_macros::packet(id = 0x3e)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PlayerRemove {
//     // pub players:Vec<uuid::Uuid>,
}
impl PlayerRemove {
    pub fn new() -> Self {
        PlayerRemove {
//             // players:vec![],
        }
    }
}
