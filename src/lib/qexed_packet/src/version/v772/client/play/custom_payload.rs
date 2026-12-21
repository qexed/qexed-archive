#[qexed_packet_macros::packet(id = 0x15)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct CustomPayload {
//     // pub channel:String,
//     // pub data:qexed_net::net_types::rest_buffer::RestBuffer,
}
impl CustomPayload {
    pub fn new() -> Self {
        CustomPayload {
//             // channel:"".to_string(),
//             // data:qexed_net::net_types::rest_buffer::RestBuffer::new(),
        }
    }
}
