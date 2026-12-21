#[qexed_packet_macros::packet(id = 0x06)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ChatCommand {
//     // pub command:String,
}
impl ChatCommand {
    pub fn new() -> Self {
        ChatCommand {
//             // command:"".to_string(),
        }
    }
}
