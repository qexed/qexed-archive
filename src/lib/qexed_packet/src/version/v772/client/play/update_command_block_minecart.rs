#[qexed_packet_macros::packet(id = 0x36)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct UpdateCommandBlockMinecart {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub command:String,
//     // pub track_output:bool,
}
impl UpdateCommandBlockMinecart {
    pub fn new() -> Self {
        UpdateCommandBlockMinecart {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // command:"".to_string(),
//             // track_output:false,
        }
    }
}
