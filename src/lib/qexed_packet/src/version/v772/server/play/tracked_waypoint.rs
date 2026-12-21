#[qexed_packet_macros::packet(id = 0x83)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct TrackedWaypoint {
//     // pub operation:qexed_net::net_types::var_int::VarInt,
//     // 值含义:
//     // 0:track
//     // 1:untrack
//     // 2:update
//     // pub waypoint:waypoint,
}
impl TrackedWaypoint {
    pub fn new() -> Self {
        TrackedWaypoint {
//             // operation:qexed_net::net_types::var_int::VarInt(0),
//             // waypoint:waypoint::new(),
        }
    }
}
