#[qexed_packet_macros::packet(id = 0x34)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct HeldItemSlot {
//     // pub slot_id:i16,
}
impl HeldItemSlot {
    pub fn new() -> Self {
        HeldItemSlot {
//             // slot_id:0,
        }
    }
}
