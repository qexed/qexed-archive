use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ServerState {
    /// 是否启用
    pub enabled: bool,
    /// 缓存范围（例如5，表示±5的波动范围）
    pub cache_range_players: u64,
    /// 缓存有效期（秒）
    pub cache_ttl_seconds: u64,
}
impl Default for ServerState {
    fn default() -> Self {
        ServerState {
            enabled: true,
            cache_range_players: 5,
            cache_ttl_seconds: 120,
        }
    }
}
