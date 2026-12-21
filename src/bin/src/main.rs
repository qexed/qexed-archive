use tklog::{Format, ASYNC_LOG,MODE};


// 调用异步函数
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let is_true = modern_init().await;
    if !is_true{
        log::info!("程序将在3秒后关闭");
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
        return Ok(());
    }
    let is_init_true = qexed_config::init_global_config();
    if is_init_true.is_err(){
        log::error!("初始化读取配置文件失败")
    }
    let config  = qexed_config::get_global_config()?;
    // let mut config: Config = load_or_create_config()?;
    match config.node.mode.as_str() {
        "single_server" => {
            log::info!("单服务端模式激活");
            return qexed_single_server::main().await;
        }
        "child_node" => {
            log::info!("子节点模式激活");
        }
        "parent_node" => {
            log::info!("母节点模式激活");
        }
        "control"=>{
            log::info!("控制模式激活");
        }
        _ => {
            log::warn!("未知节点模式.目前版本仅支持如下模式参数:");
            log::warn!("single_server,child_node,parent_node,control");
            return Ok(())
        },
    }
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    Ok(())
}

async fn modern_init()->bool{
    log_init().await;
    log::info!("初始化中,请稍后");
    
    true
    
}

async fn log_init() {
    //初始化
    ASYNC_LOG.set_console(true)
        // .set_level(LEVEL::Trace)
        .set_cutmode_by_time("./log/server.log", MODE::DAY, 30, true).await
        .set_format(Format::LevelFlag | Format::Time | Format::ShortFileName)
        .uselog(); //启用官方log库
}
