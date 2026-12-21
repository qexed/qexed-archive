#[qexed_packet_macros::packet(id = 0x0d)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ChunkBiomes {
//     // pub biomes:Vec<biomes>,
}
impl ChunkBiomes {
    pub fn new() -> Self {
        ChunkBiomes {
//             // biomes:vec![],
        }
    }
}
