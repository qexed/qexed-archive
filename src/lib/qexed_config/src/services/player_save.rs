use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PlayerSave {
    /// 是否启用读写功能,禁用后将无法读写数据
    pub enabled: bool,
    /// 
    /// 缓存有效期（秒）
    pub cache_ttl_seconds: u64,
}
impl Default for PlayerSave {
    fn default() -> Self {
        PlayerSave {
            enabled: true,
            cache_ttl_seconds: 120,
        }
    }
}
