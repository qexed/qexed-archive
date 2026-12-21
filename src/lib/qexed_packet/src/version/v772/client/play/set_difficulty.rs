#[qexed_packet_macros::packet(id = 0x03)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetDifficulty {
//     // pub new_difficulty:qexed_net::net_types::var_int::VarInt,
//     // 值含义:
//     // 0:peaceful
//     // 1:easy
//     // 2:normal
//     // 3:hard
}
impl SetDifficulty {
    pub fn new() -> Self {
        SetDifficulty {
//             // new_difficulty:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
