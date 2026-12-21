#[qexed_packet_macros::packet(id = 0x04)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ChangeGamemode {
//     // pub mode:qexed_net::net_types::var_int::VarInt,
//     // 值含义:
//     // 0:survival
//     // 1:creative
//     // 2:adventure
//     // 3:spectator
}
impl ChangeGamemode {
    pub fn new() -> Self {
        ChangeGamemode {
//             // mode:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
