#[qexed_packet_macros::packet(id = 0x5d)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct AttachEntity {
//     // pub entity_id:i32,
//     // pub vehicle_id:i32,
}
impl AttachEntity {
    pub fn new() -> Self {
        AttachEntity {
//             // entity_id:0,
//             // vehicle_id:0,
        }
    }
}
