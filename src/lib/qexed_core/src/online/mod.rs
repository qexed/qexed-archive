use qexed_net::mojang_online::query_mojang_for_usernames;
// 下阶段登录检查(是否需要正版验证)
async fn is_online(player: &String, uuids: uuid::Uuid) -> Result<bool, anyhow::Error> {
    let config = qexed_config::get_global_config()?;
    if !config.game.online_mode {
        return Ok(true);
    };
    // 检查player是否使用uuid v3生成的,是的话绝对是盗版用户
    if let Some(version) = uuids.get_version() {
        if version != uuid::Version::Random {
            return Ok(false);
        }
    }

    // 2. 检查是否是离线模式特征 (前8字节全零)
    let bytes = uuids.as_bytes();
    if bytes[0..8] == [0; 8] {
        return Ok(false);
    }
    let user_data = query_mojang_for_usernames(uuids).await;
    if user_data.is_err() {
        return Ok(false);
    }
    if *player != user_data.unwrap().name {
        return Ok(false);
    }
    return Ok(true);
}