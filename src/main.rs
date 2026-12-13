use bevy::prelude::*;

mod characters;
mod entities;
mod maps;
mod menu;
mod tiles;
mod particles;
mod hud;
mod sounds;


use sounds::load_sounds;
use hud::HudPlugin;
use particles::update_particles;
use tiles::load_tiles;
use characters::load_characters;
use entities::{animate_player,
    camera_follow, 
    player_boosts, 
    player_hazards,
    player_coins,
    player_physics, 
    player_apples,
    CAMERA_ZOOM};
use maps::{load_level, 
    LevelEntity, 
    LevelState, 
    Score,
    LEVELS};
use menu::MenuPlugin;

#[derive(States, Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    MainMenu,
    LevelSelect,
    Playing,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MenuPlugin)
        .add_plugins(HudPlugin)
        .init_state::<AppState>()
        .insert_resource(ClearColor(Color::srgb(0.05, 0.06, 0.09)))
        .init_resource::<LevelState>()
        .init_resource::<Score>()
        .add_systems(Startup, (setup, load_characters, load_tiles, load_sounds))
        .add_systems(OnEnter(AppState::Playing), start_level)
        .add_systems(Update, update_particles) 
        .add_systems(OnExit(AppState::Playing), cleanup_level)
        .add_systems(
            Update,
            (
                level_keys,
                load_level,
                player_physics,
                player_boosts,
                player_hazards,
                player_coins,
                player_apples,
                animate_player,
                camera_follow,
            )
                .chain()
                .run_if(in_state(AppState::Playing)),
        )
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scale: CAMERA_ZOOM,
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Entering gameplay always builds the selected level fresh.
fn start_level(mut state: ResMut<LevelState>) {
    state.needs_load = true;
}

/// Leaving gameplay (back to the menu) removes the level and the player.
fn cleanup_level(mut commands: Commands, entities: Query<Entity, With<LevelEntity>>) {
    for e in &entities {
        commands.entity(e).despawn();
    }
}

/// R = restart the level, N = skip to the next one, Esc = back to the menu.
fn level_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<LevelState>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::KeyR) {
        state.needs_load = true;
    }
    if keys.just_pressed(KeyCode::KeyN) {
        state.current = (state.current + 1) % LEVELS.len();
        state.needs_load = true;
    }
    if keys.just_pressed(KeyCode::Escape) {
        next.set(AppState::MainMenu);
    }
}


