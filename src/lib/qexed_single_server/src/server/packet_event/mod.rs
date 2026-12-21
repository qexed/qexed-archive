pub mod player_join;
pub mod player_leave;
pub mod common;
pub mod heartbeat;
pub mod services_packet;
use std::sync::Arc;
use anyhow::Ok;
use dashmap::DashMap;
use qexed_entity::living_entity::avatar::player::Player;
use qexed_net::net_types::packet::Packet;
use tokio::sync::Mutex;

use crate::{PlayerManagerGet, server::packet_event::services_packet::ServicesPacketManager, services::player_manager::event::{PlayerEventSender, PlayerResult, send_player_packet::{SendPlayPacket, SendPlayPacketResult}}};

/// 连接状态管理
pub struct ConnectionState {
    // pub entity_id: i32,
    pub is_joined: bool,
    // pub player: Player,
    pub player_uuid: uuid::Uuid,
    // 玩家APi调用
    pub player_event_sender:Option<PlayerEventSender>,
    pub heartbeat_task: Option<tokio::task::JoinHandle<()>>, // 心跳任务句柄
    pub heartbeat_cancellation: Option<tokio::sync::oneshot::Sender<()>>, // 心跳取消信号
    
}

impl ConnectionState {
    pub fn new() -> Self {
        Self {
            // entity_id: 0,
            is_joined: false,
            // player: Player::new(uuid::Uuid::new_v4()),
            player_uuid: uuid::Uuid::new_v4(),
            heartbeat_task: None,
            heartbeat_cancellation: None,
            player_event_sender:None,
        }
    }

    /// 停止心跳任务
    pub async fn stop_heartbeat(&mut self) {
        if let Some(cancellation) = self.heartbeat_cancellation.take() {
            let _ = cancellation.send(());
        }
        
        if let Some(handle) = self.heartbeat_task.take() {
            handle.abort();
        }
    }
    /// 发送登录数据包
    pub async fn send_login_packet_event(&self)->Result<bool,anyhow::Error>{
        if let Some(player_event_sender) = &self.player_event_sender{
            let data = PlayerManagerGet!(SendPlayPacket::new(),player_event_sender);
            if let Some(get_pipe_result) = data.as_any().downcast_ref::<SendPlayPacketResult>() {
                return Ok(get_pipe_result.is_true())
            } else {
                return Err(crate::services::player_manager::task::player_task::PlayerDataError::PlayerDataNotFound{uuid:self.player_uuid.clone()}.into())
            }
        } else {
            return Err(crate::services::player_manager::task::player_task::PlayerDataError::PlayerDataNotFound{uuid:self.player_uuid.clone()}.into())
        }

    }
}

impl super::Server {
    pub async fn packet_event(
        self: Arc<Self>,
        mut rx: tokio::sync::mpsc::UnboundedReceiver<Box<dyn Packet>>,
        pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
        packet_write: Arc<Mutex<qexed_net::PacketSend>>,
        socketaddr: std::net::SocketAddr,
    ) -> anyhow::Result<()> {
        let server = Arc::clone(&self);
        let mut connection_state = ConnectionState::new();
        let mut services_packet_manager:ServicesPacketManager = Default::default();

        while let Some(pk) = rx.recv().await {
            match pk.id() {
                10000 => {
                    if let Some(packet) = pk.as_any().downcast_ref::<qexed_packet::version::v772::client::play::event::PrePlayerJoin>() {
                        let not_should_disconnect = player_join::PlayerJoinHandler::handle_pre_player_join(
                            server.clone(),
                            packet,
                            packet_write.clone(),
                            &pk_send,
                            &mut connection_state,
                        ).await?;

                        // 登录成功后启动心跳任务
                        heartbeat::HeartbeatHandler::start_heartbeat_task(
                            server.clone(),
                            packet_write.clone(),
                            &mut connection_state,
                        ).await;
                    }
                },
                10001 => {
                    if let Some(_packet) = pk.as_any().downcast_ref::<qexed_packet::version::v772::client::play::event::PlayerLeft>() {
                        // 处理玩家离开
                        connection_state.stop_heartbeat().await;
                        player_leave::PlayerLeaveHandler::handle_player_left(
                            server.clone(),
                            &connection_state,
                        ).await?;
                        rx.close();
                        break;
                    }
                }
                0x1b => { // Keep Alive 包 ID（根据你的协议版本调整）
                    if let Some(packet) = pk.as_any().downcast_ref::<qexed_packet::version::v772::client::play::keep_alive::KeepAlive>() {
                        heartbeat::HeartbeatHandler::handle_keep_alive_response(
                            &mut connection_state,
                            packet.keep_alive_id,
                        ).await;
                    }
                }
                _ => {
                    Self::handle_unknown_packet(pk).await;
                }
            }
        }

        // 连接结束后的清理工作
        connection_state.stop_heartbeat().await;
        if connection_state.is_joined {
            player_leave::PlayerLeaveHandler::handle_player_left(server, &connection_state).await?;
        }

        Ok(())
    }

    async fn handle_unknown_packet(pk: Box<dyn Packet>) {
        qexed_packet_macros::packet_match!(pk, qexed_packet::version::v772::client::play, {
            default! {
                log::warn!("Unknown packet ID in Play state: {}", pk.id());
            }
        })
    }
}