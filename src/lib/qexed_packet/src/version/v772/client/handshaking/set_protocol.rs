#[qexed_packet_macros::packet(id = 0x00)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetProtocol {
    pub protocol_version:qexed_net::net_types::var_int::VarInt,
    pub server_host:String,
    pub server_port:u16,
    pub next_state:qexed_net::net_types::var_int::VarInt,
}
impl SetProtocol {
    pub fn new() -> Self {
        SetProtocol {
            protocol_version:qexed_net::net_types::var_int::VarInt(0),
            server_host:"".to_string(),
            server_port:0,
            next_state:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
