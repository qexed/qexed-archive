pub mod event;
pub mod task;
pub mod player_manager;
pub mod task_manager;
#[macro_export]
macro_rules! PlayerManagerGet {
    ($event_expr:expr, $player_manager:expr) => {{
        let (event, listen) = $event_expr;
        let _ = $player_manager.send(Box::new(event));
        listen.await?
    }};
}
