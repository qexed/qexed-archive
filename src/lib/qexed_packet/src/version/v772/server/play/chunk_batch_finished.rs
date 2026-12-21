#[qexed_packet_macros::packet(id = 0x0b)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ChunkBatchFinished {
//     // pub batch_size:qexed_net::net_types::var_int::VarInt,
}
impl ChunkBatchFinished {
    pub fn new() -> Self {
        ChunkBatchFinished {
//             // batch_size:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
