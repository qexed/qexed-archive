#[qexed_packet_macros::packet(id = 0x6c)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetTitleTime {
//     // pub fade_in:i32,
//     // pub stay:i32,
//     // pub fade_out:i32,
}
impl SetTitleTime {
    pub fn new() -> Self {
        SetTitleTime {
//             // fade_in:0,
//             // stay:0,
//             // fade_out:0,
        }
    }
}
