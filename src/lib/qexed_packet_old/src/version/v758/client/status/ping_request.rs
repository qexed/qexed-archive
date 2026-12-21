/// 状态阶段1号数据包
/// 客户端主动发起
/// 此数据包会在客户端发送握手阶段数据包 StatusRequest 后发送
#[qexed_packet_macros::packet(id = 0x01)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PingRequest {
    pub payload:i64,
}
impl PingRequest {
    pub fn new() -> Self {
        PingRequest {
            payload:0
        }
    }
}