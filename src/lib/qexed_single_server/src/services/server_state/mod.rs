use anyhow::{Result, anyhow};
use rand::seq::{SliceRandom};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct ServerState {
    /// 当前玩家数
    player: Arc<std::sync::atomic::AtomicU64>,
    /// 配置信息
    motd: Vec<String>,
    favicon: String,
    max_player: u32,
    /// 缓存范围
    cache_range_players: u64,
    /// 缓存有效期
    cache_ttl_seconds: u64,
    /// 缓存存储
    status_cache: Arc<RwLock<HashMap<u64, (Value, Instant)>>>,
    /// 读写玩家请求
    rx: tokio::sync::mpsc::UnboundedReceiver<Arc<tokio::sync::Mutex<qexed_net::PacketSend>>>,
    /// 增加玩家数
    add: tokio::sync::mpsc::UnboundedReceiver<()>,
    /// 减少玩家数
    remove: tokio::sync::mpsc::UnboundedReceiver<()>,
}

impl ServerState {
    pub fn new(
        motd: Vec<String>,
        favicon: String,
        max_player: u32,
        cache_range_players: u64,
        cache_ttl_seconds: u64,
        rx: tokio::sync::mpsc::UnboundedReceiver<Arc<tokio::sync::Mutex<qexed_net::PacketSend>>>,
        add: tokio::sync::mpsc::UnboundedReceiver<()>,
        remove: tokio::sync::mpsc::UnboundedReceiver<()>,
    ) -> Self {
        ServerState {
            player: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            rx,
            motd,
            favicon,
            max_player,
            cache_range_players,
            cache_ttl_seconds,
            status_cache: Arc::new(RwLock::new(HashMap::new())),
            add,
            remove,
        }
    }
    pub async fn run(self) -> Result<()> {
        // 在移动字段前先提取出必要的字段
        let player_clone = Arc::clone(&self.player);
        let add = self.add;
        let remove = self.remove;
        let mut rx = self.rx; // 需要 mut 以便调用 recv()

        // 处理添加玩家任务
        let add_player_clone = Arc::clone(&player_clone);
        tokio::spawn(async move {
            let mut add = add;
            while let Some(_) = add.recv().await {
                add_player_clone.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        });

        // 处理移除玩家任务
        let remove_player_clone = Arc::clone(&player_clone);
        tokio::spawn(async move {
            let mut remove = remove;
            while let Some(_) = remove.recv().await {
                remove_player_clone.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            }
        });

        // 处理ping请求 - 需要将剩余字段封装以便共享使用
        let shared_state = Arc::new(SharedState {
            player: player_clone,
            motd: self.motd,
            favicon: self.favicon,
            max_player: self.max_player,
            cache_range_players: self.cache_range_players,
            cache_ttl_seconds: self.cache_ttl_seconds,
            status_cache: self.status_cache,
        });

        while let Some(pk_send) = rx.recv().await {
            let state_clone = Arc::clone(&shared_state);
            tokio::spawn(async move {
                if let Err(e) = state_clone.process_request(pk_send).await {
                    log::error!("处理状态请求失败: {}", e);
                }
            });
        }

        log::info!("状态服务通道已关闭");
        Ok(())
    }
}

// 辅助结构体，用于在异步任务中共享状态
#[derive(Debug)]
struct SharedState {
    player: Arc<std::sync::atomic::AtomicU64>,
    motd: Vec<String>,
    favicon: String,
    max_player: u32,
    cache_range_players: u64,
    cache_ttl_seconds: u64,
    status_cache: Arc<RwLock<HashMap<u64, (Value, Instant)>>>,
}

impl SharedState {
    async fn process_request(
        &self,
        pk_send: Arc<tokio::sync::Mutex<qexed_net::PacketSend>>,
    ) -> Result<()> {
        let data = self.build_server_status()?;
        let mut pk = qexed_packet::version::v772::server::status::server_info::ServerInfo::new();
        pk.response = data;

        {
            let mut ps = pk_send.lock().await;
            ps.send(&pk)
                .await
                .map_err(|e| anyhow!("发送数据包失败: {}", e))?;
            drop(ps)
        }

        Ok(())
    }

    fn build_server_status(&self) -> Result<Value, anyhow::Error> {
        let current_players = self.player.load(std::sync::atomic::Ordering::Relaxed);
        let cache_key = self.calculate_cache_key(current_players);

        if let Some(cached_value) = self.get_valid_cache(cache_key) {
            return Ok(cached_value);
        }

        let rand_item = self.motd.choose(&mut rand::thread_rng()).unwrap_or(&self.motd[0]);

        let new_status = json!({
            "version": { "name": "1.21.8", "protocol": 772 },
            "players": {
                "max": self.max_player,
                "online": current_players,
                "sample": []
            },
            "description": { "text": rand_item },
            "favicon": &self.favicon,
            "enforcesSecureChat": false
        });

        self.update_cache(cache_key, new_status.clone());
        Ok(new_status)
    }

    fn calculate_cache_key(&self, current_players: u64) -> u64 {
        if self.cache_range_players == 0 {
            return current_players;
        }
        (current_players / self.cache_range_players) * self.cache_range_players
    }

    fn get_valid_cache(&self, cache_key: u64) -> Option<Value> {
        let cache = self.status_cache.read().ok()?;
        let (cached_value, created_at) = cache.get(&cache_key)?;

        if created_at.elapsed() > Duration::from_secs(self.cache_ttl_seconds) {
            return None;
        }

        Some(cached_value.clone())
    }

    fn update_cache(&self, cache_key: u64, value: Value) {
        if let Ok(mut cache) = self.status_cache.write() {
            cache.insert(cache_key, (value, Instant::now()));
            self.clean_expired_cache(&mut cache);
        }
    }

    fn clean_expired_cache(&self, cache: &mut HashMap<u64, (Value, Instant)>) {
        let now = Instant::now();
        let ttl = Duration::from_secs(self.cache_ttl_seconds);

        cache.retain(|key, (_, created_at)| {
            let is_valid = now.duration_since(*created_at) <= ttl;
            is_valid
        });
    }
}