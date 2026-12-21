use crate::nullpacket::NullPacket;
use crate::version::v772::client::play::event::PrePlayerJoin;
use crate::version::v772::client::play::teleport_confirm::TeleportConfirm;
use crate::version::v772::client::play::query_block_nbt::QueryBlockNbt;
use crate::version::v772::client::play::select_bundle_item::SelectBundleItem;
use crate::version::v772::client::play::set_difficulty::SetDifficulty;
use crate::version::v772::client::play::change_gamemode::ChangeGamemode;
use crate::version::v772::client::play::message_acknowledgement::MessageAcknowledgement;
use crate::version::v772::client::play::chat_command::ChatCommand;
use crate::version::v772::client::play::chat_command_signed::ChatCommandSigned;
use crate::version::v772::client::play::chat_message::ChatMessage;
use crate::version::v772::client::play::chat_session_update::ChatSessionUpdate;
use crate::version::v772::client::play::chunk_batch_received::ChunkBatchReceived;
use crate::version::v772::client::play::client_command::ClientCommand;
use crate::version::v772::client::play::tick_end::TickEnd;
use crate::version::v772::client::play::settings::Settings;
use crate::version::v772::client::play::tab_complete::TabComplete;
use crate::version::v772::client::play::configuration_acknowledged::ConfigurationAcknowledged;
use crate::version::v772::client::play::enchant_item::EnchantItem;
use crate::version::v772::client::play::window_click::WindowClick;
use crate::version::v772::client::play::close_window::CloseWindow;
use crate::version::v772::client::play::set_slot_state::SetSlotState;
use crate::version::v772::client::play::cookie_response::CookieResponse;
use crate::version::v772::client::play::custom_payload::CustomPayload;
use crate::version::v772::client::play::debug_sample_subscription::DebugSampleSubscription;
use crate::version::v772::client::play::edit_book::EditBook;
use crate::version::v772::client::play::query_entity_nbt::QueryEntityNbt;
use crate::version::v772::client::play::use_entity::UseEntity;
use crate::version::v772::client::play::generate_structure::GenerateStructure;
use crate::version::v772::client::play::keep_alive::KeepAlive;
use crate::version::v772::client::play::lock_difficulty::LockDifficulty;
use crate::version::v772::client::play::position::Position;
use crate::version::v772::client::play::position_look::PositionLook;
use crate::version::v772::client::play::look::Look;
use crate::version::v772::client::play::flying::Flying;
use crate::version::v772::client::play::vehicle_move::VehicleMove;
use crate::version::v772::client::play::steer_boat::SteerBoat;
use crate::version::v772::client::play::pick_item_from_block::PickItemFromBlock;
use crate::version::v772::client::play::pick_item_from_entity::PickItemFromEntity;
use crate::version::v772::client::play::ping_request::PingRequest;
use crate::version::v772::client::play::craft_recipe_request::CraftRecipeRequest;
use crate::version::v772::client::play::abilities::Abilities;
use crate::version::v772::client::play::block_dig::BlockDig;
use crate::version::v772::client::play::entity_action::EntityAction;
use crate::version::v772::client::play::player_input::PlayerInput;
use crate::version::v772::client::play::player_loaded::PlayerLoaded;
use crate::version::v772::client::play::pong::Pong;
use crate::version::v772::client::play::recipe_book::RecipeBook;
use crate::version::v772::client::play::displayed_recipe::DisplayedRecipe;
use crate::version::v772::client::play::name_item::NameItem;
use crate::version::v772::client::play::resource_pack_receive::ResourcePackReceive;
use crate::version::v772::client::play::advancement_tab::AdvancementTab;
use crate::version::v772::client::play::select_trade::SelectTrade;
use crate::version::v772::client::play::set_beacon_effect::SetBeaconEffect;
use crate::version::v772::client::play::held_item_slot::HeldItemSlot;
use crate::version::v772::client::play::update_command_block::UpdateCommandBlock;
use crate::version::v772::client::play::update_command_block_minecart::UpdateCommandBlockMinecart;
use crate::version::v772::client::play::set_creative_slot::SetCreativeSlot;
use crate::version::v772::client::play::update_jigsaw_block::UpdateJigsawBlock;
use crate::version::v772::client::play::update_structure_block::UpdateStructureBlock;
use crate::version::v772::client::play::set_test_block::SetTestBlock;
use crate::version::v772::client::play::update_sign::UpdateSign;
use crate::version::v772::client::play::arm_animation::ArmAnimation;
use crate::version::v772::client::play::spectate::Spectate;
use crate::version::v772::client::play::test_instance_block_action::TestInstanceBlockAction;
use crate::version::v772::client::play::block_place::BlockPlace;
use crate::version::v772::client::play::use_item::UseItem;
use crate::version::v772::client::play::custom_click_action::CustomClickAction;
qexed_packet_macros::id_to_packet!([
    TeleportConfirm,
    QueryBlockNbt,
    SelectBundleItem,
    SetDifficulty,
    ChangeGamemode,
    MessageAcknowledgement,
    ChatCommand,
    ChatCommandSigned,
    ChatMessage,
    ChatSessionUpdate,
    ChunkBatchReceived,
    ClientCommand,
    TickEnd,
    Settings,
    TabComplete,
    ConfigurationAcknowledged,
    EnchantItem,
    WindowClick,
    CloseWindow,
    SetSlotState,
    CookieResponse,
    CustomPayload,
    DebugSampleSubscription,
    EditBook,
    QueryEntityNbt,
    UseEntity,
    GenerateStructure,
    KeepAlive,
    LockDifficulty,
    Position,
    PositionLook,
    Look,
    Flying,
    VehicleMove,
    SteerBoat,
    PickItemFromBlock,
    PickItemFromEntity,
    PingRequest,
    CraftRecipeRequest,
    Abilities,
    BlockDig,
    EntityAction,
    PlayerInput,
    PlayerLoaded,
    Pong,
    RecipeBook,
    DisplayedRecipe,
    NameItem,
    ResourcePackReceive,
    AdvancementTab,
    SelectTrade,
    SetBeaconEffect,
    HeldItemSlot,
    UpdateCommandBlock,
    UpdateCommandBlockMinecart,
    SetCreativeSlot,
    UpdateJigsawBlock,
    UpdateStructureBlock,
    SetTestBlock,
    UpdateSign,
    ArmAnimation,
    Spectate,
    TestInstanceBlockAction,
    BlockPlace,
    UseItem,
    CustomClickAction,
    // 私有数据包

 ], NullPacket);
