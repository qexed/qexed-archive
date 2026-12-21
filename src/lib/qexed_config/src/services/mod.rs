use serde::{Deserialize, Serialize};

use crate::services::server_state::ServerState;
mod server_state;
mod player_save;
mod world_manager;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Services {
    pub server_state: server_state::ServerState,
}
impl Default for Services {
    fn default() -> Self {
        Services {
            server_state: ServerState::default(),
        }
    }
}
