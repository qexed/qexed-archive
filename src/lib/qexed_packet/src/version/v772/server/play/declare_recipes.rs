#[qexed_packet_macros::packet(id = 0x7e)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct DeclareRecipes {
//     // pub recipes:Vec<recipes>,
//     // pub stone_cutter_recipes:Vec<stoneCutterRecipes>,
}
impl DeclareRecipes {
    pub fn new() -> Self {
        DeclareRecipes {
//             // recipes:vec![],
//             // stone_cutter_recipes:vec![],
        }
    }
}
