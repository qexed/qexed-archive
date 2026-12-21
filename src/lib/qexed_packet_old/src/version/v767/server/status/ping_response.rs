/// 握手阶段1号数据包
/// 客户端发送 握手阶段 PingRequest 后需要立即返回
#[qexed_packet_macros::packet(id = 0x01)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PingResponse {
    pub payload:i64,
}
impl PingResponse {
    pub fn new() -> Self {PingResponse {payload:0}}
}