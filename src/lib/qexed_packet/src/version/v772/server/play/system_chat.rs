#[qexed_packet_macros::packet(id = 0x72)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SystemChat {
//     // pub is_action_bar:bool,
}
impl SystemChat {
    pub fn new() -> Self {
        SystemChat {
//             // is_action_bar:false,
        }
    }
}
