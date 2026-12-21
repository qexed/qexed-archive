#[qexed_packet_macros::packet(id = 0x3f)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PlayerInfo {
//     // pub action:u8,
//     // 值含义(自己位操作判断):
//     // add_player
//     // initialize_chat
//     // update_game_mode
//     // update_listed
//     // update_latency
//     // update_display_name
//     // update_hat
//     // update_list_order
//     // pub data:Vec<data>,
}
impl PlayerInfo {
    pub fn new() -> Self {
        PlayerInfo {
//             // action:0,
//             // data:vec![],
        }
    }
}
