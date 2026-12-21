#[qexed_packet_macros::packet(id = 0x00)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct LoginStart {
    pub username:String,
    pub player_uuid:uuid::Uuid,
}
impl LoginStart {
    pub fn new() -> Self {
        LoginStart {
            username:"".to_string(),
            player_uuid:uuid::Uuid::nil(),
        }
    }
}
