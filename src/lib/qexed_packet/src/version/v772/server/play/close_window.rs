#[qexed_packet_macros::packet(id = 0x11)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct CloseWindow {
//     // pub window_id:crate::version::v772::types::Containerid,
}
impl CloseWindow {
    pub fn new() -> Self {
        CloseWindow {
//             // window_id:crate::version::v772::types::Containerid::new(),
        }
    }
}
