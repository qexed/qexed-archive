#[qexed_packet_macros::packet(id = 0x00)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ServerInfo {
    pub response:serde_json::Value,
}
impl ServerInfo {
    pub fn new() -> Self {
        ServerInfo {
            response:serde_json::Value::String("{}".to_owned()),
        }
    }
}
