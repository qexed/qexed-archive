use moka::sync::Cache;
use rand::seq::IndexedRandom;
use serde_json::json;
use std::time::Duration;
use lazy_static::lazy_static;
use std::sync::RwLock;
lazy_static! {
    // 全局缓存：线程安全 + TTL=10秒
    static ref GLOBAL_STATUS_CACHE: RwLock<Cache<u64, serde_json::Value>> = {
        RwLock::new(
            Cache::builder()
                .time_to_live(Duration::from_secs(10))
                .build()
        )
    };
}
pub fn build_server_status(players: u64) -> Result<serde_json::Value, anyhow::Error> {

    if let Some(val) = GLOBAL_STATUS_CACHE.read().unwrap().get(&players) {
        return Ok(val.clone());
    } else {
        let config = qexed_config::get_global_config()?;
        let mut rand_item = &config.game.motd[0];
        if let Some(random_item) = config.game.motd.choose(&mut rand::rng()) {
            rand_item = random_item;
        }
        let v = json!({
            "version": {
                "name": "1.21.8",
                "protocol": 772
            },
            "players": {
                "max": config.game.max_player,
                "online": players,
                "sample": [
                ]
            },
            "description": {
                "text": rand_item,
            },
            "favicon": &config.game.favicon,
            "enforcesSecureChat": false
        });
        GLOBAL_STATUS_CACHE.write().unwrap().insert(players, v.clone());
        return Ok(v);
    }
}
