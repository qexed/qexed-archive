#[qexed_packet_macros::packet(id = 0x1e)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EntityStatus {
//     // pub entity_id:i32,
//     // pub entity_status:i8,
}
impl EntityStatus {
    pub fn new() -> Self {
        EntityStatus {
//             // entity_id:0,
//             // entity_status:0,
        }
    }
}
