#[qexed_packet_macros::packet(id = 0x00)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct StatusResponse {
    pub json_response:serde_json::Value,
}
impl StatusResponse {
    pub fn new() -> Self {StatusResponse {json_response:serde_json::Value::String("{}".to_owned())}}
}