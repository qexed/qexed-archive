#[qexed_packet_macros::packet(id = 0x07)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SelectKnownPacks {
    pub entries:Vec<crate::version::v772::types::KnownPacks>,
}
impl SelectKnownPacks {
    pub fn new() -> Self {
        SelectKnownPacks {
            entries:vec![]
        }
    }
}