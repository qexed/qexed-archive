#[qexed_packet_macros::packet(id = 0x30)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ResourcePackReceive {
//     // pub uuid:uuid::Uuid,
//     // pub result:qexed_net::net_types::var_int::VarInt,
}
impl ResourcePackReceive {
    pub fn new() -> Self {
        ResourcePackReceive {
//             // uuid:uuid::Uuid::nil(),
//             // result:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
