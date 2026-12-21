#[qexed_packet_macros::packet(id = 0x29)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EntityAction {
//     // pub entity_id:qexed_net::net_types::var_int::VarInt,
//     // pub action_id:qexed_net::net_types::var_int::VarInt,
//     // 值含义:
//     // 0:leave_bed
//     // 1:start_sprinting
//     // 2:stop_sprinting
//     // 3:start_horse_jump
//     // 4:stop_horse_jump
//     // 5:open_vehicle_inventory
//     // 6:start_elytra_flying
//     // pub jump_boost:qexed_net::net_types::var_int::VarInt,
}
impl EntityAction {
    pub fn new() -> Self {
        EntityAction {
//             // entity_id:qexed_net::net_types::var_int::VarInt(0),
//             // action_id:qexed_net::net_types::var_int::VarInt(0),
//             // jump_boost:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
