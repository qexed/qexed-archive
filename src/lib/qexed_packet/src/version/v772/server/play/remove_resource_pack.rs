#[qexed_packet_macros::packet(id = 0x49)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct RemoveResourcePack {
}
impl RemoveResourcePack {
    pub fn new() -> Self {
        RemoveResourcePack {
        }
    }
}
