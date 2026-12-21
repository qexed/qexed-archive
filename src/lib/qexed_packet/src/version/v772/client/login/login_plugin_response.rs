#[qexed_packet_macros::packet(id = 0x02)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct LoginPluginResponse {
    pub message_id:qexed_net::net_types::var_int::VarInt,
    pub data:Option<qexed_net::net_types::rest_buffer::RestBuffer>,
}
impl LoginPluginResponse {
    pub fn new() -> Self {
        LoginPluginResponse {
            message_id:qexed_net::net_types::var_int::VarInt(0),
            data:None,
        }
    }
}
