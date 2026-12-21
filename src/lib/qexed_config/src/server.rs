use serde::{Deserialize, Serialize};

use crate::services::Services;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub log_level: String,
    pub network: crate::network::NetworkConfig,
    pub node: crate::node::NodeConfig,
    pub game: crate::game::GameConfig,
    pub database: crate::database::DatabaseConfig,
    pub services:crate::services::Services,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            log_level: "INFO".to_string(),
            network: crate::network::NetworkConfig::default(),
            node: crate::node::NodeConfig::default(),
            game: crate::game::GameConfig {
                motd: vec![
                    "Welcome to the best server ever!".to_string(),
                    "Rust".to_string(),
                    "Good luck, have fun!".to_string(),
                ],
                favicon:"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAYAAACqaXHeAAAACXBIWXMAAA9hAAAPYQGoP6dpAAACtklEQVR42u2ay0rDQBSGJ2EQCipqERU3SkFQQUERRJSCuHDrQvcu3Powbn0DH6IIohQKIi26ELRF8FLxAlbsyksTmTC2yVwyk3ZizmySkjaT/zvnP5mT1PpuDJTgYaOEDwAAAAAAAAAAAAAAAAAAAAAAAABI5MAyX7YsS3lC07pvLCs+jAAd4DpqARXxia8BpsOzk5r6QgB0iTfZOnbU0TO9bthRCIhT0cRRpX4U4v2yUnUezJokrA10iReZX7XWYN0CdNUO0Wj7BUzm+rGJvpSJKn2c/M7ZikKQArC/1RqVnYPvjon3gyELwWp+N+j3QyJ8cHYNTU30uPuvz1V3W8yd/IHAmph3UToLqOi5uAAc8dnNDU/0eeW95SSf10UPQlgAQZEPC0U0kzAv5R3xtPDFhRQaHc+4+7flK1R5SqHba30W0HUHoe2gVAOIeFo4EZ8v1Bt7dTSzuuTCCqoHKqmvAoRAYM2PWdF3PH9eeQwUvzyf8WpB6cZiimve6rrdqmYMcylMCh6d8seFO088GbkiZkaB5ftOd4yYl/601x/KvylPxBN7DPUidC+Yjn4FTtQqYazBswETgCNueHygIR41xL94wi8ua2gk/eEer771ofvTI7SX/wrl7043Tszb4O6ijda3s6746bFu1J8e8rLCEX92WHL3afG8KDdHsB0AWHNw1wEOhJG5FTQ52uV+fqk9+grnpTHP68YCIBDoEZTuMguhZiBGA5CdTHYl2I5nCEHnhldj/1mcyBrDCABBdaEd/YUdx6jpPI8xAHQWQJl+w6gMoK0QNhNkmy3jLCCyihRprCJ5JqialrINjEhEVd8VYNPEs+4MUSynjXwsLmMJ7W+GTIh+OxsmOy7iY7cUjoN4aIaiAhCX6AcWQdX1eJz+TYbjfPFQAwAAAAAAAAAAAACl8QOub9TOwLTmGwAAAABJRU5ErkJggg==".to_string(),
                max_player: 100,
                tps: 20,
                whitelist: false,
                network_compression_threshold: 64,
                verify_decompressed_packets: true,
                chunk_render_distance: 12,
                plugin_sync: true,
                plugin_config_sync: false,
                online_mode:true,
                world: crate::game::WorldConfig {
                    world: "我的世界".to_string(),
                    db_path: "world".to_string(),
                    verify_chunk_data: true,
                    map_size: 1_000,
                    cache_ttl: 60,
                    cache_capacity: 20_000,
                    is_show_world_seed: false,
                },
                dimensions: crate::game::Dimensions {
                    allow_end: false,
                    allow_hell: false,
                },
                proxy:0,
            },
            database: crate::database::DatabaseConfig {
                connection_pool_enabled: true,
                max_connections: 100,
                min_idle_connections: 5,
                connection_timeout: 3000,
                mongodb: crate::database::MongoDBConfig {
                    connection_string: "".to_string(),
                    default_database: "app_db".to_string(),
                    timeout: 10,
                    ssl_enabled: false,
                    read_preference: "primary".to_string(),
                    write_concern: "majority".to_string(),
                    max_pool_size: 50,
                    min_pool_size: 5,
                },
                redis: crate::database::RedisConfig {
                    host: "localhost".to_string(),
                    port: 6379,
                    password: "".to_string(),
                    database: 0,
                    timeout: 2000,
                    max_connections: 20,
                    max_idle_connections: 5,
                    tls_enabled: false,
                    key_expiration_scan_interval: 60,
                },
                mysql: crate::database::MySQLConfig {
                    enabled: true,
                    host: "localhost".to_string(),
                    port: 3306,
                    database: "app_db".to_string(),
                    username: "root".to_string(),
                    password: "".to_string(),
                    charset: "utf8mb4".to_string(),
                    connect_timeout: 5,
                    max_connections: 30,
                    max_idle_connections: 10,
                    ssl_enabled: true,
                    max_lifetime: 30,
                    slow_query_threshold: 1.0,
                }
            },
            services: Services::default(),
        }
    }
}

