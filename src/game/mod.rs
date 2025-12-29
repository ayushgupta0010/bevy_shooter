pub mod plugins;
pub mod states;

use bevy::prelude::*;
use plugins::GamePlugins;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<states::GameState>()
            .add_plugins(GamePlugins);
    }
}
