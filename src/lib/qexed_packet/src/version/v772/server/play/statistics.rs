#[qexed_packet_macros::packet(id = 0x03)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Statistics {
//     // pub entries:Vec<entries>,
}
impl Statistics {
    pub fn new() -> Self {
        Statistics {
//             // entries:vec![],
        }
    }
}
