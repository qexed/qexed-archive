#[qexed_packet_macros::packet(id = 0x6a)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct UpdateTime {
//     // pub age:i64,
//     // pub time:i64,
//     // pub tick_day_time:bool,
}
impl UpdateTime {
    pub fn new() -> Self {
        UpdateTime {
//             // age:0,
//             // time:0,
//             // tick_day_time:false,
        }
    }
}
