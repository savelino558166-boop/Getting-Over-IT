use bevy::color::Alpha;
use bevy::prelude::*;
use std::f32::consts::TAU;

const PARTICLE_GRAVITY: f32 = 600.0;

#[derive(Component)]
pub struct Particle {
    vel: Vec2,
    life: f32,
    max_life: f32,
}

/// Spawns `count` particles flying outward from `pos`.
pub fn spawn_burst(commands: &mut Commands, pos: Vec2, color: Color, count: usize, speed: f32) {
    for i in 0..count {
        // Spread evenly around a circle, with 3 different speeds for variety
        let angle = i as f32 / count as f32 * TAU;
        let s = speed * (0.5 + (i % 3) as f32 * 0.25);
        commands.spawn((
            Particle {
                vel: Vec2::from_angle(angle) * s,
                life: 0.5,
                max_life: 0.5,
            },
            Sprite {
                color,
                custom_size: Some(Vec2::splat(5.0)),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, 2.0),
        ));
    }
}

/// Moves particles, fades them out, and removes them when they expire.
pub fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(Entity, &mut Particle, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (entity, mut p, mut tf, mut sprite) in &mut particles {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        p.vel.y -= PARTICLE_GRAVITY * dt;
        tf.translation += (p.vel * dt).extend(0.0);
        sprite.color = sprite.color.with_alpha(p.life / p.max_life);
    }
}