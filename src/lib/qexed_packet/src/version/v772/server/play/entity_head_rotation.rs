#[qexed_packet_macros::packet(id = 0x4c)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EntityHeadRotation {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub head_yaw:i8,
}
impl EntityHeadRotation {
    pub fn new() -> Self {
        EntityHeadRotation {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // head_yaw:0,
        }
    }
}
