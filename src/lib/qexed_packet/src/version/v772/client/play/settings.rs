#[qexed_packet_macros::packet(id = 0x0d)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Settings {
}
impl Settings {
    pub fn new() -> Self {
        Settings {
        }
    }
}
