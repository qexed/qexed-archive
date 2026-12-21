use std::sync::Arc;
use anyhow::Result;
use qexed_net::net_types::packet::Packet;
use tokio::sync::Mutex;

use super::ConnectionState;

pub struct PlayerLeaveHandler;

impl PlayerLeaveHandler {
    pub async fn handle_player_left(
        server: Arc<super::super::super::Server>,
        connection_state: &ConnectionState,
    ) -> Result<()> {
        if connection_state.is_joined {
            // Self::cleanup_player_resources(server, connection_state).await?;
            // log::info!("玩家 {} 离开处理完成", connection_state.player_uuid);
        }
        Ok(())
    }

    // async fn cleanup_player_resources(
    //     server: Arc<super::super::super::Server>,
    //     connection_state: &ConnectionState,
    // ) -> Result<()> {
    //     // 回收实体ID
    //     if let Err(e) = server.services.allocator_handle.recycle(connection_state.entity_id).await {
    //         log::warn!("回收实体ID {} 失败: {}", connection_state.entity_id, e);
    //     }

    //     // 保存玩家数据
    //     if let Err(e) = server.services.player_save_save_player(connection_state.player_uuid.clone()).await {
    //         log::warn!("保存玩家 {} 数据失败: {}", connection_state.player_uuid, e);
    //     }

    //     // 标记玩家离开
    //     if let Err(e) = server.services.player_save_leave_player(connection_state.player_uuid.clone()).await {
    //         log::warn!("标记玩家 {} 离开失败: {}", connection_state.player_uuid, e);
    //     }

    //     Ok(())
    // }
}