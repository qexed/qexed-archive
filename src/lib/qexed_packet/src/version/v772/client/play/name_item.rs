#[qexed_packet_macros::packet(id = 0x2f)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct NameItem {
//     // pub name:String,
}
impl NameItem {
    pub fn new() -> Self {
        NameItem {
//             // name:"".to_string(),
        }
    }
}
