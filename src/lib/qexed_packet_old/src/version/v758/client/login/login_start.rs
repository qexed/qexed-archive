
/// 登录阶段0号数据包
/// 登录开始
#[qexed_packet_macros::packet(id = 0x00)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct LoginStart {
    pub player_name:String,
    pub player_uuid:uuid::Uuid,
}
impl LoginStart {
    pub fn new() -> Self {
        LoginStart {
            player_name:"".to_string(),
            player_uuid:uuid::Uuid::nil(),
        }
    }
}
