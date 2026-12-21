#[qexed_packet_macros::packet(id = 0x2e)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct DisplayedRecipe {
//     // pub recipe_id:qexed_net::net_types::var_int::VarInt,
}
impl DisplayedRecipe {
    pub fn new() -> Self {
        DisplayedRecipe {
//             // recipe_id:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
