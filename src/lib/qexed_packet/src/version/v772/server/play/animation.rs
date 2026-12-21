#[qexed_packet_macros::packet(id = 0x02)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Animation {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub animation:u8,
}
impl Animation {
    pub fn new() -> Self {
        Animation {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // animation:0,
        }
    }
}
