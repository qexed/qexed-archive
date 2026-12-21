#[qexed_packet_macros::packet(id = 0x76)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EntityTeleport {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub x:f64,
//     // pub y:f64,
//     // pub z:f64,
//     // pub yaw:i8,
//     // pub pitch:i8,
//     // pub on_ground:bool,
}
impl EntityTeleport {
    pub fn new() -> Self {
        EntityTeleport {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // x:0.0,
//             // y:0.0,
//             // z:0.0,
//             // yaw:0,
//             // pitch:0,
//             // on_ground:false,
        }
    }
}
