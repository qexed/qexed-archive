#[qexed_packet_macros::packet(id = 0x0c)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ChunkBatchStart {
}
impl ChunkBatchStart {
    pub fn new() -> Self {
        ChunkBatchStart {
        }
    }
}
