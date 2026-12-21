#[qexed_packet_macros::packet(id = 0x03)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct LoginAcknowledged {
}
impl LoginAcknowledged {
    pub fn new() -> Self {
        LoginAcknowledged {
        }
    }
}
