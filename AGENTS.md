# AGENTS.md

## Project Overview

2D platformer demo ("神之天平") built with **Bevy 0.18** and **bevy_rapier2d 0.33** (Rust edition 2024). Single-file game in `src/main.rs` using Bevy's ECS paradigm.

## Commands

```sh
cargo build          # Build the game
cargo run            # Build and run
```

No test suite, linter, or CI config exists.

## Architecture

Everything lives in `src/main.rs`. The game uses Bevy's ECS with Rapier2D for physics.

**Plugin setup** (in `main`):
- `DefaultPlugins` with 1280×720 window
- `RapierPhysicsPlugin::<NoUserData>` at 100 pixels/meter
- `RapierDebugRenderPlugin` for collider visualization

**System schedule**:
- `Startup`: `setup` — spawns camera, ground, platforms, player, enemies
- `Update`: `player_movement`, `camera_follow`, `player_attack`, `enemy_take_damage`

**Components**: `Player`, `Grounded(bool)`, `Enemy { hp }`, `DyingTimer(Timer)`, `AttackZone { timer }`, `BreakablePlatform { timer, width, height }`

**Game flow**:
1. Player moves with WASD/arrows, jumps with W/Up/Space (only when `Grounded`)
2. Attack with J key — spawns a child `AttackZone` sensor collider that lasts `ATTACK_DURATION`
3. `AttackZone` collision with `Enemy` reduces HP; dead enemies get knocked back and fade via `DyingTimer`
4. `BreakablePlatform`s start a 0.5s timer on player contact, then become dynamic and fall
5. `DyingTimer` despawns entities after 3 seconds

## Conventions & Patterns

- **Physics scale**: 100 pixels per meter. Collider half-sizes used everywhere (e.g., 30px-wide sprite → `Collider::cuboid(15.0, 20.0)`)
- **Gravity**: `GravityScale(3.0)` on dynamic bodies
- **Rotation locked** on all dynamic entities via `LockedAxes::ROTATION_LOCKED`
- **Sleeping disabled** on dynamic entities via `Sleeping::disabled()`
- **Collision events**: Registered via `ActiveEvents::COLLISION_EVENTS` on entities that need them. Read through `MessageReader<CollisionEvent>` (Bevy 0.18 uses `MessageReader` not `EventReader`)
- **Entity death pattern**: Remove gameplay component (e.g., `Enemy`, `BreakablePlatform`), re-insert physics components for death animation, add `DyingTimer` for delayed despawn
- **Attack zone**: Spawned as child entity of player with `Sensor` collider, auto-despawned on timer finish
- **Pseudo-random**: `pseudo_rand()` uses a thread-local LCG — not deterministic across runs for game logic purposes
- **Spawn helpers**: `spawn_breakable_platform()` and `spawn_enemy()` take `&mut Commands` + position/dimension params

## Gotchas

- Bevy 0.18 uses `MessageReader` (not `EventReader`) and `add_message` (not `add_event`) for collision/contact events
- `Bevy Rapier 0.33` API uses `CollidingEntities` query parameter to get entities currently colliding with a sensor
- The `RapierPhysicsPlugin::<NoUserData>` generic is required — `NoUserData` means no user-data stored in rapier colliders
- Platform breakable detection happens inside `player_movement`, not its own system — collision events are consumed there
- `enemy_take_damage` re-inserts `RigidBody::Dynamic` and `Collider` on dead enemies, which is redundant for enemies that already have them but necessary because the component removal/add pattern is used for state transitions
- Camera z is hardcoded to 1000.0
- No error handling — uses `.ok()` and `.is_empty()` guards throughout
