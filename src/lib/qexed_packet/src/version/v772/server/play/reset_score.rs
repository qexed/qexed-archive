#[qexed_packet_macros::packet(id = 0x48)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ResetScore {
//     // pub entity_name:String,
//     // pub objective_name:Option<String>,
}
impl ResetScore {
    pub fn new() -> Self {
        ResetScore {
//             // entity_name:"".to_string(),
//             // objective_name:None,
        }
    }
}
