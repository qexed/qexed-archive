#[qexed_packet_macros::packet(id = 0x33)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetBeaconEffect {
//     // pub primary_effect:Option<qexed_net::net_types::var_int::VarInt>,
//     // pub secondary_effect:Option<qexed_net::net_types::var_int::VarInt>,
}
impl SetBeaconEffect {
    pub fn new() -> Self {
        SetBeaconEffect {
//             // primary_effect:None,
//             // secondary_effect:None,
        }
    }
}
