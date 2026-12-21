/// 状态阶段0号数据包
/// 客户端主动发起
/// 此数据包会在客户端发送握手阶段数据包 HandShake 后发送
#[qexed_packet_macros::packet(id = 0x00)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct StatusRequest {}
impl StatusRequest {
    pub fn new() -> Self {StatusRequest {}}
}