#[qexed_packet_macros::packet(id = 0x4f)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ServerData {
//     // pub icon_bytes:Option<Vec<u8>>,
}
impl ServerData {
    pub fn new() -> Self {
        ServerData {
//             // icon_bytes:None,
        }
    }
}
