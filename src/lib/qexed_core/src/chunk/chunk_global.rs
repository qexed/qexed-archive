use std::{collections::HashMap};

use crate::chunk::{a1, chunk_player::ChunkPlayer};
type ChunkCoord = (i32, i32); // (chunk_x, chunk_z, world_id)
pub struct ChunkGlobal{
    pub view_distance: u8,// 为什么不是u16? 你要那么长的视野干什么？r=256完全够你用了(算你吃鸡拿了8倍镜)       // 视距
    pub simulation_distance: u8, // 模拟距离
    // 每个worldid对应独一无二的世界,至于为什么不是Vec或者[],则是因为我们计划实现自定义世界管理,且需要分布式读写
    pub world:HashMap<u32,HashMap<ChunkCoord,qexed_net::packet::packet_pool::LevelChunkWithLight>>,
    // 显然我们需要计数器来做做区块的读写维持。我们规定只有这个里面对应的值是0,我们将在60秒后自动卸载区块
    pub world_players:HashMap<u32,HashMap<ChunkCoord,std::sync::atomic::AtomicU64>>, // 显然一个区块不会有那么多玩家,或者说全球所有玩家都在这个区块里面？这太疯狂了,还是u64吧。毕竟不能保证是否都是真人
    // 地形生成器
    pub world_summon:HashMap<u32,fn(i32,i32)->anyhow::Result<qexed_net::packet::packet_pool::LevelChunkWithLight>>,
    // 地形读取器
    pub world_read:HashMap<u32,fn(i32,i32)->anyhow::Result<Option<qexed_net::packet::packet_pool::LevelChunkWithLight>>>,
    // 地形写入器
    pub world_write:HashMap<u32,fn(i32,i32,qexed_net::packet::packet_pool::LevelChunkWithLight)->anyhow::Result<()>>,
    // 玩家管理器
    pub player:HashMap<u32,ChunkPlayer>
}
impl ChunkGlobal{
    pub fn new(view_distance: u8,simulation_distance: u8)->Self{
        ChunkGlobal { 
            view_distance: view_distance, 
            simulation_distance: simulation_distance, 
            world: HashMap::new(),
            world_players:HashMap::new(),
            world_summon:HashMap::new(),
            world_read:HashMap::new(),
            world_write:HashMap::new(),
            player:HashMap::new(),
        }
    }
    pub fn easy_init(&mut self){
        self.world_summon.insert(0, a1::world_summon);
        self.world_read.insert(0, a1::world_read);
        self.world_write.insert(0, a1::world_write);
    }
}