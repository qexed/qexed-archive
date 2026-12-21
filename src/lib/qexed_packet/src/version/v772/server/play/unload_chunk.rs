#[qexed_packet_macros::packet(id = 0x21)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct UnloadChunk {
//     // pub chunk_z:i32,
//     // pub chunk_x:i32,
}
impl UnloadChunk {
    pub fn new() -> Self {
        UnloadChunk {
//             // chunk_z:0,
//             // chunk_x:0,
        }
    }
}
