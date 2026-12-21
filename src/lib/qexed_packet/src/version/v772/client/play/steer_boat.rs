#[qexed_packet_macros::packet(id = 0x22)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SteerBoat {
//     // pub left_paddle:bool,
//     // pub right_paddle:bool,
}
impl SteerBoat {
    pub fn new() -> Self {
        SteerBoat {
//             // left_paddle:false,
//             // right_paddle:false,
        }
    }
}
