use crate::PlayerManagerGet;
use crate::services::player_manager::event::pipe::{GetPipe, GetPipeResult};
use crate::services::player_manager::event::{PlayerEvent, PlayerEventSender, PlayerResult};
use crate::services::player_manager::player_manager::PlayerManager;
use crate::{
    server::packet_event::services_packet::ServicesPacketManager,
    services::{
        player_save::{
            self,
            player_save_packet::{PlayerSavePacket, PlayerSavePacketTypesENum},
        },
        server_state::ServerState,
    },
};
use anyhow::{Ok, anyhow};
use qexed_config::Config;
use qexed_entity::living_entity::avatar::player::Player;
use qexed_net::net_types::packet::Packet;
use std::sync::Arc;
use tokio::sync::Mutex;
// use crate::services::event_state::EventState;
#[derive(Debug)]
pub struct Services {
    pub server_state: Option<ServerState>,
    server_state_add_player: tokio::sync::mpsc::UnboundedSender<()>,
    server_state_remove_player: tokio::sync::mpsc::UnboundedSender<()>,
    server_state_ping_response:
        tokio::sync::mpsc::UnboundedSender<Arc<tokio::sync::Mutex<qexed_net::PacketSend>>>,
    pub allocator_handle: crate::services::entity_id_allocator::AllocatorHandle,
    pub player_save: Option<player_save::PlayerSaveManager>,
    player_save_manager: tokio::sync::mpsc::UnboundedSender<PlayerSavePacket>,
    player_manager: tokio::sync::mpsc::UnboundedSender<Box<dyn PlayerEvent>>,
    pub player_manager_raw :Option<PlayerManager>,
}
impl Services {
    pub fn new(config: Config) -> Self {
        let mut server_state = None;
        let (server_state_add_player, mut server_state_add_player_receiver) =
            tokio::sync::mpsc::unbounded_channel();
        let (server_state_remove_player, mut server_state_remove_player_receiver) =
            tokio::sync::mpsc::unbounded_channel();
        let (server_state_ping_response, mut server_state_ping_response_receiver) =
            tokio::sync::mpsc::unbounded_channel();
        let config2 = config.clone();
        if config.services.server_state.enabled {
            // 初始化
            server_state = Some(ServerState::new(
                config.game.motd,
                config.game.favicon,
                config.game.max_player,
                config.services.server_state.cache_range_players,
                config.services.server_state.cache_ttl_seconds,
                server_state_ping_response_receiver,
                server_state_add_player_receiver,
                server_state_remove_player_receiver,
            ));
            log::info!("[模块] {} 已启用", "服务器状态")
        } else {
            tokio::spawn(async move {
                while let Some(_) = server_state_add_player_receiver.recv().await {}
            });
            tokio::spawn(async move {
                while let Some(_) = server_state_remove_player_receiver.recv().await {}
            });
            tokio::spawn(async move {
                while let Some(_) = server_state_ping_response_receiver.recv().await {}
            });
        }
        let (allocator, handle) =
            crate::services::entity_id_allocator::create_entity_id_allocator();

        // 启动分配器
        let _allocator_handle = tokio::spawn(async move {
            allocator.run().await.unwrap();
        });
        // 玩家存档读写器
        let (player_save, mut player_save_receiver) = tokio::sync::mpsc::unbounded_channel();
        let ps = player_save::PlayerSaveManager::new(
            config2.clone(),
            player_save_receiver,
            player_save.clone(),
        );
        // 玩家管理器
        let (player_manager_send, player_manager_receiver) = tokio::sync::mpsc::unbounded_channel();
        let player_manager: PlayerManager = PlayerManager::new(
            config2.clone(),
            player_manager_receiver,
            player_manager_send.clone(),
        );
        
        Services {
            server_state: server_state,
            server_state_add_player,
            server_state_remove_player,
            server_state_ping_response,
            allocator_handle: handle,
            player_save: Some(ps),
            player_save_manager: player_save.clone(),
            player_manager: player_manager_send.clone(),
            player_manager_raw:Some(player_manager),
        }
    }
    pub fn run(&mut self) -> anyhow::Result<()> {
        // 改为获取所有权
        if let Some(server_state) = self.server_state.take() {
            tokio::spawn(async move {
                if let Err(e) = server_state.run().await {
                    log::error!("服务器状态 任务运行出错: {}", e);
                }
            });
        }
        if let Some(player_save) = self.player_save.take() {
            tokio::spawn(async move {
                if let Err(e) = player_save.run().await {
                    eprintln!("玩家存档管理器运行失败: {}", e);
                }
            });
        }
        if let Some(player_manager) = self.player_manager_raw.take() {
            tokio::spawn(async move {
                if let Err(e) = player_manager.run().await {
                    eprintln!("玩家管理器运行失败: {}", e);
                }
            });
        }
        Ok(())
    }
    // 玩家数变化时的方法
    pub async fn add_player(&self) {
        let _ = self.server_state_add_player.send(());
    }
    pub async fn player_save_add_player(&self, uuid: uuid::Uuid) -> Result<(), anyhow::Error> {
        let (respond_to, response) = tokio::sync::oneshot::channel();
        let packet = PlayerSavePacket {
            uuid,
            types: PlayerSavePacketTypesENum::Join,
            respond_to,
            player_data: None,
        };

        self.player_save_manager.send(packet)?;
        // Join操作不应该返回玩家数据，只确认操作成功
        response
            .await
            .map_err(|e| anyhow!("接收Join响应失败: {}", e))
            .map(|_| ())
    }
    pub async fn player_save_load_player(
        &self,
        uuid: uuid::Uuid,
    ) -> Result<Option<Player>, anyhow::Error> {
        let (respond_to, response) = tokio::sync::oneshot::channel();
        let packet = PlayerSavePacket {
            uuid,
            types: PlayerSavePacketTypesENum::Load,
            respond_to,
            player_data: None,
        };

        self.player_save_manager.send(packet)?;
        // Join操作不应该返回玩家数据，只确认操作成功
        let rs = response.await?;
        Ok(rs)
    }
    pub async fn player_save_save_player(&self, uuid: uuid::Uuid) -> Result<(), anyhow::Error> {
        let (respond_to, response) = tokio::sync::oneshot::channel();
        let packet = PlayerSavePacket {
            uuid,
            types: PlayerSavePacketTypesENum::Save,
            respond_to,
            player_data: None,
        };

        self.player_save_manager.send(packet)?;
        // Join操作不应该返回玩家数据，只确认操作成功
        response
            .await
            .map_err(|e| anyhow!("接收Join响应失败: {}", e))
            .map(|_| ())
    }
    pub async fn player_save_leave_player(&self, uuid: uuid::Uuid) -> Result<(), anyhow::Error> {
        let (respond_to, response) = tokio::sync::oneshot::channel();
        let packet = PlayerSavePacket {
            uuid,
            types: PlayerSavePacketTypesENum::Leave,
            respond_to,
            player_data: None,
        };

        self.player_save_manager.send(packet)?;
        // Join操作不应该返回玩家数据，只确认操作成功
        response
            .await
            .map_err(|e| anyhow!("接收Join响应失败: {}", e))
            .map(|_| ())
    }
    // API 请求
    pub async fn player_pypi_init(
        &self,
        server: Arc<super::Server>,
        pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
        packet_write: Arc<Mutex<qexed_net::PacketSend>>,
        uuid: uuid::Uuid,
        name: String,
    ) -> Result<PlayerEventSender, anyhow::Error> {
        let data = PlayerManagerGet!(GetPipe::new(server, uuid, name, packet_write, pk_send),self.player_manager);
        if let Some(get_pipe_result) = data.as_any().downcast_ref::<GetPipeResult>() {
            return Ok(get_pipe_result.send.clone())
        } else {
            return Err(crate::services::player_manager::task::player_task::PlayerDataError::PlayerDataNotFound{uuid}.into())
        }
    }
    pub async fn remove_player(&self) {
        let _ = self.server_state_remove_player.send(());
    }
    pub async fn ping_response(&self, pk_send: Arc<tokio::sync::Mutex<qexed_net::PacketSend>>) {
        let _ = self.server_state_ping_response.send(pk_send);
    }
    pub async fn packet_listen_event(&self, services_packet_manager: &ServicesPacketManager) {}
}
