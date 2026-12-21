pub mod listen;
pub mod packet_listen;
pub mod packet_event;
pub mod services;
use std::sync::{Arc, atomic::AtomicU64};

use anyhow::Ok;
use tokio::sync::Mutex;

use crate::server::services::Services;
#[derive(Debug)]
pub struct Server {
    pub config: Arc<Mutex<qexed_config::Config>>,
    tcplistener: tokio::net::TcpListener,
    players: Arc<std::sync::atomic::AtomicU64>,
    network_compression_threshold:usize,
    pub services:Services,
    crypto_manager: qexed_core::utils::crypto::CryptoManager
}
impl Server {
    pub async fn new() -> anyhow::Result<Self> {
        let config = qexed_config::get_global_config()?;
        let tcplistener: tokio::net::TcpListener =
            qexed_net::new_tcp_server(&config.network.ip, config.network.port).await?;
        let network_compression_threshold = {
            config.game
                .network_compression_threshold.clone() as usize
        };
        let services=Services::new(config.clone());
        
        let server = Server {
            config: Arc::new(Mutex::new(config)),
            tcplistener: tcplistener,
            players: Arc::new(AtomicU64::new(0)),
            network_compression_threshold:network_compression_threshold,
            services:services,
            crypto_manager:qexed_core::utils::crypto::CryptoManager::new(),
        };
        Ok(server)
    }

}
