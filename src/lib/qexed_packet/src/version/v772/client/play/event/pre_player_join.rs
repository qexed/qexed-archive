use qexed_net::net_types::packet::Packet;

/*
本文将内的数据包均为私有数据包
非MC正式服可用的
这些包仅表示Qexed内部事件的
*/
#[qexed_packet_macros::packet(id = 10000)]
#[derive(Debug, Default, PartialEq, Clone)]
// 玩家进服数据包
pub struct PrePlayerJoin {
    pub player_name: String,
    pub player_uuid: uuid::Uuid,
    pub locale: String,
    pub view_distance: i8,
}
impl PrePlayerJoin {
    pub fn new() -> Self {
        PrePlayerJoin {
            player_name: String::default(),
            player_uuid: uuid::Uuid::default(),
            locale: String::default(),
            view_distance: 1,
        }
    }
}
#[test]
fn test_id(){
    let a = PrePlayerJoin::default();
    println!("{}",a.id())
}