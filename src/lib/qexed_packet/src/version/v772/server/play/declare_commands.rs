#[qexed_packet_macros::packet(id = 0x10)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct DeclareCommands {
//     // pub nodes:Vec<crate::version::v772::types::CommandNode>,
//     // pub root_index:qexed_net::net_types::var_int::VarInt,
}
impl DeclareCommands {
    pub fn new() -> Self {
        DeclareCommands {
//             // nodes:vec![],
//             // root_index:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
