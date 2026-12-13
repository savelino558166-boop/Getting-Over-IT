use bevy::prelude::*;

// The spritesheet is a 7x7 grid of 128px cells with 1px spacing (902x902).
// Each character colour owns 9 consecutive frames, so a character's frames
// start at `colour_index * 9`. The last 4 cells of the sheet are empty.
const SHEET_PATH: &str = "spritesheet-characters-default.png";
const CELL: u32 = 128;
const SPACING: u32 = 1;
const COLUMNS: u32 = 7;
const ROWS: u32 = 7;
const FRAMES_PER_CHARACTER: usize = 9;

#[derive(Clone, Copy)]
pub enum Character {
    Tan = 0,
    Green = 1,
    Pink = 2,
    Purple = 3,
    Yellow = 4,
}

/// Which character the player uses. Change this to swap colour.
pub const PLAYER_CHARACTER: Character = Character::Green;

/// Frame offsets within a character's 9 frames (0..=8).
/// These are best guesses from the sheet - tweak them if a pose looks wrong.
pub mod pose {
    pub const IDLE: usize = 3;
    pub const WALK_A: usize = 5;
    pub const WALK_B: usize = 6;
    pub const JUMP: usize = 8;
}

#[derive(Resource)]
pub struct CharacterAssets {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

impl CharacterAssets {
    /// A sprite showing `pose` of `character`, scaled to `size` in world units.
    pub fn sprite(&self, character: Character, pose: usize, size: f32) -> Sprite {
        let mut sprite = Sprite::from_atlas_image(
            self.image.clone(),
            TextureAtlas {
                layout: self.layout.clone(),
                index: frame_index(character, pose),
            },
        );
        sprite.custom_size = Some(Vec2::splat(size));
        sprite
    }
}

pub fn frame_index(character: Character, pose: usize) -> usize {
    character as usize * FRAMES_PER_CHARACTER + pose
}

/// Startup system: loads the sheet and builds the atlas layout.
pub fn load_characters(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let layout = TextureAtlasLayout::from_grid(
        UVec2::splat(CELL),
        COLUMNS,
        ROWS,
        Some(UVec2::splat(SPACING)),
        None,
    );
    commands.insert_resource(CharacterAssets {
        image: asset_server.load(SHEET_PATH),
        layout: layouts.add(layout),
    });
}
