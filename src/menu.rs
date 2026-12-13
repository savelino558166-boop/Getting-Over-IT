use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{observe, Activate, Button},
};

use crate::maps::{LevelState, LEVELS};
use crate::AppState;

const BTN_NORMAL: Color = Color::srgb(0.20, 0.23, 0.33);
const BTN_HOVER: Color = Color::srgb(0.30, 0.34, 0.48);
const BTN_PRESSED: Color = Color::srgb(0.95, 0.75, 0.2);

#[derive(Component)]
struct MenuRoot;

#[derive(Clone, Copy)]
enum MenuAction {
    Play,
    LevelSelect,
    Quit,
    Back,
    Level(usize),
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::MainMenu), spawn_main_menu)
            .add_systems(OnExit(AppState::MainMenu), despawn_menu)
            .add_systems(OnEnter(AppState::LevelSelect), spawn_level_select)
            .add_systems(OnExit(AppState::LevelSelect), despawn_menu)
            .add_systems(
                Update,
                update_button_appearance.run_if(not(in_state(AppState::Playing))),
            );
    }
}

// ---------- Screens ----------

fn spawn_main_menu(mut commands: Commands) {
    spawn_menu(
        &mut commands,
        "Getting Over IT",
        &[
            ("Play".to_string(), MenuAction::Play),
            ("Level Select".to_string(), MenuAction::LevelSelect),
            ("Quit".to_string(), MenuAction::Quit),
        ],
    );
}

fn spawn_level_select(mut commands: Commands) {
    let mut buttons: Vec<(String, MenuAction)> = (0..LEVELS.len())
        .map(|i| (format!("Level {}", i + 1), MenuAction::Level(i)))
        .collect();
    buttons.push(("Back".to_string(), MenuAction::Back));
    spawn_menu(&mut commands, "SELECT LEVEL", &buttons);
}

/// Shared layout: a centred column with a title and a list of buttons.
fn spawn_menu(commands: &mut Commands, title: &str, buttons: &[(String, MenuAction)]) {
    commands
        .spawn((
            MenuRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(title),
                TextFont {
                    font_size: FontSize::Px(64.0),
                    ..default()
                },
                TextColor(Color::srgb(0.3, 0.8, 1.0)),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));

            for (label, action) in buttons {
                let action = *action;
                parent
                    .spawn((
                        Button,
                        Node {
                            width: Val::Px(260.0),
                            height: Val::Px(56.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(BTN_NORMAL),
                        // Runs when the button is clicked (the widget fires `Activate`)
                        observe(
                            move |_: On<Activate>,
                                  mut next: ResMut<NextState<AppState>>,
                                  mut level: ResMut<LevelState>,
                                  mut exit: MessageWriter<AppExit>| {
                                match action {
                                    MenuAction::Play => next.set(AppState::Playing),
                                    MenuAction::LevelSelect => next.set(AppState::LevelSelect),
                                    MenuAction::Back => next.set(AppState::MainMenu),
                                    MenuAction::Level(i) => {
                                        level.current = i;
                                        next.set(AppState::Playing);
                                    }
                                    MenuAction::Quit => {
                                        exit.write(AppExit::Success);
                                    }
                                }
                            },
                        ),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(label.clone()),
                            TextFont {
                                font_size: FontSize::Px(28.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
            }
        });
}

fn despawn_menu(mut commands: Commands, roots: Query<Entity, With<MenuRoot>>) {
    for e in &roots {
        commands.entity(e).despawn(); // recursive: removes the buttons too
    }
}

// ---------- Look ----------

/// `Button` keeps `Pressed` and `Hovered` up to date; we just pick a colour.
fn update_button_appearance(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, pressed, mut bg) in &mut buttons {
        bg.0 = match (pressed, hovered.get()) {
            (true, _) => BTN_PRESSED,
            (false, true) => BTN_HOVER,
            (false, false) => BTN_NORMAL,
        };
    }
}
