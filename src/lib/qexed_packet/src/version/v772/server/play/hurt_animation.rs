#[qexed_packet_macros::packet(id = 0x24)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct HurtAnimation {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub yaw:f32,
}
impl HurtAnimation {
    pub fn new() -> Self {
        HurtAnimation {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // yaw:0.0,
        }
    }
}
