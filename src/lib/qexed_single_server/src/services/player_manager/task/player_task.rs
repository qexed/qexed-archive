use std::{collections::HashMap, sync::Arc};

use anyhow::Ok;
use dashmap::DashMap;
use qexed_entity::living_entity::avatar::player::Player;
use qexed_net::net_types::{chunk::Chunk, packet::Packet};
use tokio::sync::{Mutex, mpsc::{UnboundedReceiver, UnboundedSender}};

use crate::{
    server::Server,
    services::{
        player_manager::event::{NotFindPlayerResult, PlayerEvent, PlayerEventSender, PlayerEventType, pipe::GetPipeResult, send_player_packet::{SendPlayPacket, SendPlayPacketResult}},
        player_save::player_save_packet::PlayerSavePacket,
    },
};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum PlayerDataError {
    #[error("Failed to load player data for UUID: {uuid}")]
    PlayerDataLoadFailed {
        uuid: uuid::Uuid,
        source: Option<anyhow::Error>,
    },
    
    #[error("Player data not found for UUID: {uuid}")]
    PlayerDataNotFound {
        uuid: uuid::Uuid,
    },
}

// 为方便使用，可以定义类型别名
pub type PlayerDataResult<T> = Result<T, PlayerDataError>;
#[derive(Debug)]
pub struct PlayerTask {
    /// 实体 id
    entity_id: i32,
    /// 玩家 uuid
    uuid: uuid::Uuid,
    /// 玩家名
    name: String,
    /// 玩家实体
    entity: Player,
    /// 服务
    server: Arc<Server>,
    // ==== Api 管道列表 ====
    // 玩家任务事件接收器
    listen:UnboundedReceiver<Box<dyn PlayerEvent>>,
    // 玩家任务事件发送器
    api:PlayerEventSender,
    // 数据包发送器(发送给玩家)
    packet_write: Arc<Mutex<qexed_net::PacketSend>>,
    // 数据包事件发送器(发送到packet_event)
    pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
    // 主接口调用Api
    send_api: PlayerEventSender,
    // 其他玩家的管道Api
    player_map: DashMap<uuid::Uuid, PlayerEventSender>,
    // ==== 后续要使用的管道,但当前版本没有实现 ====
    // 玩家存档管理器Api(仅自己的存档,咋可能给你修改别人存档的权力)
    // pub player_save: UnboundedSender<PlayerSavePacket>,
    // 区块管理器
    // pub chunk_map:DashMap<(i32,i32),Chunk>,
}
impl PlayerTask {
    pub async fn new(
        server: Arc<Server>,
        uuid: uuid::Uuid,
        name: String,
        packet_write: Arc<Mutex<qexed_net::PacketSend>>,
        pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
        send_api: PlayerEventSender,
    ) -> anyhow::Result<Self> {
        let server = Arc::clone(&server);
        let entity_id = server.services.allocator_handle.allocate().await?;
        let is_true = server.services.player_save_add_player(uuid.clone()).await;
        if is_true.is_err() {
            // 实体id注册取消
            let _ = server.services.allocator_handle.recycle(entity_id).await;
            return Err(is_true.unwrap_err());
        }
        let player_data = match server.services.player_save_load_player(uuid).await {
            std::result::Result::Ok(Some(data)) => data,
            _ => {
                let _ = server.services.allocator_handle.recycle(entity_id).await;
                let _ = server.services.player_save_leave_player(uuid).await;
                return Err(PlayerDataError::PlayerDataNotFound { uuid }.into());
            }
        };
        let (api, listen) =tokio::sync::mpsc::unbounded_channel();
        Ok(PlayerTask {
            entity_id: entity_id,
            uuid: uuid,
            name: name,
            entity: player_data,
            send_api: send_api,
            player_map: DashMap::new(),
            // player_save: (),
            packet_write,
            pk_send: pk_send.clone(),
            listen,
            api,
            server:Arc::clone(&server),
        })
    }
    pub async fn run(&mut self)->Result<(), anyhow::Error>{

        while let Some(pk) = self.listen.recv().await {
            match self.handle_packet(pk).await {
                std::result::Result::Ok(_) => {}
                Err(e) => log::error!("处理玩家数据包失败: {}", e),

            }
        }

        Ok(())
    }
    pub fn get_api(&self)->PlayerEventSender{
        self.api.clone()
    }
    async fn handle_packet(&mut self, pk: Box<dyn PlayerEvent>) -> anyhow::Result<()> {
        match pk.get_type() {
            PlayerEventType::SendPlayPacket=> self.handle_login_packet(pk).await,
            PlayerEventType::GetPipe => self.handle_get_pipe(pk).await,
            PlayerEventType::DeletePipe => self.handle_delete_pipe(pk).await,
         // _ => self.handle_other(pk).await,
            _ => Ok(()),
        }
    }
    async fn handle_get_pipe(&mut self, mut pk: Box<dyn PlayerEvent>) -> anyhow::Result<()> {
        // 我们先判断下请求的目标是否是自己,如果不是就丢弃处理
        let uuid = pk.get_uuid();
        if self.uuid == uuid{
            // let _ = api.send(pk);
            // TODO:暂时先不管,后面再搞玩家下线
            // let _ = pk.get_result_send().send(Box::new(GetPipeResult::new(self.api.clone())));
        } else {
            let _ = pk.get_result_send().send(Box::new(NotFindPlayerResult::new()));
        }
        Ok(())
    }
    async fn handle_delete_pipe(&mut self, mut pk: Box<dyn PlayerEvent>) -> anyhow::Result<()> {
        // 这通常是玩家下线了的处理
        let uuid = pk.get_uuid();
        if self.uuid == uuid{
            // let _ = api.send(pk);
            let _ = pk.get_result_send().send(Box::new(GetPipeResult::new(self.api.clone())));
        } else {
            let _ = pk.get_result_send().send(Box::new(NotFindPlayerResult::new()));
        }
        Ok(())
    }
    // 构建并发送登录数据包
    async fn handle_login_packet(&mut self, mut pk: Box<dyn PlayerEvent>) -> anyhow::Result<()> {
        let server = self.server.clone();
        let config = server.config.clone();
        let pk_login = server.build_player_join_packet(self.entity_id, self.entity.clone(),config).await;
        let pw = self.packet_write.clone();
        {
            let mut send = pw.lock().await;
            let _ = send.send(&pk_login).await;
            drop(send);
        }
        let _ = pk.get_result_send().send(Box::new(SendPlayPacketResult::new(true, "success".to_string())));
        Ok(())
    }
}
