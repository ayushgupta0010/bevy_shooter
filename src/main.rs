use bevy::prelude::*;
use game::GamePlugin;

mod audio;
mod combat;
mod game;
mod network;
mod physics;
mod player;
mod rendering;
mod utils;

fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevy multiple shooter".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GamePlugin)
        .run()
}
