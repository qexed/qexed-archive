#[qexed_packet_macros::packet(id = 0x80)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetProjectilePower {
//     // pub id:qexed_net::net_types::var_int::VarInt,
//     // pub acceleration_power:f64,
}
impl SetProjectilePower {
    pub fn new() -> Self {
        SetProjectilePower {
//             // id:qexed_net::net_types::var_int::VarInt(0),
//             // acceleration_power:0.0,
        }
    }
}
