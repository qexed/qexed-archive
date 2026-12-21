#[qexed_packet_macros::packet(id = 0x46)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EntityDestroy {
//     // pub entity_ids:Vec<qexed_net::net_types::var_int::VarInt>,
}
impl EntityDestroy {
    pub fn new() -> Self {
        EntityDestroy {
//             // entity_ids:vec![],
        }
    }
}
