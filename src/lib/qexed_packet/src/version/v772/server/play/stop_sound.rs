#[qexed_packet_macros::packet(id = 0x70)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct StopSound {
//     // pub flags:i8,
//     // pub source:source,
//     // pub sound:sound,
}
impl StopSound {
    pub fn new() -> Self {
        StopSound {
//             // flags:0,
//             // source:source::new(),
//             // sound:sound::new(),
        }
    }
}
