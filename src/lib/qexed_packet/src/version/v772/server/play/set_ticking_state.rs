#[qexed_packet_macros::packet(id = 0x78)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetTickingState {
//     // pub tick_rate:f32,
//     // pub is_frozen:bool,
}
impl SetTickingState {
    pub fn new() -> Self {
        SetTickingState {
//             // tick_rate:0.0,
//             // is_frozen:false,
        }
    }
}
