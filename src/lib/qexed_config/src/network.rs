use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NetworkConfig {
    pub ip: String,
    pub port: u16,
}
impl Default for NetworkConfig {
    fn default() -> Self {
        NetworkConfig {
                ip: "0.0.0.0".to_string(),
                port: 25565,
        }
    }
}