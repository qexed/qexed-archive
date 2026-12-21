#[qexed_packet_macros::packet(id = 0x44)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct RecipeBookRemove {
//     // pub recipe_ids:Vec<qexed_net::net_types::var_int::VarInt>,
}
impl RecipeBookRemove {
    pub fn new() -> Self {
        RecipeBookRemove {
//             // recipe_ids:vec![],
        }
    }
}
