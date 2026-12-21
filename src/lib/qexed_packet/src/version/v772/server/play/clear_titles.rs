#[qexed_packet_macros::packet(id = 0x0e)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ClearTitles {
//     // pub reset:bool,
}
impl ClearTitles {
    pub fn new() -> Self {
        ClearTitles {
//             // reset:false,
        }
    }
}
