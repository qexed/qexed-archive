use qexed_net::net_types::packet::Packet;

/*
本文将内的数据包均为私有数据包
非MC正式服可用的
这些包仅表示Qexed内部事件的
*/
#[qexed_packet_macros::packet(id = 10001)]
#[derive(Debug, Default, PartialEq, Clone)]
// 玩家进服数据包
pub struct PlayerLeft {
    pub isjoin:bool
}
impl PlayerLeft {
    pub fn new() -> Self {
        PlayerLeft {
            isjoin:false
        }
    }
}
#[test]
fn test_id(){
    let a = PlayerLeft::default();
    println!("{}",a.id())
}