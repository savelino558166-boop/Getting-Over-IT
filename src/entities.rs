use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::maps::{MAP_COLS, MAP_ROWS};
use crate::sounds::{play, SoundAssets};
use crate::characters::{pose, CharacterAssets, PLAYER_CHARACTER};
use crate::particles::spawn_burst;
use crate::maps::{kill_height,
    Coin,
    Score,
    Goal, 
    Hazard, 
    JumpBoost, 
    LevelEntity, 
    LevelState, 
    Solid, 
    SlickWall,
    TriggerApple,
    LEVELS, 
    TILE};
    

pub const PLAYER_SIZE: Vec2 = Vec2::new(26.0, 36.0); // hitbox
const CAMERA_SMOOTHING: f32 = 8.0;
pub const CAMERA_ZOOM: f32 = 0.6;


// The artwork is drawn bigger than the hitbox. VISUAL_SIZE is the on-screen
// size of the sprite; VISUAL_OFFSET_Y nudges it so the feet sit on the ground.
const VISUAL_SIZE: f32 = 48.0;
const VISUAL_OFFSET_Y: f32 = (VISUAL_SIZE - PLAYER_SIZE.y) / 2.0 - 5.0;

const MOVE_SPEED: f32 = 200.0;
const GROUND_ACCEL: f32 = 2000.0;
const AIR_ACCEL: f32 = 3000.0;
const AIR_ACCEL_BOOSTED: f32 = 6000.0;
const GRAVITY: f32 = 1800.0;
const JUMP_SPEED: f32 = 700.0;
const MAX_FALL_SPEED: f32 = 900.0;
const WALL_SLIDE_SPEED: f32 = 120.0;
const WALL_JUMP_SPEED: Vec2 = Vec2::new(240.0, 650.0);
const GLIDE_FALL_SPEED: f32 = 150.0;
const DASH_SPEED: f32 = 800.0;
const DASH_TIME: f32 = 0.2;

// Small time windows that make jumping feel forgiving
const COYOTE_TIME: f32 = 0.10; // can still jump just after leaving a ledge
const JUMP_BUFFER: f32 = 0.10; // jump pressed just before landing still counts
const WALL_JUMP_LOCK: f32 = 0.15; // brief loss of air control after a wall jump

// Hazards
const SPIKE_HALF: f32 = 12.0;
const GOAL_HALF: f32 = 14.0;

//Powerups and Triger
const BOOST_HALF: f32 = 12.0; 
const BOOST_SPEED: f32 = 1100.0; 
const COIN_HALF: f32 = 10.0;
const APPLE_HALF: f32 = 12.0;

// ---------- Components ----------

#[derive(Component)]
pub struct Player;

/// The child entity that holds the player's artwork.
#[derive(Component)]
pub struct PlayerSprite;

#[derive(Component, Default)]
pub struct Velocity(pub Vec2);

#[derive(Component, Default)]
pub struct PlayerState {
    grounded: bool,
    coyote: f32,
    jump_buffer: f32,
    /// -1.0 = touching a wall on the left, 1.0 = on the right, 0.0 = none
    wall: f32,
    wall_lock: f32,
    air_boost: f32,
    has_dash: bool,   
    dash_time: f32,   
    dash_dir: Vec2, 
    facing: f32,
}


// --------- Camera ----------
pub fn camera_follow(
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    player: Single<&Transform, (With<Player>, Without<Camera2d>)>,
    mut camera: Single<&mut Transform, (With<Camera2d>, Without<Player>)>,
) {
    let target = player.translation.truncate();
    let current = camera.translation.truncate();

    // Smoothly slide toward the player (frame-rate independent)
    let t = 1.0 - (-CAMERA_SMOOTHING * time.delta_secs()).exp();
    let mut next = current.lerp(target, t);

    // Don't scroll past the edges of the map. If the map is smaller than
    // the window on an axis, the camera stays centred on that axis.
    let map_half = Vec2::new(MAP_COLS as f32, MAP_ROWS as f32) * TILE / 2.0;
    let visible_half = window.size() * CAMERA_ZOOM / 2.0;
    let max_offset = (map_half - visible_half).max(Vec2::ZERO);
    next = next.clamp(-max_offset, max_offset);

    camera.translation.x = next.x;
    camera.translation.y = next.y;

    
}

// ---------- Spawning ----------

/// `tile_center` is the centre of the 'P' tile; the player's feet are placed
/// on the bottom of that tile. The parent entity is the (invisible) hitbox,
/// and the artwork is a child sprite so it can be sized/offset independently.
pub fn spawn_player(commands: &mut Commands, characters: &CharacterAssets, tile_center: Vec2) {
    let y = tile_center.y - (TILE - PLAYER_SIZE.y) / 2.0;
    commands
        .spawn((
            Player,
            Velocity::default(),
            PlayerState::default(),
            LevelEntity,
            Transform::from_xyz(tile_center.x, y, 1.0),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((
                PlayerSprite,
                characters.sprite(PLAYER_CHARACTER, pose::IDLE, VISUAL_SIZE),
                Transform::from_xyz(0.0, VISUAL_OFFSET_Y, 0.0),
            ));
        });
}

// ---------- Helpers ----------

/// AABB overlap test. The small epsilon stops two boxes that are merely
/// touching from counting as overlapping (floating point error).
pub fn overlaps(a_pos: Vec2, a_half: Vec2, b_pos: Vec2, b_half: Vec2) -> bool {
    const EPS: f32 = 0.01;
    let d = (a_pos - b_pos).abs();
    let limit = a_half + b_half;
    d.x < limit.x - EPS && d.y < limit.y - EPS
}

fn move_toward(current: f32, target: f32, max_delta: f32) -> f32 {
    if (target - current).abs() <= max_delta {
        target
    } else {
        current + (target - current).signum() * max_delta
    }
}

// ---------- Systems ----------

pub fn player_physics(
    mut commands: Commands,
    sounds: Res<SoundAssets>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    player: Single<(&mut Transform, &mut Velocity, &mut PlayerState), With<Player>>,
    solids: Query<(&Transform, Has<SlickWall>), (With<Solid>, Without<Player>)>,
) {
    let (mut tf, mut vel, mut st) = player.into_inner();
    // Cap dt so a lag spike can't tunnel the player through a wall
    let dt = time.delta_secs().min(1.0 / 30.0);

    // ----- input -----
    let mut input_x = 0.0;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        input_x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        input_x += 1.0;
    }
    let jump_pressed = keys.just_pressed(KeyCode::Space);
    let jump_held = keys.pressed(KeyCode::Space);

    //Dash
    let input_y = (keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW)) as i32 as f32
    - (keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS)) as i32 as f32;
    let dash_pressed = keys.just_pressed(KeyCode::ShiftLeft) || keys.just_pressed(KeyCode::KeyM);   


    // ----- timers -----
    st.jump_buffer -= dt;
    st.coyote -= dt;
    st.wall_lock -= dt;
    st.air_boost -= dt;
    st.dash_time -= dt;

    if jump_pressed {
        st.jump_buffer = JUMP_BUFFER;
    }
    if st.grounded {
        st.coyote = COYOTE_TIME;
    }

    // ----- dash -----
    if input_x != 0.0 {
        st.facing = input_x;
    }

    if dash_pressed && st.has_dash && st.dash_time <= 0.0 {
        let facing = if st.facing == 0.0 { 1.0 } else { st.facing };
        let dir = Vec2::new(input_x, input_y);
        // Hold a direction to dash that way; otherwise dash where you're facing
        st.dash_dir = if dir == Vec2::ZERO { Vec2::new(facing, 0.0) } else { dir.normalize() };
        st.has_dash = false;
        st.dash_time = DASH_TIME;
    }
    
    let dashing = st.dash_time > 0.0;

    // ----- horizontal movement -----
    if st.wall_lock <= 0.0 && !dashing {
        if st.wall_lock <= 0.0 {
            let accel = if st.grounded { GROUND_ACCEL } 
             else if st.air_boost > 0.0 {
            AIR_ACCEL_BOOSTED
            }else { AIR_ACCEL };
            vel.0.x = move_toward(vel.0.x, input_x * MOVE_SPEED, accel * dt);
        }
    }

    if dashing {
        spawn_burst(
            &mut commands,
            tf.translation.truncate() - Vec2::new(0.0, PLAYER_SIZE.y / 2.0),
            Color::srgb(4.8, 0.8, 4.8),
            6,
         80.0,
        );
        play(&mut commands, &sounds.dash);
        vel.0 = st.dash_dir * DASH_SPEED;
    } else {
        // ----- gravity -----
        vel.0.y -= GRAVITY * dt;
            // Letting go of jump early cuts the jump short (variable jump height)
        if vel.0.y > 0.0 && !jump_held {
            vel.0.y -= GRAVITY * dt;
        }
            
        vel.0.y = vel.0.y.max(-MAX_FALL_SPEED);
        // Slide slowly down a wall while pushing into it
        if st.wall != 0.0 && !st.grounded && vel.0.y < 0.0 && input_x == st.wall {
            vel.0.y = vel.0.y.max(-WALL_SLIDE_SPEED);
            spawn_burst(
                &mut commands,
                tf.translation.truncate() + Vec2::new(st.wall * PLAYER_SIZE.x / 2.0, 0.0),
                Color::srgb(0.4, 0.4, 0.4),
                3,
                5.0,
            );
        }

    }
    


    // Glide
    if vel.0.y < 0.0 && jump_held && !st.grounded {
        vel.0.y = vel.0.y.max(-GLIDE_FALL_SPEED);
    }


    // ----- jumping -----
    if st.jump_buffer > 0.0 && !dashing {
        play(&mut commands, &sounds.jump);
        if st.jump_buffer > 0.0 {
            if st.coyote > 0.0 {
                spawn_burst(
                    &mut commands,
                    tf.translation.truncate() - Vec2::new(0.0, PLAYER_SIZE.y / 2.0), // at the feet
                    Color::srgb(0.8, 0.8, 0.8),
                    6,
                 80.0,
                );
                vel.0.y = JUMP_SPEED;
                st.coyote = 0.0;
                st.jump_buffer = 0.0;
                st.grounded = false;
            } else if st.wall != 0.0 {
                // Wall jump
                vel.0 = Vec2::new(-st.wall * WALL_JUMP_SPEED.x, WALL_JUMP_SPEED.y);
                st.wall_lock = WALL_JUMP_LOCK;
                st.jump_buffer = 0.0;
                st.wall = 0.0;
                st.air_boost = 1.0;
            
            }
        }
    }

    let half = PLAYER_SIZE / 2.0;
    let tile_half = Vec2::splat(TILE / 2.0);

    // ----- move + collide on X -----
    tf.translation.x += vel.0.x * dt;
    st.wall = 0.0;
    for (solid, slick) in &solids {
        let sp = solid.translation.truncate();
        if overlaps(tf.translation.truncate(), half, sp, tile_half) {
            if vel.0.x > 0.0 {
                tf.translation.x = sp.x - tile_half.x - half.x;
                if !slick { st.wall = 1.0; }
            } else if vel.0.x < 0.0 {
                tf.translation.x = sp.x + tile_half.x + half.x;
                if !slick { st.wall = -1.0; }
            }
            vel.0.x = 0.0;
        }
    }
    

    // ----- move + collide on Y -----
    tf.translation.y += vel.0.y * dt;
    st.grounded = false;

    for (solid, _) in &solids {
        let sp = solid.translation.truncate();
        if overlaps(tf.translation.truncate(), half, sp, tile_half) {
            if vel.0.y <= 0.0 {
                tf.translation.y = sp.y + tile_half.y + half.y;
                st.grounded = true;
            } else {
                tf.translation.y = sp.y - tile_half.y - half.y;
            }
            vel.0.y = 0.0;
        }
    }
}

/// Spikes and falling out of the map restart the level; the goal loads the next one.
pub fn player_hazards(
    mut commands: Commands,
    sounds: Res<SoundAssets>,
    mut state: ResMut<LevelState>,
    player: Single<&Transform, With<Player>>,
    hazards: Query<&Transform, (With<Hazard>, Without<Player>)>,
    goals: Query<&Transform, (With<Goal>, Without<Player>)>,
) {
    let pos = player.translation.truncate();
    let half = PLAYER_SIZE / 2.0;

    if pos.y < kill_height() {
        state.needs_load = true;
        return;
    }

    for h in &hazards {
        if overlaps(pos, half, h.translation.truncate(), Vec2::splat(SPIKE_HALF)) {
            state.needs_load = true;
            play(&mut commands, &sounds.die);
            return;
        }
    }

    for g in &goals {
        if overlaps(pos, half, g.translation.truncate(), Vec2::splat(GOAL_HALF)) {
            state.current = (state.current + 1) % LEVELS.len(); // wraps to level 1 after the last
            state.needs_load = true;
            play(&mut commands, &sounds.goal);
            return;
        }
    }

}

pub fn player_boosts(
    player: Single<(&Transform, &mut Velocity), With<Player>>,
    boosts: Query<&Transform, (With<JumpBoost>, Without<Player>)>,
) {
    let (tf, mut vel) = player.into_inner();
    let pos = tf.translation.truncate();
    let half = PLAYER_SIZE / 2.0;

    for b in &boosts {
        if overlaps(pos, half, b.translation.truncate(), Vec2::splat(BOOST_HALF)) {
            vel.0.y = BOOST_SPEED;
        }
    }
}

/// Picks the sprite frame from what the player is doing.
pub fn animate_player(
    time: Res<Time>,
    player: Single<(&Velocity, &PlayerState), With<Player>>,
    mut sprite: Single<&mut Sprite, With<PlayerSprite>>,
) {
    let (vel, st) = player.into_inner();

    if vel.0.x.abs() > 10.0 {
        sprite.flip_x = vel.0.x < 0.0;
    }

    sprite.color = if st.has_dash { Color::srgb(1.0, 0.6, 0.6) } 
    else { Color::WHITE };

    let frame = if !st.grounded {
        pose::JUMP
    } else if vel.0.x.abs() > 9.0 {
        // alternate two frames while running
        if (time.elapsed_secs() * 8.0) as usize % 2 == 0 {
            pose::WALK_A
        } else {
            pose::WALK_B
        }
    } else {
        pose::IDLE
    };

    if let Some(atlas) = sprite.texture_atlas.as_mut() {
        atlas.index = crate::characters::frame_index(PLAYER_CHARACTER, frame);
    }
}


pub fn player_coins(
    mut commands: Commands,
    sounds: Res<SoundAssets>,
    mut score: ResMut<Score>,
    state: Res<LevelState>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    player: Single<&Transform, With<Player>>,
    coins: Query<(Entity, &Transform), (With<Coin>, Without<Player>)>
) {
    let pos = player.translation.truncate();
    let half = PLAYER_SIZE / 2.0;

    for (entity, coin) in &coins {
        if overlaps(pos, half, coin.translation.truncate(), Vec2::splat(COIN_HALF)) {
            commands.entity(entity).despawn();
            play(&mut commands, &sounds.coin);
            spawn_burst(&mut commands, coin.translation.truncate(), Color::srgb(1.0, 0.85, 0.2), 10, 150.0);
            score.coins += 1;
            window.title = format!(
                "Getting Over IT - Level {} - Coins: {}",
                state.current + 1,
                score.coins
            );
        }
    }
}

pub fn player_apples(
    mut commands: Commands,
    player: Single<(&Transform, &mut PlayerState), With<Player>>,
    apples: Query<(Entity, &Transform), (With<TriggerApple>, Without<Player>)>,
) {
    let (tf, mut st) = player.into_inner();
    let pos = tf.translation.truncate();
    let half = PLAYER_SIZE / 2.0;

    if st.has_dash {
        return; // already holding a charge, so leave the apple alone
    }

    for (entity, apple) in &apples {
        if overlaps(pos, half, apple.translation.truncate(), Vec2::splat(APPLE_HALF)) {
            commands.entity(entity).despawn();
            st.has_dash = true;
            break;
        }
    }
}