#[qexed_packet_macros::packet(id = 0x2d)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct RecipeBook {
//     // pub book_id:qexed_net::net_types::var_int::VarInt,
//     // pub book_open:bool,
//     // pub filter_active:bool,
}
impl RecipeBook {
    pub fn new() -> Self {
        RecipeBook {
//             // book_id:qexed_net::net_types::var_int::VarInt(0),
//             // book_open:false,
//             // filter_active:false,
        }
    }
}
