#[qexed_packet_macros::packet(id = 0x45)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct RecipeBookSettings {
}
impl RecipeBookSettings {
    pub fn new() -> Self {
        RecipeBookSettings {
        }
    }
}
