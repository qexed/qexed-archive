use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use anyhow::Result;
use qexed_packet::version::v772::server::play::keep_alive::KeepAlive;
use tokio::sync::Mutex;
use tokio::time;

use super::ConnectionState;

pub struct HeartbeatHandler;

impl HeartbeatHandler {
    /// 启动心跳任务
    pub async fn start_heartbeat_task(
        server: Arc<super::super::super::Server>,
        packet_write: Arc<Mutex<qexed_net::PacketSend>>,
        connection_state: &mut ConnectionState,
    ) {
        let (cancel_tx, mut cancel_rx) = tokio::sync::oneshot::channel();
        
        let task_handle = tokio::spawn(async move {
            Self::heartbeat_loop(server, packet_write, &mut cancel_rx).await;
        });

        connection_state.heartbeat_task = Some(task_handle);
        connection_state.heartbeat_cancellation = Some(cancel_tx);
        
        log::info!("心跳任务已启动");
    }

    /// 心跳循环
    async fn heartbeat_loop(
        server: Arc<super::super::super::Server>,
        packet_write: Arc<Mutex<qexed_net::PacketSend>>,
        cancel_rx: &mut tokio::sync::oneshot::Receiver<()>,
    ) {
        let mut interval = time::interval(Duration::from_secs(10)); // 每30秒发送一次心跳
        let mut missed_heartbeats = 0;
        const MAX_MISSED_HEARTBEATS: u8 = 3;
        // 将 cancel_rx 转换为一个 Pin<&mut Receiver<()>>
        let mut cancel_rx = std::pin::pin!(cancel_rx);

    loop {
        tokio::select! {
            _ = interval.tick() => {
                if let Err(e) = Self::send_keep_alive(&packet_write).await {
                    log::error!("发送心跳包失败: {}", e);
                    missed_heartbeats += 1;
                } else {
                    missed_heartbeats = 0; // 重置计数器
                }

                // 检查是否超过最大丢失心跳次数
                if missed_heartbeats >= MAX_MISSED_HEARTBEATS {
                    log::warn!("心跳丢失次数超过限制，断开连接");
                    break;
                }
            }
            _ = cancel_rx.as_mut() => {
                log::debug!("心跳任务收到取消信号");
                break;
            }
        }
    }
        // 清理工作
        if missed_heartbeats >= MAX_MISSED_HEARTBEATS {
            let mut packet_write_guard = packet_write.lock().await;
            let _ = packet_write_guard.shutdown().await;
            drop(packet_write_guard);
            
        }
    }

    /// 发送 Keep Alive 包
    async fn send_keep_alive(
        packet_write: &Arc<Mutex<qexed_net::PacketSend>>,
    ) -> Result<()> {
        let keep_alive_id = Self::generate_keep_alive_id();
        
        let keep_alive_packet = KeepAlive {
            keep_alive_id,
        };

        let mut packet_write_guard = packet_write.lock().await;
        let _ = packet_write_guard.send(&keep_alive_packet).await;
        drop(packet_write_guard);

        log::debug!("心跳包发送成功，ID: {}", keep_alive_id);
        Ok(())
    }

    /// 生成 Keep Alive ID
    fn generate_keep_alive_id() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64
    }

    /// 处理 Keep Alive 响应
    pub async fn handle_keep_alive_response(
        connection_state: &mut ConnectionState,
        keep_alive_id: i64,
    ) {
        log::debug!("收到心跳响应，ID: {}", keep_alive_id);
        // 这里可以添加心跳响应验证逻辑
        // 例如：验证 keep_alive_id 是否与最近发送的匹配
    }
}

/// 心跳状态监控
pub struct HeartbeatMonitor {
    last_heartbeat_time: Option<SystemTime>,
    is_connected: bool,
}

impl HeartbeatMonitor {
    pub fn new() -> Self {
        Self {
            last_heartbeat_time: None,
            is_connected: true,
        }
    }

    /// 更新最后心跳时间
    pub fn update_heartbeat(&mut self) {
        self.last_heartbeat_time = Some(SystemTime::now());
        self.is_connected = true;
    }

    /// 检查连接状态
    pub fn check_connection(&self, timeout_seconds: u64) -> bool {
        if let Some(last_time) = self.last_heartbeat_time {
            if let Ok(elapsed) = last_time.elapsed() {
                if elapsed.as_secs() > timeout_seconds {
                    return false;
                }
            }
        }
        self.is_connected
    }

    /// 标记连接断开
    pub fn mark_disconnected(&mut self) {
        self.is_connected = false;
    }
}