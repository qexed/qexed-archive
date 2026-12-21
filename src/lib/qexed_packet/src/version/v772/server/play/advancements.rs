#[qexed_packet_macros::packet(id = 0x7b)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Advancements {
//     // pub reset:bool,
//     // pub advancement_mapping:Vec<advancementMapping>,
//     // pub identifiers:Vec<String>,
//     // pub progress_mapping:Vec<progressMapping>,
//     // pub show_advancements:bool,
}
impl Advancements {
    pub fn new() -> Self {
        Advancements {
//             // reset:false,
//             // advancement_mapping:vec![],
//             // identifiers:vec![],
//             // progress_mapping:vec![],
//             // show_advancements:false,
        }
    }
}
