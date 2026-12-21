#[qexed_packet_macros::packet(id = 0x09)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ChatSessionUpdate {
//     // pub session_uuid:uuid::Uuid,
//     // pub expire_time:i64,
//     // pub public_key:Vec<u8>,
//     // pub signature:Vec<u8>,
}
impl ChatSessionUpdate {
    pub fn new() -> Self {
        ChatSessionUpdate {
//             // session_uuid:uuid::Uuid::nil(),
//             // expire_time:0,
//             // public_key:vec![],
//             // signature:vec![],
        }
    }
}
