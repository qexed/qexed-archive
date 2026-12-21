#[qexed_packet_macros::packet(id = 0x17)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EditBook {
//     // pub hand:qexed_net::net_types::var_int::VarInt,
//     // pub pages:Vec<String>,
//     // pub title:Option<String>,
}
impl EditBook {
    pub fn new() -> Self {
        EditBook {
//             // hand:qexed_net::net_types::var_int::VarInt(0),
//             // pages:vec![],
//             // title:None,
        }
    }
}
