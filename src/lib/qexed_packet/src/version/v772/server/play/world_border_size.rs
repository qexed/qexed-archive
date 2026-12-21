#[qexed_packet_macros::packet(id = 0x53)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct WorldBorderSize {
//     // pub diameter:f64,
}
impl WorldBorderSize {
    pub fn new() -> Self {
        WorldBorderSize {
//             // diameter:0.0,
        }
    }
}
