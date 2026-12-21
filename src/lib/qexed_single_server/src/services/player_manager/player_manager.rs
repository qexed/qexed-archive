use crate::services::{
    player_manager::{event::{DeletePlayerResult, NotFindPlayerResult, PlayerEvent, PlayerEventSender, PlayerRequest, pipe::GetPipeResult}, task::player_task},
    player_save::{self, PlayerSaveManager},
};
use anyhow::{Ok, Result};
use dashmap::DashMap;
use futures::{SinkExt, channel::mpsc::UnboundedSender};
use qexed_config::Config;
use thiserror::Error;
use tokio::sync::mpsc::UnboundedReceiver;
use uuid::Uuid;
#[derive(Debug)]
pub struct PlayerManager {
    /// 全局Api调用接口,请尽量不要调用此接口
    /// 而是调用玩家提供的管道接口
    api: UnboundedReceiver<Box<dyn PlayerEvent>>,
    /// 发送api,仅用于给task传递接口主动调用
    send_api: PlayerEventSender,
    /// 玩家HashMap
    /// 查询玩家的HaspMap的直通管道
    player_map: DashMap<Uuid, PlayerEventSender>,
    /// 玩家存档管理器
    player_save: PlayerSaveManager,
}
#[derive(Error, Debug)]
pub enum PlayerManagerError {
    #[error("Failed to create player task for UUID: {uuid}")]
    PlayerCreateTaskError {
        uuid: uuid::Uuid,
    },

}

impl PlayerManager {
    pub fn new(
        config: Config, 
        api: UnboundedReceiver<Box<dyn PlayerEvent>>,
        send_api: PlayerEventSender,
    ) -> Self {
        let (player_save, mut player_save_receiver) = tokio::sync::mpsc::unbounded_channel();
        let ps = player_save::PlayerSaveManager::new(
            config.clone(),
            player_save_receiver,
            player_save.clone(),
        );
        // 返回全局管道
        PlayerManager {
            api: api,
            player_map: DashMap::new(),
            player_save: ps,
            send_api:send_api,
        }
    }
    pub async fn run(mut self) -> Result<()> {
        log::info!("玩家管理器启动");

        while let Some(pk) = self.api.recv().await {
            match self.handle_packet(pk).await {
                std::result::Result::Ok(_) => {}
                Err(e) => log::error!("处理玩家数据包失败: {}", e),
            }
        }

        log::info!("玩家管理器关闭");
        Ok(())
    }

    async fn handle_packet(&mut self, pk: Box<dyn PlayerEvent>) -> Result<()> {
        
        match pk.get_type() {
            super::event::PlayerEventType::GetPipe => self.handle_get_pipe(pk).await,
            super::event::PlayerEventType::DeletePipe => self.handle_delete_pipe(pk).await,
            _ => self.handle_other(pk).await,
        }
    }

    async fn handle_get_pipe(&mut self, mut pk: Box<dyn PlayerEvent>) -> Result<()> {
        let uuid = pk.get_uuid();
        let player_api = self.player_map.get(&uuid);
        if let Some(api) = player_api {
            let _ = pk.get_result_send().send(Box::new(GetPipeResult::new(api.clone())));
            let _ = api.send(pk);
        } else {
        let request = pk.get_request();
        
        if let PlayerRequest::GetPipe {
            server,
            uuid,
            name,
            packet_write,
            pk_send,
        } = request
        {
            // 创建管道处理逻辑
            let task = player_task::PlayerTask::new(
                server,
                uuid,
                name,
                packet_write,
                pk_send,
                self.send_api.clone(),
            ).await;
            if task.is_err(){
                return Err(task.unwrap_err());
            }
            let mut task = task.unwrap();
            let task_api = task.get_api();
            tokio::spawn(async move {
                if let Err(e) = task.run().await {
                    log::error!("玩家 {} 的任务运行失败: {}", uuid, e);
                }
            });
            self.player_map.insert(uuid,task_api.clone());
            let _ = pk.get_result_send().send(Box::new(GetPipeResult::new(task_api)));
            
            return Ok(());
        } else {
            let _ = pk.get_result_send().send(Box::new(NotFindPlayerResult::new()));
            }
            return Err(PlayerManagerError::PlayerCreateTaskError { uuid }.into())
        }

        Ok(())
    }
    async fn handle_delete_pipe(&mut self, mut pk: Box<dyn PlayerEvent>) -> Result<()> {
        let uuid = pk.get_uuid();
        let player_api = self.player_map.get(&uuid);
        if let Some(api) = player_api {
            let is_true = self.player_map.remove(&uuid);
            let (_,task) = is_true.unwrap();
            let _ = pk.get_result_send().closed();
            task.closed().await;
            // 下面没有发送数据包,因为已经关闭了
        } else {
            let _ = pk.get_result_send().send(Box::new(NotFindPlayerResult::new()));
        }
        Ok(())
    }
    async fn handle_other(&mut self, mut pk: Box<dyn PlayerEvent>) -> Result<()> {
        let uuid = pk.get_uuid();
        let player_api = self.player_map.get(&uuid);
        if let Some(api) = player_api {
            let _ = api.send(pk);
        } else {
            let _ = pk.get_result_send().send(Box::new(NotFindPlayerResult::new()));
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use crate::services::player_manager::player_manager::PlayerManager;
    use anyhow::anyhow;
    use tokio::sync::mpsc;

    #[tokio::test]
    async fn lifecycle() -> anyhow::Result<()> {
        let _ = qexed_config::init_global_config();
        let config =
            qexed_config::get_global_config().map_err(|e| anyhow!("获取全局配置失败: {}", e))?;
        let (manager_sender, manager_receiver) = mpsc::unbounded_channel();
        PlayerManager::new(config, manager_receiver,manager_sender.clone());
        Ok(())
    }
}
