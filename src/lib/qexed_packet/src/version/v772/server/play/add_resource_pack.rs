#[qexed_packet_macros::packet(id = 0x4a)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct AddResourcePack {
}
impl AddResourcePack {
    pub fn new() -> Self {
        AddResourcePack {
        }
    }
}
