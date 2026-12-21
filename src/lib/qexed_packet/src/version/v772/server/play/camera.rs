#[qexed_packet_macros::packet(id = 0x56)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Camera {
//     // pub camera_id:qexed_net::net_types::var_int::VarInt,
}
impl Camera {
    pub fn new() -> Self {
        Camera {
//             // camera_id:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
