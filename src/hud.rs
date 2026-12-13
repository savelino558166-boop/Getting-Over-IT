use bevy::prelude::*;

use crate::maps::Score;
use crate::AppState;

#[derive(Component)]
struct HudRoot;

#[derive(Component)]
struct CoinText;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_hud)
            .add_systems(OnExit(AppState::Playing), despawn_hud)
            .add_systems(Update, update_coin_text.run_if(in_state(AppState::Playing)));
    }
}

fn spawn_hud(mut commands: Commands) {
    commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(16.0),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                CoinText,
                Text::new("Coins: 0"),
                TextFont {
                    font_size: FontSize::Px(32.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.85, 0.2)),
            ));
        });
}

fn despawn_hud(mut commands: Commands, roots: Query<Entity, With<HudRoot>>) {
    for e in &roots {
        commands.entity(e).despawn(); // removes the text child too
    }
}

/// Only rewrites the text when the score actually changed.
fn update_coin_text(score: Res<Score>, mut text: Single<&mut Text, With<CoinText>>) {
    if score.is_changed() {
        text.0 = format!("Coins: {}", score.coins);
    }
}