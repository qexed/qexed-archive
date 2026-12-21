use anyhow::{Context, Result};
use bytes::Bytes;
use crab_nbt::serde::{de::from_bytes, ser::to_bytes};
use qexed_entity::living_entity::avatar::player::Player;
use std::path::{Path, PathBuf};
use tokio::{fs, io::AsyncWriteExt};
use tokio::sync::oneshot;
use tokio::time::Instant;
use anyhow::anyhow;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use std::io::{Read, Write};

use crate::services::player_save::player_save_packet::{
    PlayerSavePacket, PlayerSavePacketTypesENum,
};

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

pub struct PlayerTask {
    pub uuid: uuid::Uuid,
    pub task: tokio::sync::mpsc::UnboundedReceiver<PlayerSavePacket>,
    pub task_send: tokio::sync::mpsc::UnboundedSender<PlayerSavePacket>,
    pub data: Option<Player>,
    pub last_activity: tokio::time::Instant,
    pub save_path: PathBuf,
    pub is_left: bool, // 标记玩家是否已离开
    pub manager: tokio::sync::mpsc::UnboundedSender<PlayerSavePacket>,
}

impl PlayerTask {
    pub fn new(
        uuid: uuid::Uuid,
        manager: tokio::sync::mpsc::UnboundedSender<PlayerSavePacket>,
    ) -> (Self, tokio::sync::mpsc::UnboundedSender<PlayerSavePacket>) {
        let (send, receiver) = tokio::sync::mpsc::unbounded_channel();

        // 构建存档路径
        let save_path = PathBuf::from(format!("player/data/{}.dat", uuid));

        (
            Self {
                uuid,
                task: receiver,
                task_send: send.clone(),
                data: None,
                last_activity: Instant::now(),
                save_path,
                is_left: false,
                manager,
            },
            send,
        )
    }

    pub async fn run(mut self) -> Result<()> {
        // 创建存档目录（如果不存在）
        if let Some(parent) = self.save_path.parent() {
            fs::create_dir_all(parent)
                .await
                .context("创建玩家存档目录失败")?;
        }

        // 启动60秒计时器检查
        let mut inactivity_timer = tokio::time::interval(tokio::time::Duration::from_secs(1));

        loop {
            tokio::select! {
                // 处理玩家数据包
                packet = self.task.recv() => {
                    match packet {
                        Some(pk) => {
                            self.last_activity = Instant::now();
                            let should_exit = self.handle_packet(pk).await?;

                            // 如果处理 DeleteSelf，则退出循环
                            if should_exit {
                                break;
                            }
                        }
                        None => {
                            // 通道关闭，退出任务
                            break;
                        }
                    }
                }
                // 检查不活动超时（仅在玩家离开状态下检查）
                _ = inactivity_timer.tick(), if self.is_left => {
                    if self.last_activity.elapsed().as_secs() >= 60 {
                        log::info!("玩家 {} 离开后60秒无重连，自动保存并移除任务", self.uuid);

                        // 自动保存数据
                        if let Some(player_data) = &self.data {
                            if let Err(e) = self.save_player_data_with_retry(player_data).await {
                                log::error!("自动保存玩家 {} 数据失败: {}", self.uuid, e);
                            }
                        }

                        // 发送DeleteSelf通知上层删除自己
                        self.notify_delete_self().await?;
                        break;
                    }
                }
            }
        }

        Ok(())
    }

    async fn handle_packet(&mut self, pk: PlayerSavePacket) -> anyhow::Result<bool> {
        match pk.types {
            PlayerSavePacketTypesENum::Load => {
                // 加载玩家数据
                let player_data = self.load_player_data_with_retry().await?;
                let _ = pk.respond_to.send(player_data.clone());
                self.data = player_data;
                self.is_left = false; // 玩家重新加载，取消离开状态
                Ok(false)
            }
            PlayerSavePacketTypesENum::Save => {
                // 保存玩家数据
                if let Some(player_data) = &self.data {
                    self.save_player_data_with_retry(player_data).await?;
                    let _ = pk.respond_to.send(Some(player_data.clone()));
                } else {
                    let _ = pk.respond_to.send(None);
                }
                Ok(false)
            }
            PlayerSavePacketTypesENum::Join => {
                // Join操作：标记玩家在线，不返回数据
                self.is_left = false;
                // Join操作不应该返回玩家数据，只确认操作成功
                let _ = pk.respond_to.send(None);
                Ok(false)
            }
            PlayerSavePacketTypesENum::Leave => {
                // Leave事件开始60秒计时
                self.is_left = true;
                self.last_activity = Instant::now(); // 重置计时器
                // Leave操作不应该返回玩家数据，只确认操作成功
                let _ = pk.respond_to.send(None);
                Ok(false)
            }
            PlayerSavePacketTypesENum::DeleteSelf => {
                // 主动删除自己，先保存数据再通知上层
                if let Some(player_data) = &self.data {
                    if let Err(e) = self.save_player_data_with_retry(player_data).await {
                        log::error!("删除前保存玩家 {} 数据失败: {}", self.uuid, e);
                    }
                }

                // 通知管理器删除此任务
                self.notify_manager_delete().await?;
                Ok(true) // 返回 true 表示需要删除任务
            }
        }
    }

    // 重试机制常量
    const MAX_RETRIES: usize = 3;
    const RETRY_DELAY_MS: u64 = 100;

    async fn load_player_data_with_retry(&self) -> Result<Option<Player>> {
        for attempt in 0..Self::MAX_RETRIES {
            match self.load_player_data().await {
                Ok(result) => return Ok(result),
                Err(e) if attempt < Self::MAX_RETRIES - 1 => {
                    log::warn!("加载玩家 {} 数据失败 (尝试 {}): {}, 重试...", 
                        self.uuid, attempt + 1, e);
                    tokio::time::sleep(tokio::time::Duration::from_millis(Self::RETRY_DELAY_MS)).await;
                }
                Err(e) => return Err(e),
            }
        }
        unreachable!()
    }

    async fn save_player_data_with_retry(&self, player: &Player) -> Result<()> {
        for attempt in 0..Self::MAX_RETRIES {
            match self.save_player_data(player).await {
                Ok(()) => return Ok(()),
                Err(e) if attempt < Self::MAX_RETRIES - 1 => {
                    log::warn!("保存玩家 {} 数据失败 (尝试 {}): {}, 重试...", 
                        self.uuid, attempt + 1, e);
                    tokio::time::sleep(tokio::time::Duration::from_millis(Self::RETRY_DELAY_MS)).await;
                }
                Err(e) => return Err(e),
            }
        }
        unreachable!()
    }

    async fn load_player_data(&self) -> Result<Option<Player>> {
        if !self.save_path.exists() {
            // 如果存档文件不存在，创建一个新的玩家
            let new_player = Player::new(self.uuid);
            return Ok(Some(new_player));
        }

        // 使用更安全的方式读取文件
        let file = fs::File::open(&self.save_path)
            .await
            .context("打开玩家存档文件失败")?;
        
        let metadata = file.metadata().await.context("获取文件元数据失败")?;
        if metadata.len() == 0 {
            let new_player = Player::new(self.uuid);
            return Ok(Some(new_player));
        }

        // 读取文件内容
        let mut compressed_data = Vec::with_capacity(metadata.len() as usize);
        let mut reader = tokio::io::BufReader::new(file);
        tokio::io::copy(&mut reader, &mut compressed_data)
            .await
            .context("读取玩家存档文件失败")?;

        drop(reader); // 显式关闭读取器

        if compressed_data.is_empty() {
            let new_player = Player::new(self.uuid);
            return Ok(Some(new_player));
        }

        // 使用同步块处理解压（避免异步上下文中的阻塞操作）
        let decompressed_data = tokio::task::spawn_blocking(move || {
            let mut decoder = GzDecoder::new(&compressed_data[..]);
            let mut result = Vec::new();
            match decoder.read_to_end(&mut result) {
                Ok(_) => Ok(result),
                Err(e) => Err(anyhow!("解压玩家存档数据失败: {}", e)),
            }
        })
        .await
        .context("解压任务失败")??;

        if decompressed_data.is_empty() {
            let new_player = Player::new(self.uuid);
            return Ok(Some(new_player));
        }

        // 反序列化
        let mut bytes = Bytes::copy_from_slice(&decompressed_data);
        let player: Player = from_bytes(&mut bytes).context("反序列化玩家数据失败")?;

        log::debug!("成功加载玩家 {} 的数据", self.uuid);
        Ok(Some(player))
    }

    async fn save_player_data(&self, player: &Player) -> Result<()> {
        // 序列化数据
        let data = to_bytes(player, "".to_owned()).context("序列化玩家数据失败")?;

        // 在阻塞任务中处理压缩
        let compressed_data = tokio::task::spawn_blocking(move || {
            let mut encoder = GzEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(&data).context("压缩玩家数据失败")?;
            encoder.finish().context("完成压缩玩家数据失败")
        })
        .await
        .context("压缩任务失败")??;

        let temp_path = self.save_path.with_extension("tmp");
        let backup_path = self.save_path.with_extension("bak");

        let original_exists = self.save_path.exists();

        // 写入临时文件（使用更安全的方式）
        {
            let file = fs::File::create(&temp_path)
                .await
                .context("创建临时文件失败")?;
            let mut writer = tokio::io::BufWriter::new(file);
            writer.write_all(&compressed_data).await
                .context("写入临时文件失败")?;
            writer.flush().await.context("刷新临时文件失败")?;
            // writer 被 drop 时会自动关闭文件
        }

        // 验证临时文件
        let temp_metadata = fs::metadata(&temp_path).await
            .context("获取临时文件元数据失败")?;
        if temp_metadata.len() != compressed_data.len() as u64 {
            let _ = fs::remove_file(&temp_path).await;
            return Err(anyhow!("临时文件大小不匹配"));
        }

        // 创建备份
        if original_exists {
            if backup_path.exists() {
                if let Err(e) = fs::remove_file(&backup_path).await {
                    log::warn!("删除旧备份文件失败: {}, 继续操作...", e);
                }
            }

            fs::copy(&self.save_path, &backup_path)
                .await
                .context("创建备份文件失败")?;
        }

        // 原子性重命名
        match fs::rename(&temp_path, &self.save_path).await {
            Ok(_) => {
                log::debug!("成功保存玩家 {} 的数据", self.uuid);
                Ok(())
            }
            Err(e) => {
                // 错误恢复
                self.handle_save_failure(&temp_path, &backup_path, original_exists, e).await
            }
        }
    }

    async fn handle_save_failure(
        &self,
        temp_path: &Path,
        backup_path: &Path,
        original_exists: bool,
        error: std::io::Error,
    ) -> Result<()> {
        log::error!("保存玩家 {} 数据失败: {}, 尝试恢复...", self.uuid, error);

        // 清理临时文件
        if temp_path.exists() {
            let _ = fs::remove_file(temp_path).await;
        }

        // 尝试从备份恢复
        if original_exists && backup_path.exists() {
            match fs::copy(backup_path, &self.save_path).await {
                Ok(_) => {
                    log::info!("成功从备份恢复玩家 {} 的数据", self.uuid);
                    return Err(anyhow!("保存失败但已从备份恢复: {}", error));
                }
                Err(restore_err) => {
                    log::error!("恢复备份失败: {}", restore_err);
                }
            }
        }

        Err(anyhow!("保存玩家数据失败: {}", error))
    }

    // 添加备份恢复功能
    pub async fn restore_from_backup(&self) -> Result<()> {
        let backup_path = self.save_path.with_extension("bak");

        if !backup_path.exists() {
            return Err(anyhow!("玩家 {} 的备份文件不存在", self.uuid));
        }

        // 如果正式文件存在，先备份当前文件
        if self.save_path.exists() {
            let current_backup = self.save_path.with_extension("current_bak");
            fs::copy(&self.save_path, &current_backup)
                .await
                .context("备份当前文件失败")?;
        }

        // 从备份恢复
        fs::copy(&backup_path, &self.save_path)
            .await
            .context("从备份恢复失败")?;

        log::info!("成功从备份恢复玩家 {} 的数据", self.uuid);
        Ok(())
    }

    // 添加检查备份功能
    pub async fn check_backup_exists(&self) -> bool {
        let backup_path = self.save_path.with_extension("bak");
        backup_path.exists()
    }

    // 添加清理备份功能
    pub async fn cleanup_backup(&self) -> Result<()> {
        let backup_path = self.save_path.with_extension("bak");

        if backup_path.exists() {
            fs::remove_file(&backup_path)
                .await
                .context("删除备份文件失败")?;
            log::info!("已清理玩家 {} 的备份文件", self.uuid);
        }

        Ok(())
    }

    // 增强版本的安全保存，提供更多选项
    pub async fn save_player_data_safe(
        &self,
        player: &Player,
        options: &SaveOptions,
    ) -> Result<()> {
        let data = to_bytes(player, "".to_owned()).context("序列化玩家数据失败")?;

        let compressed_data = tokio::task::spawn_blocking(move || {
            let mut encoder = GzEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(&data).context("压缩玩家数据失败")?;
            encoder.finish().context("完成压缩玩家数据失败")
        })
        .await
        .context("压缩任务失败")??;

        let temp_path = self.save_path.with_extension("tmp");
        let backup_path = self.save_path.with_extension("bak");

        let original_exists = self.save_path.exists();

        // 写入临时文件
        {
            let file = fs::File::create(&temp_path)
                .await
                .context("创建临时文件失败")?;
            let mut writer = tokio::io::BufWriter::new(file);
            writer.write_all(&compressed_data).await
                .context("写入临时文件失败")?;
            writer.flush().await.context("刷新临时文件失败")?;
        }

        // 验证临时文件（可选）
        if options.verify_integrity {
            if let Err(e) = self
                .verify_file_integrity(&temp_path, &compressed_data)
                .await
            {
                // 清理损坏的临时文件
                let _ = fs::remove_file(&temp_path).await;
                return Err(anyhow!("文件完整性验证失败: {}", e));
            }
        }

        // 创建备份（如果启用）
        if options.create_backup && original_exists {
            if backup_path.exists() {
                // 根据配置决定是否保留多个备份
                if options.keep_multiple_backups {
                    self.rotate_backups().await?;
                } else {
                    let _ = fs::remove_file(&backup_path).await;
                }
            }

            fs::copy(&self.save_path, &backup_path)
                .await
                .context("创建备份文件失败")?;
        }

        // 保存操作
        match fs::rename(&temp_path, &self.save_path).await {
            Ok(_) => {
                if options.cleanup_temp {
                    // 清理可能的旧临时文件
                    self.cleanup_old_temp_files().await?;
                }
                log::debug!("安全保存玩家 {} 的数据成功", self.uuid);
                Ok(())
            }
            Err(e) => {
                self.handle_save_error(&temp_path, &backup_path, original_exists, e)
                    .await
            }
        }
    }

    // 文件完整性验证
    async fn verify_file_integrity(&self, file_path: &Path, expected_data: &[u8]) -> Result<()> {
        let file_data = fs::read(file_path).await.context("读取临时文件验证失败")?;

        if file_data != expected_data {
            return Err(anyhow!("文件完整性验证失败: 数据不匹配"));
        }

        // 额外的NBT结构验证（如果需要）
        if let Err(e) = self.verify_nbt_structure(&file_data).await {
            return Err(anyhow!("NBT结构验证失败: {}", e));
        }

        Ok(())
    }

    // NBT结构验证（示例）
    async fn verify_nbt_structure(&self, data: &[u8]) -> Result<()> {
        // 这里可以添加特定的NBT结构验证逻辑
        // 例如检查必要的字段是否存在，数据类型是否正确等

        // 简单的长度检查
        if data.len() < 10 {
            return Err(anyhow!("NBT数据过短，可能已损坏"));
        }

        // 可以添加更复杂的验证逻辑
        Ok(())
    }

    // 处理保存错误
    async fn handle_save_error(
        &self,
        temp_path: &Path,
        backup_path: &Path,
        original_exists: bool,
        error: std::io::Error,
    ) -> Result<()> {
        log::error!("保存玩家 {} 数据失败: {}, 尝试恢复...", self.uuid, error);

        // 尝试恢复备份
        if original_exists && backup_path.exists() {
            match fs::copy(backup_path, &self.save_path).await {
                Ok(_) => {
                    log::info!("成功从备份恢复玩家 {} 的数据", self.uuid);

                    // 清理临时文件
                    if temp_path.exists() {
                        let _ = fs::remove_file(temp_path).await;
                    }

                    return Err(anyhow!("保存失败但已从备份恢复: {}", error));
                }
                Err(restore_err) => {
                    log::error!("恢复备份失败: {}", restore_err);
                }
            }
        }

        // 最终清理
        if temp_path.exists() {
            let _ = fs::remove_file(temp_path).await;
        }

        Err(anyhow!("保存玩家数据失败且恢复也失败: {}", error))
    }

    // 备份轮转（保留多个备份）
    async fn rotate_backups(&self) -> Result<()> {
        let base_path = self.save_path.with_extension("bak");

        // 查找现有的备份文件
        for i in (1..=4).rev() {
            let old_path = if i == 1 {
                base_path.clone()
            } else {
                self.save_path.with_extension(&format!("bak.{}", i - 1))
            };

            let new_path = self.save_path.with_extension(&format!("bak.{}", i));

            if old_path.exists() {
                if new_path.exists() {
                    fs::remove_file(&new_path).await?;
                }
                fs::rename(&old_path, &new_path).await?;
            }
        }

        Ok(())
    }

    // 清理旧临时文件
    async fn cleanup_old_temp_files(&self) -> Result<()> {
        if let Some(parent) = self.save_path.parent() {
            let mut entries = fs::read_dir(parent).await?;

            while let Some(entry) = entries.next_entry().await? {
                let path = entry.path();
                if let Some(ext) = path.extension() {
                    if ext == "tmp" {
                        // 检查文件时间，删除过时的临时文件
                        if let Ok(metadata) = entry.metadata().await {
                            if let Ok(modified) = metadata.modified() {
                                let age = std::time::SystemTime::now()
                                    .duration_since(modified)
                                    .unwrap_or_default();

                                // 删除超过1小时的临时文件
                                if age.as_secs() > 3600 {
                                    let _ = fs::remove_file(&path).await;
                                    log::debug!("清理过时临时文件: {:?}", path);
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    async fn notify_delete_self(&self) -> Result<()> {
        // 创建一个DeleteSelf包发送给管理器
        self.notify_manager_delete().await?;
        log::debug!("通知上层删除玩家 {} 的任务", self.uuid);
        Ok(())
    }

    async fn notify_manager_delete(&self) -> Result<()> {
        let (respond_to, _) = oneshot::channel();
        let delete_packet = PlayerSavePacket {
            uuid: self.uuid.clone(),
            types: PlayerSavePacketTypesENum::DeleteSelf,
            respond_to,
            player_data: None,
            // 根据你的PlayerSavePacket结构添加其他必要字段
        };

        self.manager
            .send(delete_packet)
            .context("发送删除通知给管理器失败")?;
        Ok(())
    }

    // 添加一个方法来更新玩家数据
    pub fn update_player_data(&mut self, new_data: Player) {
        self.data = Some(new_data);
        self.last_activity = Instant::now();
    }

    // 添加一个方法来获取玩家数据副本
    pub fn get_player_data(&self) -> Option<Player> {
        self.data.clone()
    }

    // 添加一个方法来检查玩家是否在线
    pub fn is_online(&self) -> bool {
        !self.is_left
    }

    // 添加一个方法来强制立即保存
    pub async fn force_save(&self) -> Result<()> {
        if let Some(player_data) = &self.data {
            self.save_player_data_with_retry(player_data).await
        } else {
            Ok(())
        }
    }
}

// 为PlayerTask实现Drop trait，确保资源清理
impl Drop for PlayerTask {
    fn drop(&mut self) {
        // 确保在任务结束时清理临时文件
        let temp_path = self.save_path.with_extension("tmp");
        if temp_path.exists() {
            // 使用同步方式清理，因为我们在异步上下文外
            if let Err(e) = std::fs::remove_file(&temp_path) {
                log::warn!("清理临时文件失败: {}", e);
            } else {
                log::debug!("成功清理临时文件: {:?}", temp_path);
            }
        }
    }
}