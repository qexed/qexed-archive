#[qexed_packet_macros::packet(id = 0x2a)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PlayerInput {
//     // pub inputs:u8,
//     // 值含义(自己位操作判断):
//     // forward
//     // backward
//     // left
//     // right
//     // jump
//     // shift
//     // sprint
}
impl PlayerInput {
    pub fn new() -> Self {
        PlayerInput {
//             // inputs:0,
        }
    }
}
