use tokio::sync::oneshot;
use uuid::Uuid;
use qexed_entity::living_entity::avatar::player::Player;

#[derive(Debug)]
pub enum PlayerSavePacketTypesENum {
    Load,
    Save,
    Join,
    Leave,
    DeleteSelf,
}

#[derive(Debug)]
pub struct PlayerSavePacket {
    pub uuid: Uuid,
    pub types: PlayerSavePacketTypesENum,
    pub respond_to: oneshot::Sender<Option<Player>>,
    pub player_data: Option<Player>,
}

impl PlayerSavePacket {
    pub fn new(
        uuid: Uuid,
        types: PlayerSavePacketTypesENum,
        player_data: Option<Player>,
    ) -> (Self, oneshot::Receiver<Option<Player>>) {
        let (respond_to, response) = oneshot::channel();
        (
            Self {
                uuid,
                types,
                respond_to,
                player_data,
            },
            response,
        )
    }
}