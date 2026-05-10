use macroquad::prelude::*;
use std::cell::Cell;

const SCREEN_W: f32 = 1280.0;
const SCREEN_H: f32 = 720.0;

const PLAYER_SPEED: f32 = 300.0;
const JUMP_FORCE: f32 = 500.0;
const GRAVITY: f32 = 1500.0;
const ATTACK_DURATION: f32 = 0.15;
const ATTACK_RANGE_X: f32 = 35.0;
const ATTACK_RANGE_Y: f32 = 20.0;

fn pseudo_rand() -> f32 {
    thread_local! {
        static SEED: Cell<u64> = Cell::new(12345);
    }
    SEED.with(|s| {
        let mut seed = s.get();
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        s.set(seed);
        ((seed >> 16) as u32) as f32 / u32::MAX as f32
    })
}

#[derive(Clone, Copy, PartialEq)]
enum EntityType {
    Ground,
    StaticPlatform,
    BreakablePlatform,
    Player,
    Enemy,
}

struct Entity {
    kind: EntityType,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    vx: f32,
    vy: f32,
    grounded: bool,
    hp: i32,
    dying: bool,
    dying_timer: Option<f32>,
    break_timer: Option<f32>,
    facing: f32,
}

fn aabb_overlap(ax: f32, ay: f32, aw: f32, ah: f32, bx: f32, by: f32, bw: f32, bh: f32) -> bool {
    let al = ax - aw / 2.0; let ar = ax + aw / 2.0;
    let at = ay - ah / 2.0; let ab = ay + ah / 2.0;
    let bl = bx - bw / 2.0; let br = bx + bw / 2.0;
    let bt = by - bh / 2.0; let bb = by + bh / 2.0;
    al < br && ar > bl && at < bb && ab > bt
}

#[macroquad::main("神之天平 - Platformer Demo")]
async fn main() {
    let mut entities: Vec<Entity> = Vec::new();

    let mut spawn = |kind, x, y, w, h, hp| {
        entities.push(Entity {
            kind, x, y, w, h,
            vx: 0.0, vy: 0.0,
            grounded: false,
            hp,
            dying: false,
            dying_timer: None,
            break_timer: None,
            facing: 1.0,
        });
        entities.len() - 1
    };

    spawn(EntityType::Ground, 0.0, 300.0, 2000.0, 40.0, 0);

    spawn(EntityType::BreakablePlatform, -200.0, 100.0, 120.0, 16.0, 0);
    spawn(EntityType::BreakablePlatform, 100.0, 0.0, 100.0, 16.0, 0);
    spawn(EntityType::BreakablePlatform, -50.0, -100.0, 130.0, 16.0, 0);
    spawn(EntityType::BreakablePlatform, 200.0, -180.0, 100.0, 16.0, 0);
    spawn(EntityType::BreakablePlatform, -150.0, -220.0, 110.0, 16.0, 0);

    spawn(EntityType::StaticPlatform, 300.0, 150.0, 200.0, 16.0, 0);

    let player_id = spawn(EntityType::Player, 0.0, 260.0, 30.0, 40.0, 1);

    spawn(EntityType::Enemy, 250.0, 274.0, 28.0, 28.0, 1);
    spawn(EntityType::Enemy, -250.0, 274.0, 28.0, 28.0, 1);
    spawn(EntityType::Enemy, 100.0, -26.0, 28.0, 28.0, 1);

    let mut attack_timer: Option<f32> = None;
    let mut camera_x = 0.0_f32;
    let mut camera_y = 0.0_f32;

    loop {
        let dt = get_frame_time();
        clear_background(Color::from_rgba(26, 26, 38, 255));

        // --- Player movement ---
        {
            let player = &mut entities[player_id];
            let mut dir = 0.0;
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) { dir -= 1.0; }
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) { dir += 1.0; }
            player.vx = dir * PLAYER_SPEED;
            if dir != 0.0 { player.facing = dir; }

            if (is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Space)) && player.grounded {
                player.vy = -JUMP_FORCE;
                player.grounded = false;
            }

            player.vy += GRAVITY * dt;
            player.x += player.vx * dt;
            player.y += player.vy * dt;
        }

        // --- Collision: player vs platforms ---
        {
            let (px, py, pw, ph) = {
                let p = &entities[player_id];
                (p.x, p.y, p.w, p.h)
            };
            let new_x = px;
            let mut new_y = py;
            let mut new_vy = entities[player_id].vy;
            let mut grounded = false;

            for i in 0..entities.len() {
                if i == player_id { continue; }
                let e = &entities[i];
                if e.kind != EntityType::Ground
                    && e.kind != EntityType::StaticPlatform
                    && e.kind != EntityType::BreakablePlatform
                { continue; }
                if e.dying { continue; }
                if !aabb_overlap(new_x, new_y, pw, ph, e.x, e.y, e.w, e.h) { continue; }

                let overlap_top = new_y + ph / 2.0 - (e.y - e.h / 2.0);
                if overlap_top > 0.0 && overlap_top < 30.0 {
                    new_y = e.y - e.h / 2.0 - ph / 2.0;
                    new_vy = 0.0;
                    grounded = true;

                    if e.kind == EntityType::BreakablePlatform && entities[i].break_timer.is_none() {
                        entities[i].break_timer = Some(0.5);
                    }
                }
            }

            let player = &mut entities[player_id];
            player.x = new_x;
            player.y = new_y;
            player.vy = new_vy;
            player.grounded = grounded;
        }

        // --- Attack ---
        if is_key_pressed(KeyCode::J) && attack_timer.is_none() {
            attack_timer = Some(ATTACK_DURATION);
        }
        if let Some(ref mut t) = attack_timer {
            *t -= dt;
            if *t <= 0.0 {
                attack_timer = None;
            }
        }

        if attack_timer.is_some() {
            let (pf, pvx, px, py) = {
                let p = &entities[player_id];
                (p.facing, p.vx, p.x, p.y)
            };
            let ax = px + pf * 20.0;
            let ay = py;

            for i in 0..entities.len() {
                if entities[i].kind != EntityType::Enemy || entities[i].dying { continue; }
                if !aabb_overlap(ax, ay, ATTACK_RANGE_X * 2.0, ATTACK_RANGE_Y * 2.0,
                                 entities[i].x, entities[i].y, entities[i].w, entities[i].h) { continue; }

                entities[i].hp -= 1;
                if entities[i].hp <= 0 {
                    let impulse_x = pvx.signum() * 200.0 + (pseudo_rand() * 100.0 - 50.0);
                    entities[i].vx = impulse_x;
                    entities[i].vy = -(150.0 + pseudo_rand() * 100.0);
                    entities[i].dying = true;
                    entities[i].dying_timer = Some(3.0);
                }
            }
        }

        // --- Breakable platform timers ---
        for i in 0..entities.len() {
            if entities[i].kind != EntityType::BreakablePlatform { continue; }
            if let Some(ref mut bt) = entities[i].break_timer {
                *bt -= dt;
                if *bt <= 0.0 {
                    entities[i].dying = true;
                    entities[i].vy = 50.0;
                    entities[i].dying_timer = Some(3.0);
                    entities[i].break_timer = None;
                }
            }
        }

        // --- Update dying entities ---
        for i in 0..entities.len() {
            if !entities[i].dying { continue; }
            entities[i].vy += GRAVITY * dt * 0.66;
            entities[i].x += entities[i].vx * dt;
            entities[i].y += entities[i].vy * dt;
            if let Some(ref mut t) = entities[i].dying_timer {
                *t -= dt;
            }
        }

        // --- Remove dead entities ---
        entities.retain(|e| {
            if e.dying {
                e.dying_timer.map_or(true, |t| t > 0.0)
            } else {
                true
            }
        });

        let player_id = entities.iter().position(|e| e.kind == EntityType::Player).unwrap_or(player_id);

        // --- Camera ---
        {
            let p = &entities[player_id];
            camera_x += (p.x - camera_x) * 0.1;
            camera_y += (p.y - camera_y) * 0.1;
        }

        let cam = Camera2D {
            target: vec2(camera_x, camera_y),
            zoom: vec2(1.0 / (SCREEN_W / 2.0), 1.0 / (SCREEN_H / 2.0)),
            ..Default::default()
        };
        set_camera(&cam);

        // --- Draw entities ---
        for e in &entities {
            let color = if e.dying {
                let alpha = e.dying_timer.map_or(255, |t| ((t / 3.0).clamp(0.0, 1.0) * 255.0) as u8);
                match e.kind {
                    EntityType::Enemy => Color::from_rgba(128, 128, 128, alpha),
                    _ => Color::from_rgba(180, 120, 60, alpha),
                }
            } else {
                match e.kind {
                    EntityType::Ground => Color::from_rgba(77, 77, 77, 255),
                    EntityType::StaticPlatform => Color::from_rgba(64, 64, 89, 255),
                    EntityType::BreakablePlatform => Color::from_rgba(153, 102, 51, 255),
                    EntityType::Player => Color::from_rgba(51, 153, 255, 255),
                    EntityType::Enemy => Color::from_rgba(255, 51, 51, 255),
                }
            };
            draw_rectangle(e.x - e.w / 2.0, e.y - e.h / 2.0, e.w, e.h, color);
        }

        // --- Draw attack zone ---
        if attack_timer.is_some() {
            let p = &entities[player_id];
            let ax = p.x + p.facing * 20.0 - ATTACK_RANGE_X;
            let ay = p.y - ATTACK_RANGE_Y;
            draw_rectangle(ax, ay, ATTACK_RANGE_X * 2.0, ATTACK_RANGE_Y * 2.0,
                           Color::from_rgba(255, 255, 100, 100));
        }

        set_default_camera();
        draw_text("WASD/Arrow: Move | W/Up/Space: Jump | J: Attack", 10.0, 20.0, 18.0, WHITE);

        next_frame().await
    }
}
