use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::f32::consts::{FRAC_PI_2, PI};

use crate::characters::CharacterAssets;
use crate::entities::spawn_player;
use crate::tiles::TileAssets;

pub const TILE: f32 = 40.0;
pub const MAP_COLS: usize = 35;
pub const MAP_ROWS: usize = 30;


// placeholder map
//"******************************",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"*............................*",
//"******************************",

// Legend:
//   * slick block (slippery wall jump)
//   #  solid block(can wall jump)  ^  spike (kills you)
//   P  player start                G  goal
//   .  empty air                   J  jump boost
//   C  coin
// Row 0 is the TOP of the screen. Every row must be MAP_COLS characters wide.
pub const LEVELS: [[&str; MAP_ROWS]; 5] = [
    // ---------- Level 1: learn to jump ----------
    [
        "************************",
        "*......................*",
        "*......................*",
        "*......................*",
        "*......................*",
        "*.........G............*",
        "*........***...........*",
        "*......................*",
        "*..............***.....*",
        "*......................*",
        "*......................*",
        "*.................******",
        "*...................****",
        "*....................***",
        "*............***.....***",
        "*.....................**",
        "*.......***...........**",
        "*P.......C............**",
        "***..**********..*******",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        
    ], [
        // lvl 2 jump and glide
"******************************",
"*............................*",
"*............................*",
"*............................*",
"*............................*",
"*............................*",
"*......................A.....*",
"*......................***.***",
"*............................*",
"*.....G......................*",
"*...****................******",
"*............................*",
"*............................*",
"***********~~........*********",
"*............................*",
"*............................*",
"*...............*****........*",
"*............................*",
"*......................C.....*",
"*....................*********",
"*.........................****",
"*..................**......***",
"*..................**.......**",
"*...............*****.......**",
"*...................***.....**",
"*....................**.....**",
"*........****........~*...****",
"*....................~*......*",
"*.............P......~*..C...*",
"******************************",
],  [
        "************************",
        "*......................*",
        "*......................*",
        "*......................*",
        "*......................*",
        "*......................*",
        "*..................G...*",
        "*......................*",
        "*^^^^^^^#...##**********",
        "*.......#...#..........*",
        "*.......#...#..........*",
        "*.......#...#..........*",
        "*.......#...#######....*",
        "*.......#..............*",
        "*.......#..............*",
        "*.......#..............*",
        "*......................*",
        "*P.....................*",
        "************************",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
    ],
    
    [
        "****************************",
        "*..........................*",
        "*.C.........G..............*",
        "****.......**..............*",
        "****.......................*",
        "*********..................*",
        "*********......C...........*",
        "************************...#",
        "************************...#",
        "******.....~.........***...#",
        "****.......~...........*...*",
        "*..........~...............*",
        "*..........~......###..*****",
        "#..........~.....<*......***",
        "#..~.............<*........*",
        "#..*...........J.<*....^...*",
        "#..*..###.....##..******...*",
        "#P.*....#.........******.C.*",
        "********#~~~~~~~~~**********",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
    ],
    
    [
        "************************",
        "*............*.........*",
        "*............*.........*",
        "#..*.........*...***...*",
        "#..*.........*...*.....*",
        "*..*****..C..*..J*.....*",
        "*......*.....*..#*.....*",
        "*......*~.~~~*..#~~~.~~*",
        "***...#*.....*..#......*",
        "***...#*.....#..*......*",
        "**#...#*~~~.~#..*......*",
        "**#....*.....#..#~~.~~~*",
        "*~~...~*........#......*",
        "*......****.....#......*",
        "*......*........*......*",
        "*......*........*......*",
        "*......*........*......*",
        "*....J.*....#****~~~~.~*",
        "*...#***....#..........*",
        "**..#.......#.G........*",
        "*...#...C...#.*........*",
        "*P..#...#...#.......****",
        "*****...#...#.......****",
        "*****~~~~~~~*~~~~*******",
        "",
        "",
        "",
        "",
        "",
        "",
        
    ],
];

// ---------- Components ----------

#[derive(Component)]
pub struct SlickWall;

#[derive(Component)]
pub struct Solid;

#[derive(Component)]
pub struct Hazard;

#[derive(Component)]
pub struct Goal;

#[derive(Component)]
pub struct JumpBoost;

#[derive(Component)]
pub struct Coin;

#[derive (Resource, Default)]
pub struct Score{
    pub coins: u32,
}

#[derive(Component)]
pub struct TriggerApple;



/// Everything tagged with this is deleted when a level is (re)loaded.
#[derive(Component)]
pub struct LevelEntity;

// ---------- Resource ----------

#[derive(Resource)]
pub struct LevelState {
    pub current: usize,
    pub needs_load: bool,
}

impl Default for LevelState {
    fn default() -> Self {
        Self {
            current: 0,
            needs_load: true,
        }
    }
}

// ---------- Helpers ----------

/// Centre of a tile in world space. The map is centred on the origin.
pub fn tile_to_world(col: usize, row: usize) -> Vec2 {
    let origin_x = -(MAP_COLS as f32) * TILE / 2.0 + TILE / 2.0;
    let origin_y = (MAP_ROWS as f32) * TILE / 2.0 - TILE / 2.0;
    Vec2::new(
        origin_x + col as f32 * TILE,
        origin_y - row as f32 * TILE,
    )
}

/// Falling below this y counts as dying.
pub fn kill_height() -> f32 {
    -(MAP_ROWS as f32) * TILE / 2.0 - 200.0
}

fn spawn_tile(
    commands: &mut Commands,
    pos: Vec2,
    image: Handle<Image>,
    size: f32,
    marker: impl Bundle,
) {
    spawn_tile_rotated(commands, pos, image, size, 0.0, marker);
}

fn spawn_tile_rotated(
    commands: &mut Commands,
    pos: Vec2,
    image: Handle<Image>,
    size: f32,
    angle: f32, // radians, counter-clockwise
    marker: impl Bundle,
) {
    commands.spawn((
        marker,
        LevelEntity,
        Sprite {
            image,
            custom_size: Some(Vec2::splat(size)),
            ..default()
        },
        Transform::from_xyz(pos.x, pos.y, 0.0)
            .with_rotation(Quat::from_rotation_z(angle)),
    ));
}

// ---------- System ----------

/// Builds the current level whenever `needs_load` is set.
pub fn load_level(
    mut commands: Commands,
    characters: Res<CharacterAssets>,
    tiles: Res<TileAssets>,
    mut state: ResMut<LevelState>,
    existing: Query<Entity, With<LevelEntity>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut score: ResMut<Score>,
) {



    if !state.needs_load {
        return;
    }
    state.needs_load = false;
    score.coins = 0;

    for entity in &existing {
        commands.entity(entity).despawn();
    }

    window.title = format!(
        "Parkour - Level {}/{}  (R restart, N next)",
        state.current + 1,
        LEVELS.len()
    );

    for (row, line) in LEVELS[state.current].iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let pos = tile_to_world(col, row);
            match ch {
                // blocks
                '*' => spawn_tile(&mut commands, pos, tiles.slickblock.clone(), TILE, (Solid, SlickWall)),
                '#' => spawn_tile(&mut commands, pos, tiles.block.clone(), TILE, Solid),
                // Hazards
                '^' => spawn_tile(&mut commands, pos + Vec2::new(0.0, -(TILE - 24.0) / 2.0), tiles.spike.clone(), 24.0, Hazard),     // points up
                'v' => spawn_tile_rotated(&mut commands, pos, tiles.spike.clone(), 24.0, PI, Hazard),                                   // points down
                '<' => spawn_tile_rotated(&mut commands, pos + Vec2::new(-(TILE - 56.0) / 2.0, 0.0), tiles.spike.clone(), 24.0, FRAC_PI_2, Hazard),     // points left
                '>' => spawn_tile_rotated(&mut commands, pos+ Vec2::new(-(TILE - 24.0) / 2.0, 0.0), tiles.spike.clone(), 24.0, -FRAC_PI_2, Hazard),                           // points right
                '~' => spawn_tile(&mut commands, pos, tiles.blockspikes.clone(), TILE, Hazard),
                'G' => spawn_tile(&mut commands, pos+ Vec2::new(0.0, -(TILE - 24.0) / 2.0), tiles.goal.clone(), 28.0, Goal),

                //powerups or triggers
                'J' => spawn_tile(&mut commands, pos + Vec2::new(0.0, -(TILE - 24.0) / 2.0), tiles.boost.clone(), 24.0, JumpBoost),
                'C' => spawn_tile(&mut commands, pos, tiles.coin.clone(), 19.0, Coin),
                'A' => spawn_tile(&mut commands, pos, tiles.trigger.clone(), 22.0, TriggerApple),

                //player
                'P' => spawn_player(&mut commands, &characters, pos),
                _ => {}
            }
        }
    }
}


