use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub connection_pool_enabled: bool,
    pub max_connections: u32,
    pub min_idle_connections: u32,
    pub connection_timeout: u64,
    pub mongodb: MongoDBConfig,
    pub redis: RedisConfig,
    pub mysql: MySQLConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MongoDBConfig {
    pub connection_string: String,
    pub default_database: String,
    pub timeout: u64,
    pub ssl_enabled: bool,
    pub read_preference: String,
    pub write_concern: String,
    pub max_pool_size: u32,
    pub min_pool_size: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RedisConfig {
    pub host: String,
    pub port: u16,
    pub password: String,
    pub database: u8,
    pub timeout: u64,
    pub max_connections: u32,
    pub max_idle_connections: u32,
    pub tls_enabled: bool,
    pub key_expiration_scan_interval: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MySQLConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    pub charset: String,
    pub connect_timeout: u64,
    pub max_connections: u32,
    pub max_idle_connections: u32,
    pub ssl_enabled: bool,
    pub max_lifetime: u64,
    pub slow_query_threshold: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CacheConfig {
    pub default_ttl: u64,
    pub max_entries: u64,
    pub key_prefix: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ORMConfig {
    pub auto_migrate: bool,
    pub log_queries: bool,
    pub batch_size: u32,
    pub query_timeout: u64,
}