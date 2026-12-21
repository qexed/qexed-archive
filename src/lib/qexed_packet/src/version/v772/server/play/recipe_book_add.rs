#[qexed_packet_macros::packet(id = 0x43)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct RecipeBookAdd {
//     // pub entries:Vec<entries>,
//     // pub replace:bool,
}
impl RecipeBookAdd {
    pub fn new() -> Self {
        RecipeBookAdd {
//             // entries:vec![],
//             // replace:false,
        }
    }
}
