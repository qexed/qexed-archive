#[qexed_packet_macros::packet(id = 0x64)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetPassengers {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub passengers:Vec<qexed_net::net_types::var_int::VarInt>,
}
impl SetPassengers {
    pub fn new() -> Self {
        SetPassengers {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // passengers:vec![],
        }
    }
}
