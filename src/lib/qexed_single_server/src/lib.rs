use std::sync::Arc;

use anyhow::{Ok, Result};

use crate::server::Server;
mod server;
mod services;
pub async fn main() -> Result<(), anyhow::Error> {
    log::info!("启动我的世界服务器版本:{}", "1.21.8",);
    // let config = qexed_config::get_global_config()?;
    let mut server = Server::new().await?;
    server.run_services()?;
    let server2 = Arc::new(server);
    server2.listen().await?;
    log::info!("程序已退出",);
    Ok(())
}
