use std::collections::HashMap;

use qexed_net::net_types::position::Position;

use crate::{ chunk::chunk::Chunk};
/// 区块玩家:根据玩家的位置实时更新区块
pub struct ChunkPlayer{
    pub x:f64,
    pub y:f64,
    pub z:f64,
    pub world:u32,
    pub chunk_pos:HashMap<Position,Chunk>

}
impl ChunkPlayer{
    pub fn new(x:f64,y:f64,z:f64,world:u32)->Self{
        ChunkPlayer {
            x,y,z,world,chunk_pos:HashMap::new(),
        }
    }
    // 返回区块玩家消息队列
    // pub fn channel()->tokio::sync::mpsc::UnboundedSender<Box<dyn qexed_net::net_types::packet::Packet>>{
    //     // 
    // }
    // 卸载区块
    // pub fn unload_player()
    // // 观测玩家
    // pub fn watch(x:f64,y:f64,z:f64){
// 
    // }
    
}