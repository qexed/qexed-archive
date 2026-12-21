#[qexed_packet_macros::packet(id = 0x16)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetCooldown {
//     // pub cooldown_group:String,
//     // pub cooldown_ticks:qexed_net::net_types::var_int::VarInt,
}
impl SetCooldown {
    pub fn new() -> Self {
        SetCooldown {
//             // cooldown_group:"".to_string(),
//             // cooldown_ticks:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
