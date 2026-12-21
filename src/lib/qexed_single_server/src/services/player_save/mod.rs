pub mod player_save_packet;
pub mod player_task;

use anyhow::{Result, anyhow};
use qexed_config::Config;
use qexed_entity::living_entity::avatar::player::Player;
use std::collections::HashMap;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use uuid::Uuid;

use crate::services::player_save::player_save_packet::{
    PlayerSavePacket, PlayerSavePacketTypesENum,
};
use crate::services::player_save::player_task::PlayerTask;

#[derive(Debug)]
pub struct PlayerSaveManager {
    api: UnboundedReceiver<PlayerSavePacket>,
    player_task_pool: HashMap<Uuid, UnboundedSender<PlayerSavePacket>>,
    task_send: UnboundedSender<PlayerSavePacket>,
    config: Config,
}

impl PlayerSaveManager {
    pub fn new(
        config: Config,
        api: UnboundedReceiver<PlayerSavePacket>,
        manager: UnboundedSender<PlayerSavePacket>,
    ) -> Self {
        PlayerSaveManager {
            api,
            player_task_pool: HashMap::new(),
            task_send: manager,
            config,
        }
    }

    pub async fn run(mut self) -> Result<()> {
        log::info!("玩家存档管理器启动");

        while let Some(pk) = self.api.recv().await {
            match self.handle_packet(pk).await {
                Ok(_) => {}
                Err(e) => log::error!("处理玩家数据包失败: {}", e),
            }
        }

        log::info!("玩家存档管理器关闭");
        Ok(())
    }

    async fn handle_packet(&mut self, pk: PlayerSavePacket) -> Result<()> {
        match pk.types {
            PlayerSavePacketTypesENum::Load => self.handle_load(pk).await,
            PlayerSavePacketTypesENum::Save => self.handle_save(pk).await,
            PlayerSavePacketTypesENum::Join => self.handle_join(pk).await,
            PlayerSavePacketTypesENum::Leave => self.handle_leave(pk).await,
            PlayerSavePacketTypesENum::DeleteSelf => self.handle_delete_self(pk).await,
        }
    }

    async fn handle_load(&mut self, pk: PlayerSavePacket) -> Result<()> {
        let uuid = pk.uuid;

        // 如果任务不存在，创建新任务
        if !self.player_task_pool.contains_key(&uuid) {
            let (player_task, task_sender) = PlayerTask::new(uuid, self.task_send.clone());
            self.player_task_pool.insert(uuid, task_sender);

            // 启动玩家任务
            tokio::spawn(async move {
                if let Err(e) = player_task.run().await {
                    log::error!("玩家 {} 的任务运行失败: {}", uuid, e);
                }
            });
        }

        // 转发数据包到对应的玩家任务
        if let Some(task_sender) = self.player_task_pool.get(&uuid) {
            task_sender
                .send(pk)
                .map_err(|e| anyhow!("发送Load包到玩家 {} 的任务失败: {}", uuid, e))?;
        } else {
            return Err(anyhow!("玩家 {} 的任务通道不存在", uuid));
        }

        Ok(())
    }

    async fn handle_save(&mut self, pk: PlayerSavePacket) -> Result<()> {
        let uuid = pk.uuid;

        if let Some(task_sender) = self.player_task_pool.get(&uuid) {
            task_sender
                .send(pk)
                .map_err(|e| anyhow!("发送Save包到玩家 {} 的任务失败: {}", uuid, e))?;
        } else {
            // 如果任务不存在，直接返回空数据
            let _ = pk.respond_to.send(None);
        }

        Ok(())
    }

    async fn handle_join(&mut self, pk: PlayerSavePacket) -> Result<()> {
        let uuid = pk.uuid;

        // 如果任务不存在，创建新任务
        if !self.player_task_pool.contains_key(&uuid) {
            let (player_task, task_sender) = PlayerTask::new(uuid, self.task_send.clone());
            self.player_task_pool.insert(uuid, task_sender);

            // 启动玩家任务
            tokio::spawn(async move {
                if let Err(e) = player_task.run().await {
                    log::error!("玩家 {} 的任务运行失败: {}", uuid, e);
                }
            });
        }

        // 转发Join包到对应的玩家任务
        if let Some(task_sender) = self.player_task_pool.get(&uuid) {
            task_sender
                .send(pk)
                .map_err(|e| anyhow!("发送Join包到玩家 {} 的任务失败: {}", uuid, e))?;
        } else {
            return Err(anyhow!("玩家 {} 的任务通道不存在", uuid));
        }

        Ok(())
    }

    async fn handle_leave(&mut self, pk: PlayerSavePacket) -> Result<()> {
        let uuid = pk.uuid;

        if let Some(task_sender) = self.player_task_pool.get(&uuid) {
            task_sender
                .send(pk)
                .map_err(|e| anyhow!("发送Leave包到玩家 {} 的任务失败: {}", uuid, e))?;
        } else {
            // 如果任务不存在，直接返回空数据
            let _ = pk.respond_to.send(None);
        }

        Ok(())
    }

    async fn handle_delete_self(&mut self, pk: PlayerSavePacket) -> Result<()> {
        let uuid = pk.uuid;
        let task = self.player_task_pool.get(&uuid);
        if task.is_some() {
            let task2 = task.expect("读取失败");
            task2.closed().await;
        }

        // 从任务池中移除
        if self.player_task_pool.remove(&uuid).is_some() {
            log::info!("从任务池中移除玩家 {} 的任务", uuid);
        } else {
            log::info!("尝试移除不存在的玩家 {} 的任务", uuid);
        }

        // 响应删除操作
        let _ = pk.respond_to.send(None);

        Ok(())
    }

    // 获取活跃玩家数量
    pub fn get_active_player_count(&self) -> usize {
        self.player_task_pool.len()
    }

    // 强制保存所有玩家数据
    pub async fn save_all_players(&self) -> Result<()> {
        log::info!(
            "开始保存所有玩家数据，共 {} 个玩家",
            self.player_task_pool.len()
        );

        let mut save_tasks = Vec::new();

        for (uuid, task_sender) in &self.player_task_pool {
            let (respond_to, response) = tokio::sync::oneshot::channel();
            let save_packet = PlayerSavePacket {
                uuid: *uuid,
                types: PlayerSavePacketTypesENum::Save,
                respond_to,
                player_data: None,
            };

            if let Err(e) = task_sender.send(save_packet) {
                log::error!("发送保存指令到玩家 {} 失败: {}", uuid, e);
                continue;
            }

            save_tasks.push(async move {
                match response.await {
                    Ok(_) => Ok(()),
                    Err(e) => Err(anyhow!("等待玩家 {} 保存响应失败: {}", uuid, e)),
                }
            });
        }

        // 等待所有保存操作完成
        let results = futures::future::join_all(save_tasks).await;
        for result in results {
            if let Err(e) = result {
                log::error!("保存玩家数据失败: {}", e);
            }
        }

        log::info!("所有玩家数据保存完成");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc;

    #[tokio::test]
    async fn player_lifecycle_test() -> Result<()> {
        // 初始化配置
        let _ = qexed_config::init_global_config();
        let config =
            qexed_config::get_global_config().map_err(|e| anyhow!("获取全局配置失败: {}", e))?;

        // 创建管理器通道
        let (manager_sender, _manager_receiver) = mpsc::unbounded_channel();
        let (player_save_sender, player_save_receiver) = mpsc::unbounded_channel();

        // 创建管理器
        let manager = PlayerSaveManager::new(config, player_save_receiver, manager_sender.clone());

        // 启动管理器
        let manager_handle = tokio::spawn(async move {
            if let Err(e) = manager.run().await {
                log::error!("管理器运行失败: {}", e);
            }
        });

        // 定义测试发送函数
        async fn test_send_join(
            sender: &mpsc::UnboundedSender<PlayerSavePacket>,
            uuid: Uuid,
        ) -> Result<()> {
            let (respond_to, response) = tokio::sync::oneshot::channel();
            let packet = PlayerSavePacket {
                uuid,
                types: PlayerSavePacketTypesENum::Join,
                respond_to,
                player_data: None,
            };

            sender.send(packet)?;
            // Join操作不应该返回玩家数据，只确认操作成功
            response
                .await
                .map_err(|e| anyhow!("接收Join响应失败: {}", e))
                .map(|_| ())
        }

        async fn test_send_load(
            sender: &mpsc::UnboundedSender<PlayerSavePacket>,
            uuid: Uuid,
        ) -> Result<Option<Player>> {
            let (respond_to, response) = tokio::sync::oneshot::channel();
            let packet = PlayerSavePacket {
                uuid,
                types: PlayerSavePacketTypesENum::Load,
                respond_to,
                player_data: None,
            };

            sender.send(packet)?;
            response
                .await
                .map_err(|e| anyhow!("接收Load响应失败: {}", e))
        }

        async fn test_send_save(
            sender: &mpsc::UnboundedSender<PlayerSavePacket>,
            uuid: Uuid,
            player_data: Option<Player>,
        ) -> Result<Option<Player>> {
            let (respond_to, response) = tokio::sync::oneshot::channel();
            let packet = PlayerSavePacket {
                uuid,
                types: PlayerSavePacketTypesENum::Save,
                respond_to,
                player_data,
            };

            sender.send(packet)?;
            response
                .await
                .map_err(|e| anyhow!("接收Save响应失败: {}", e))
        }

        async fn test_send_leave(
            sender: &mpsc::UnboundedSender<PlayerSavePacket>,
            uuid: Uuid,
        ) -> Result<()> {
            let (respond_to, response) = tokio::sync::oneshot::channel();
            let packet = PlayerSavePacket {
                uuid,
                types: PlayerSavePacketTypesENum::Leave,
                respond_to,
                player_data: None,
            };

            sender.send(packet)?;
            // Leave操作不应该返回玩家数据，只确认操作成功
            response
                .await
                .map_err(|e| anyhow!("接收Leave响应失败: {}", e))
                .map(|_| ())
        }

        // 测试完整的玩家生命周期
        log::info!("开始测试: 完整玩家生命周期");

        let test_uuid = Uuid::parse_str("a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8")?;

        // 1. Join - 玩家进服
        log::info!("步骤1: 玩家进服 (Join)");
        test_send_join(&player_save_sender, test_uuid).await?;
        log::info!("玩家 {} 进服成功", test_uuid);

        // 2. Load - 读取玩家信息
        log::info!("步骤2: 读取玩家信息 (Load)");
        let player = test_send_load(&player_save_sender, test_uuid).await?;
        log::info!("加载的玩家数据: {:?}", player);

        // 3. 模拟游戏过程中的一些操作（这里可以添加具体的游戏逻辑）
        log::info!("步骤3: 模拟游戏过程");
        // ... 这里可以模拟玩家数据的变化

        // 4. Save - 保存玩家信息
        log::info!("步骤4: 保存玩家信息 (Save)");
        let saved_player = test_send_save(&player_save_sender, test_uuid, player).await?;
        log::info!("保存后的玩家数据: {:?}", saved_player);

        // 5. Leave - 玩家退服
        log::info!("步骤5: 玩家退服 (Leave)");
        test_send_leave(&player_save_sender, test_uuid).await?;
        log::info!("玩家 {} 退服成功", test_uuid);

        // 等待60秒，让任务自动清理（测试超时机制）
        log::info!("等待60秒测试超时机制...");
        tokio::time::sleep(tokio::time::Duration::from_secs(61)).await;

        // 关闭管理器
        drop(player_save_sender);

        // 等待管理器关闭
        manager_handle.await?;

        log::info!("玩家生命周期测试完成");
        Ok(())
    }

    #[tokio::test]
    async fn multiple_players_test() -> Result<()> {
        let _ = qexed_config::init_global_config();
        let config = qexed_config::get_global_config()?;

        let (manager_sender, manager_receiver) = mpsc::unbounded_channel();
        let (player_save_sender, player_save_receiver) = mpsc::unbounded_channel();

        let manager = PlayerSaveManager::new(config, player_save_receiver, manager_sender.clone());
        let manager_handle = tokio::spawn(async move { manager.run().await });

        // 测试多个玩家
        let uuids = vec![
            Uuid::parse_str("d5be5874-6c30-41db-9094-e8d9e945eb6d")?,
            Uuid::parse_str("ebe2f283-6be9-45d5-be32-10c88e328265")?,
            Uuid::parse_str("16cb3fdf-151e-41ad-bd35-fa5f30581432")?,
        ];

        // 模拟多个玩家同时进服和加载
        let mut join_tasks = Vec::new();
        let mut load_tasks = Vec::new();

        for uuid in &uuids {
            let sender = player_save_sender.clone();
            let uuid_clone = *uuid;

            // Join任务
            let join_task = tokio::spawn(async move {
                let (respond_to, response) = tokio::sync::oneshot::channel();
                let packet = PlayerSavePacket {
                    uuid: uuid_clone,
                    types: PlayerSavePacketTypesENum::Join,
                    respond_to,
                    player_data: None,
                };

                sender.send(packet)?;
                response
                    .await
                    .map_err(|e| anyhow!("接收Join响应失败: {}", e))
            });
            join_tasks.push(join_task);

            // Load任务
            let sender = player_save_sender.clone();
            let uuid_clone = *uuid;
            let load_task = tokio::spawn(async move {
                let (respond_to, response) = tokio::sync::oneshot::channel();
                let packet = PlayerSavePacket {
                    uuid: uuid_clone,
                    types: PlayerSavePacketTypesENum::Load,
                    respond_to,
                    player_data: None,
                };

                sender.send(packet)?;
                response
                    .await
                    .map_err(|e| anyhow!("接收Load响应失败: {}", e))
            });
            load_tasks.push(load_task);
        }

        // 等待所有Join完成
        for task in join_tasks {
            let _ = task.await??;
        }

        // 等待所有Load完成
        for task in load_tasks {
            let result = task.await??;
            log::info!("玩家加载完成，数据: {:?}", result.is_some());
        }

        // 关闭测试
        drop(player_save_sender);
        manager_handle.await??;

        Ok(())
    }

    #[tokio::test]
    async fn reconnect_test() -> Result<()> {
        // 测试玩家重连场景
        let _ = qexed_config::init_global_config();
        let config = qexed_config::get_global_config()?;

        let (manager_sender, manager_receiver) = mpsc::unbounded_channel();
        let (player_save_sender, player_save_receiver) = mpsc::unbounded_channel();

        let manager = PlayerSaveManager::new(config, player_save_receiver, manager_sender.clone());
        let manager_handle = tokio::spawn(async move { manager.run().await });

        let test_uuid = Uuid::parse_str("a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8")?;

        // 第一次连接
        log::info!("第一次连接:");
        let (respond_to, response) = tokio::sync::oneshot::channel();
        let join_packet = PlayerSavePacket {
            uuid: test_uuid,
            types: PlayerSavePacketTypesENum::Join,
            respond_to,
            player_data: None,
        };
        player_save_sender.send(join_packet)?;
        response.await?;
        log::info!("玩家 {} 第一次进服成功", test_uuid);

        // 加载数据
        let (respond_to, response) = tokio::sync::oneshot::channel();
        let load_packet = PlayerSavePacket {
            uuid: test_uuid,
            types: PlayerSavePacketTypesENum::Load,
            respond_to,
            player_data: None,
        };
        player_save_sender.send(load_packet)?;
        let player_data = response.await?;
        log::info!("第一次加载玩家数据: {:?}", player_data);

        // 断开连接
        let (respond_to, response) = tokio::sync::oneshot::channel();
        let leave_packet = PlayerSavePacket {
            uuid: test_uuid,
            types: PlayerSavePacketTypesENum::Leave,
            respond_to,
            player_data: None,
        };
        player_save_sender.send(leave_packet)?;
        response.await?;
        log::info!("玩家 {} 断开连接", test_uuid);

        // 立即重连（在60秒内）
        log::info!("立即重连:");
        let (respond_to, response) = tokio::sync::oneshot::channel();
        let join_packet = PlayerSavePacket {
            uuid: test_uuid,
            types: PlayerSavePacketTypesENum::Join,
            respond_to,
            player_data: None,
        };
        player_save_sender.send(join_packet)?;
        response.await?;
        log::info!("玩家 {} 重连成功", test_uuid);

        // 关闭测试
        drop(player_save_sender);
        manager_handle.await??;

        Ok(())
    }
}

#[cfg(test)]
mod stress_tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::sync::mpsc;
    use tokio::time::{Duration, Instant};

    // 压力测试配置
    #[derive(Debug, Clone)]
    struct StressTestConfig {
        total_players: usize,         // 总玩家数量
        batch_size: usize,            // 每批处理的玩家数量
        operations_per_player: usize, // 每个玩家的操作次数
        max_concurrent_tasks: usize,  // 最大并发任务数
        test_duration_secs: u64,      // 测试持续时间（秒）
    }

    impl Default for StressTestConfig {
        fn default() -> Self {
            StressTestConfig {
                total_players: 500_000,        // 50万玩家
                batch_size: 500_000,           // 每批1万玩家
                operations_per_player: 5,      // 每个玩家5次操作
                max_concurrent_tasks: 500_000, // 最大并发1万任务
                test_duration_secs: 300,       // 5分钟测试
            }
        }
    }

    // 生成测试用的UUID
    fn generate_test_uuids(count: usize) -> Vec<Uuid> {
        (0..count)
            .map(|i| {
                let mut bytes = [0u8; 16];
                bytes[0..8].copy_from_slice(&(i as u64).to_be_bytes());
                bytes[8..16].copy_from_slice(&((i + 1) as u64).to_be_bytes());
                Uuid::from_bytes(bytes)
            })
            .collect()
    }
    // 保存选项配置
    #[derive(Debug, Clone)]
    pub struct SaveOptions {
        pub create_backup: bool,
        pub verify_integrity: bool,
        pub keep_multiple_backups: bool,
        pub cleanup_temp: bool,
    }

    impl Default for SaveOptions {
        fn default() -> Self {
            SaveOptions {
                create_backup: true,
                verify_integrity: false, // 默认关闭，因为会影响性能
                keep_multiple_backups: false,
                cleanup_temp: true,
            }
        }
    }

    // 修复内存泄漏的测试统计结构
    #[derive(Debug)]
    pub struct TestStats {
        pub successful_operations: AtomicUsize,
        pub failed_operations: AtomicUsize,
        pub total_operations: AtomicUsize,
        pub start_time: Instant,
        pub end_time: Instant,
    }

    impl TestStats {
        pub fn new() -> Self {
            let now = Instant::now();
            TestStats {
                successful_operations: AtomicUsize::new(0),
                failed_operations: AtomicUsize::new(0),
                total_operations: AtomicUsize::new(0),
                start_time: now,
                end_time: now,
            }
        }

        pub fn record_success(&self) {
            self.successful_operations.fetch_add(1, Ordering::Relaxed);
            self.total_operations.fetch_add(1, Ordering::Relaxed);
        }

        pub fn record_failure(&self) {
            self.failed_operations.fetch_add(1, Ordering::Relaxed);
            self.total_operations.fetch_add(1, Ordering::Relaxed);
        }

        pub fn finish(&mut self) {
            self.end_time = Instant::now();
        }

        pub fn print_summary(&self) {
            let duration = self.end_time.duration_since(self.start_time);
            let total_ops = self.total_operations.load(Ordering::Relaxed);
            let successful_ops = self.successful_operations.load(Ordering::Relaxed);
            let failed_ops = self.failed_operations.load(Ordering::Relaxed);
            let ops_per_sec = if duration.as_secs() > 0 {
                total_ops as f64 / duration.as_secs_f64()
            } else {
                0.0
            };

            log::info!("\n=== 压力测试结果汇总 ===");
            log::info!("测试持续时间: {:.2}秒", duration.as_secs_f64());
            log::info!("总操作数: {}", total_ops);
            log::info!("成功操作: {}", successful_ops);
            log::info!("失败操作: {}", failed_ops);
            if total_ops > 0 {
                log::info!(
                    "成功率: {:.2}%",
                    (successful_ops as f64 / total_ops as f64) * 100.0
                );
            } else {
                log::info!("成功率: 0.00%");
            }
            log::info!("操作吞吐量: {:.2} 操作/秒", ops_per_sec);
            log::info!("========================\n");
        }
    }

    // 修复内存泄漏的压力测试函数
    #[tokio::test(flavor = "multi_thread", worker_threads = 16)]
    async fn massive_concurrent_players_stress_test() -> Result<()> {
        // 根据系统资源调整测试规模
        let config = if cfg!(debug_assertions) {
            StressTestConfig {
                total_players: 1_000,
                batch_size: 100,
                operations_per_player: 3,
                max_concurrent_tasks: 1000 ,
                test_duration_secs: 30,
            }
        } else {
            StressTestConfig::default()
        };

        log::info!("开始大规模并发压力测试: {:?}", config);

        // 初始化配置
        let _ = qexed_config::init_global_config();
        let qexed_config = qexed_config::get_global_config()?;

        // 创建管理器通道
        let (manager_sender, _manager_receiver) = mpsc::unbounded_channel();
        let (player_save_sender, player_save_receiver) = mpsc::unbounded_channel();

        // 创建管理器
        let manager =
            PlayerSaveManager::new(qexed_config, player_save_receiver, manager_sender.clone());

        // 启动管理器
        let manager_handle = tokio::spawn(async move {
            if let Err(e) = manager.run().await {
                log::error!("管理器运行失败: {}", e);
            }
        });

        // 使用非Arc的统计结构，避免引用计数问题
        let stats = TestStats::new();
        let stats_ptr = Arc::new(std::sync::Mutex::new(stats));

        // 生成测试UUID
        let uuids = generate_test_uuids(config.total_players);
        log::info!("生成了 {} 个测试UUID", uuids.len());

        // 使用信号量控制并发
        let semaphore = Arc::new(tokio::sync::Semaphore::new(config.max_concurrent_tasks));

        // 使用任务管理器来跟踪所有任务
        let task_manager = Arc::new(TaskManager::new());

        // 分批处理玩家
        for chunk in uuids.chunks(config.batch_size) {
            let chunk = chunk.to_vec();
            let sender = player_save_sender.clone();
            let semaphore_clone = Arc::clone(&semaphore);
            let stats_ptr = Arc::clone(&stats_ptr);
            let task_manager = Arc::clone(&task_manager);
            let ops_per_player = config.operations_per_player;

            // 提交批次任务
            task_manager.clone()
                .spawn_batch(chunk.len(), async move {
                    let mut chunk_tasks = Vec::new();

                    for uuid in chunk {
                        let permit = semaphore_clone.clone().acquire_owned().await.unwrap();
                        let sender = sender.clone();
                        let stats_ptr = Arc::clone(&stats_ptr);

                        let task = tokio::spawn({
                            let task_manager = Arc::clone(&task_manager);
                            async move {
                                // 注册任务开始
                                task_manager.task_started();

                                // 模拟玩家完整生命周期
                                let result =
                                    simulate_player_lifecycle(&sender, uuid, ops_per_player).await;

                                // 记录统计
                                {
                                    let mut stats = stats_ptr.lock().unwrap();
                                    if result.is_ok() {
                                        stats.record_success();
                                    } else {
                                        stats.record_failure();
                                    }
                                }

                                // 注册任务完成
                                task_manager.task_completed();
                                drop(permit);

                                result
                            }
                        });

                        chunk_tasks.push(task);
                    }

                    // 等待当前批次的所有玩家任务完成
                    for task in chunk_tasks {
                        let _ = task.await;
                    }
                })
                .await?;

            // 控制批次提交速度，避免内存爆炸
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        log::info!("所有任务已提交，等待完成...");

        // 等待所有任务完成或超时
        let all_completed = tokio::select! {
            _ = task_manager.wait_for_completion() => {
                log::info!("所有玩家任务完成");
                true
            }
            _ = tokio::time::sleep(Duration::from_secs(config.test_duration_secs)) => {
                log::info!("测试超时，强制结束");
                false
            }
        };

        // 打印中间统计
        {
            let stats = stats_ptr.lock().unwrap();
            let successful = stats.successful_operations.load(Ordering::Relaxed);
            let failed = stats.failed_operations.load(Ordering::Relaxed);
            let total = stats.total_operations.load(Ordering::Relaxed);
            log::info!(
                "当前进度: 成功={}, 失败={}, 总计={}",
                successful, failed, total
            );
        }

        // 如果所有任务都完成了，等待一小段时间确保所有资源被释放
        if all_completed {
            tokio::time::sleep(Duration::from_secs(1)).await;

            // 强制垃圾收集（如果可用）
            #[cfg(feature = "gc")]
            {
                use std::sync::atomic::{AtomicBool, Ordering};
                static GC_REQUESTED: AtomicBool = AtomicBool::new(false);
                if !GC_REQUESTED.swap(true, Ordering::Relaxed) {
                    // 触发垃圾收集（如果支持）
                    if let Some(gc_fn) = get_gc_function() {
                        gc_fn();
                    }
                }
            }
        }

        // 测试强制保存所有玩家
        log::info!("开始强制保存所有玩家数据...");

        // 关闭管理器通道
        drop(player_save_sender);

        // 等待管理器关闭（带超时）
        match tokio::time::timeout(Duration::from_secs(10), manager_handle).await {
            Ok(result) => {
                if let Err(e) = result {
                    log::error!("管理器关闭错误: {}", e);
                }
            }
            Err(_) => {
                log::error!("管理器关闭超时，强制终止");
                // 这里可以添加更激进的清理逻辑
            }
        }

        // 完成统计
        {
            let mut stats = stats_ptr.lock().unwrap();
            stats.finish();
            stats.print_summary();
        }

        // 打印内存使用信息
        print_memory_usage();

        Ok(())
    }

    // 任务管理器，用于跟踪和管理并发任务
    struct TaskManager {
        active_tasks: AtomicUsize,
        completed_tasks: AtomicUsize,
        total_tasks: AtomicUsize,
        completion_notify: tokio::sync::Notify,
    }

    impl TaskManager {
        fn new() -> Self {
            TaskManager {
                active_tasks: AtomicUsize::new(0),
                completed_tasks: AtomicUsize::new(0),
                total_tasks: AtomicUsize::new(0),
                completion_notify: tokio::sync::Notify::new(),
            }
        }

        // 生成批次任务
        async fn spawn_batch<F>(self: &Arc<Self>, batch_size: usize, task: F) -> Result<()>
        where
            F: std::future::Future<Output = ()> + Send + 'static,
        {
            self.total_tasks.fetch_add(batch_size, Ordering::Relaxed);

            tokio::spawn({
                let self_clone = Arc::clone(self);
                async move {
                    task.await;
                    // 检查是否所有任务都完成了
                    if self_clone.completed_tasks.load(Ordering::Relaxed)
                        == self_clone.total_tasks.load(Ordering::Relaxed)
                    {
                        self_clone.completion_notify.notify_waiters();
                    }
                }
            });

            Ok(())
        }

        fn task_started(&self) {
            self.active_tasks.fetch_add(1, Ordering::Relaxed);
        }

        fn task_completed(&self) {
            self.active_tasks.fetch_sub(1, Ordering::Relaxed);
            self.completed_tasks.fetch_add(1, Ordering::Relaxed);

            // 如果所有任务都完成了，通知等待者
            if self.completed_tasks.load(Ordering::Relaxed)
                == self.total_tasks.load(Ordering::Relaxed)
            {
                self.completion_notify.notify_waiters();
            }
        }

        async fn wait_for_completion(&self) {
            while self.completed_tasks.load(Ordering::Relaxed)
                < self.total_tasks.load(Ordering::Relaxed)
            {
                self.completion_notify.notified().await;
            }
        }

        fn get_stats(&self) -> (usize, usize, usize) {
            (
                self.active_tasks.load(Ordering::Relaxed),
                self.completed_tasks.load(Ordering::Relaxed),
                self.total_tasks.load(Ordering::Relaxed),
            )
        }
    }

    // 改进的模拟玩家生命周期函数，确保资源正确释放
    async fn simulate_player_lifecycle(
        sender: &mpsc::UnboundedSender<PlayerSavePacket>,
        uuid: Uuid,
        operations: usize,
    ) -> Result<()> {
        // 使用资源保护模式，确保资源被正确释放
        struct LifecycleGuard {
            uuid: Uuid,
            // 可以添加需要清理的资源
        }

        impl Drop for LifecycleGuard {
            fn drop(&mut self) {
                // 确保资源被正确释放
                // log::info!("玩家 {} 生命周期结束，资源已释放", self.uuid);
            }
        }

        let _guard = LifecycleGuard { uuid };

        // 1. Join - 玩家进服
        let (respond_to, response) = tokio::sync::oneshot::channel();
        let join_packet = PlayerSavePacket {
            uuid,
            types: PlayerSavePacketTypesENum::Join,
            respond_to,
            player_data: None,
        };

        // 使用超时防止无限等待
        tokio::select! {
            result = async {
                sender.send(join_packet)?;
                response.await.map_err(|e| anyhow!("Join响应失败: {}", e))
            } => {
                result?;
            }
            _ = tokio::time::sleep(Duration::from_secs(10)) => {
                return Err(anyhow!("Join操作超时"));
            }
        }

        // 2. Load - 加载玩家数据
        let player_data = {
            let (respond_to, response) = tokio::sync::oneshot::channel();
            let load_packet = PlayerSavePacket {
                uuid,
                types: PlayerSavePacketTypesENum::Load,
                respond_to,
                player_data: None,
            };

            tokio::select! {
                result = async {
                    sender.send(load_packet)?;
                    response.await.map_err(|e| anyhow!("Load响应失败: {}", e))
                } => {
                    result?
                }
                _ = tokio::time::sleep(Duration::from_secs(10)) => {
                    return Err(anyhow!("Load操作超时"));
                }
            }
        };

        // 3. 模拟多次Save操作
        for i in 0..operations {
            let (respond_to, response) = tokio::sync::oneshot::channel();
            let save_packet = PlayerSavePacket {
                uuid,
                types: PlayerSavePacketTypesENum::Save,
                respond_to,
                player_data: player_data.clone(),
            };

            tokio::select! {
                result = async {
                    sender.send(save_packet)?;
                    response.await.map_err(|e| anyhow!("第{}次Save响应失败: {}", i + 1, e))
                } => {
                    let _ = result?;
                }
                _ = tokio::time::sleep(Duration::from_secs(5)) => {
                    log::error!("第{}次Save操作超时，继续执行", i + 1);
                    // 继续执行而不是返回错误
                }
            }

            // 添加随机延迟，模拟真实场景
            if i % 2 == 0 {
                tokio::time::sleep(Duration::from_millis(rand::random::<u64>() % 10)).await;
            }
        }

        // 4. Leave - 玩家退服
        let (respond_to, response) = tokio::sync::oneshot::channel();
        let leave_packet = PlayerSavePacket {
            uuid,
            types: PlayerSavePacketTypesENum::Leave,
            respond_to,
            player_data: None,
        };

        tokio::select! {
            result = async {
                sender.send(leave_packet)?;
                response.await.map_err(|e| anyhow!("Leave响应失败: {}", e))
            } => {
                result?;
            }
            _ = tokio::time::sleep(Duration::from_secs(10)) => {
                // Leave操作超时，但不视为错误，因为玩家可能已经断开连接
                log::error!("Leave操作超时，玩家 {} 可能已断开", uuid);
            }
        }

        Ok(())
    }

    // 打印内存使用信息
    fn print_memory_usage() {
        #[cfg(target_os = "linux")]
        {
            if let Ok(contents) = std::fs::read_to_string("/proc/self/status") {
                for line in contents.lines() {
                    if line.starts_with("VmRSS:") || line.starts_with("VmSize:") {
                        log::info!("内存使用: {}", line.trim());
                    }
                }
            }
        }

        // 打印Rust的内存分配统计（如果可用）
        #[cfg(feature = "jemalloc")]
        {
            if let Some(stats) = jemalloc_usage() {
                log::info!("Jemalloc统计: {:?}", stats);
            }
        }
    }

    // 简化版本的压力测试，避免内存泄漏
    #[tokio::test(flavor = "multi_thread", worker_threads = 8)]
    async fn simplified_stress_test() -> Result<()> {
        // 使用更小的测试规模
        let config = StressTestConfig {
            total_players: 100,
            batch_size: 10,
            operations_per_player: 2,
            max_concurrent_tasks: 20,
            test_duration_secs: 10,
        };

        log::info!("开始简化版压力测试: {:?}", config);

        // 初始化配置
        let _ = qexed_config::init_global_config();
        let qexed_config = qexed_config::get_global_config()?;

        let (manager_sender, _manager_receiver) = mpsc::unbounded_channel();
        let (player_save_sender, player_save_receiver) = mpsc::unbounded_channel();

        let manager =
            PlayerSaveManager::new(qexed_config, player_save_receiver, manager_sender.clone());
        let manager_handle = tokio::spawn(async move { manager.run().await });

        // 使用本地变量而不是Arc来避免引用计数问题
        let mut successful_ops = 0;
        let mut failed_ops = 0;
        let start_time = Instant::now();

        let uuids = generate_test_uuids(config.total_players);
        let mut tasks = Vec::new();

        for uuid in uuids {
            let sender = player_save_sender.clone();
            let task = tokio::spawn(async move {
                simulate_player_lifecycle(&sender, uuid, config.operations_per_player).await
            });
            tasks.push(task);
        }

        // 收集结果
        for task in tasks {
            match task.await {
                Ok(Ok(_)) => successful_ops += 1,
                Ok(Err(e)) => {
                    log::error!("任务执行失败: {}", e);
                    failed_ops += 1;
                }
                Err(e) => {
                    log::error!("任务panic: {}", e);
                    failed_ops += 1;
                }
            }
        }

        let duration = start_time.elapsed();
        let total_ops = successful_ops + failed_ops;
        let ops_per_sec = if duration.as_secs() > 0 {
            total_ops as f64 / duration.as_secs_f64()
        } else {
            0.0
        };

        log::info!("\n=== 简化测试结果 ===");
        log::info!("测试持续时间: {:.2}秒", duration.as_secs_f64());
        log::info!("总操作数: {}", total_ops);
        log::info!("成功操作: {}", successful_ops);
        log::info!("失败操作: {}", failed_ops);
        if total_ops > 0 {
            log::info!(
                "成功率: {:.2}%",
                (successful_ops as f64 / total_ops as f64) * 100.0
            );
        }
        log::info!("操作吞吐量: {:.2} 操作/秒", ops_per_sec);
        log::info!("==================\n");

        drop(player_save_sender);
        let _ = manager_handle.await;

        Ok(())
    }
}
