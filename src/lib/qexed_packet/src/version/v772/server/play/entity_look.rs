#[qexed_packet_macros::packet(id = 0x31)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EntityLook {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub yaw:i8,
//     // pub pitch:i8,
//     // pub on_ground:bool,
}
impl EntityLook {
    pub fn new() -> Self {
        EntityLook {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // yaw:0,
//             // pitch:0,
//             // on_ground:false,
        }
    }
}
