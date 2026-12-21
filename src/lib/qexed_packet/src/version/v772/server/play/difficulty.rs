#[qexed_packet_macros::packet(id = 0x0a)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Difficulty {
//     // pub difficulty:qexed_net::net_types::var_int::VarInt,
//     // 值含义:
//     // 0:peaceful
//     // 1:easy
//     // 2:normal
//     // 3:hard
//     // pub difficulty_locked:bool,
}
impl Difficulty {
    pub fn new() -> Self {
        Difficulty {
//             // difficulty:qexed_net::net_types::var_int::VarInt(0),
//             // difficulty_locked:false,
        }
    }
}
