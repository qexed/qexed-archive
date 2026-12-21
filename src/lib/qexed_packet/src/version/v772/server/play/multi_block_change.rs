#[qexed_packet_macros::packet(id = 0x4d)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct MultiBlockChange {
//     // pub chunk_coordinates:chunkCoordinates,
//     // pub records:Vec<qexed_net::net_types::var_int::VarInt>,
}
impl MultiBlockChange {
    pub fn new() -> Self {
        MultiBlockChange {
//             // chunk_coordinates:chunkCoordinates::new(),
//             // records:vec![],
        }
    }
}
