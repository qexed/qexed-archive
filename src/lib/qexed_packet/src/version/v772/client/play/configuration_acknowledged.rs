#[qexed_packet_macros::packet(id = 0x0f)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ConfigurationAcknowledged {
}
impl ConfigurationAcknowledged {
    pub fn new() -> Self {
        ConfigurationAcknowledged {
        }
    }
}
