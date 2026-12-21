use qexed_net::net_types::var_int::VarInt;


/// 握手阶段0号数据包
/// 客户端状态查询以及登录的首个数据包
/// next_state:
/// 1:进入状态阶段
/// 2:进入登录阶段
/// 其中 server_address 字段会被各种模组端,代理端配置。需要单独适配
#[qexed_packet_macros::packet(id = 0x00)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Handshake {
    pub protocol_version: VarInt,
    pub server_address: String,
    pub server_port: u16,
    pub next_state: VarInt,
}
impl Handshake {
    pub fn new() -> Self {
        Handshake {
            protocol_version: VarInt(-1),
            server_address: "localhost".to_string(),
            server_port: 25565,
            next_state: VarInt(2),
        }
    }
}
