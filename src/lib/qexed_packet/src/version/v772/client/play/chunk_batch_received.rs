#[qexed_packet_macros::packet(id = 0x0a)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ChunkBatchReceived {
//     // pub chunks_per_tick:f32,
}
impl ChunkBatchReceived {
    pub fn new() -> Self {
        ChunkBatchReceived {
//             // chunks_per_tick:0.0,
        }
    }
}
