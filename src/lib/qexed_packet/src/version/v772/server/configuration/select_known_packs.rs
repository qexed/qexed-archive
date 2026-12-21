use crate::version::v772::types::KnownPacks;

#[qexed_packet_macros::packet(id = 0x0e)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SelectKnownPacks {
    pub known_packs: Vec<KnownPacks>,
}


impl SelectKnownPacks {
    pub fn new() -> Self {
        SelectKnownPacks {
            known_packs: vec![],
        }
    }
}
