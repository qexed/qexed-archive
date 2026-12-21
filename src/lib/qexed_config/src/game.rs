use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GameConfig {
    pub motd: Vec<String>,
    pub favicon:String,
    pub max_player: u32,
    pub tps: u16,
    pub whitelist: bool,
    pub network_compression_threshold: i32,
    pub verify_decompressed_packets: bool,
    pub chunk_render_distance: u8,
    pub plugin_sync: bool,
    pub plugin_config_sync: bool,
    #[serde(rename="online-mode")]
    pub online_mode:bool,
    pub world: WorldConfig,
    pub dimensions: Dimensions,
    pub proxy:u8,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WorldConfig {
    pub world: String,
    pub db_path: String,
    pub verify_chunk_data: bool,
    pub map_size: u64,
    pub cache_ttl: u64,
    pub cache_capacity: u64,
    pub is_show_world_seed: bool,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Dimensions {
    #[serde(rename = "allow-end")]
    pub allow_end: bool,
    #[serde(rename = "allow-hell")]
    pub allow_hell: bool,
}