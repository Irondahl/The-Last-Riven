# Combat Prototype

## Purpose

Validate the feel and readability of the smallest useful combat loop before producing final art, settlement content, progression, or the full assault structure.

## Current sandbox

The first prototype contains:
- A controllable placeholder Riven.
- Movement-directed facing.
- A light slash and a heavy slash.
- A short dodge.
- Five simple pursuing enemies.
- Direct enemy pursuit from all directions.
- Basic contact damage and enemy health.

All visuals are temporary coloured rectangles. They are not an art direction decision.

## Controls

| Input | Action |
| --- | --- |
| WASD | Move and set facing direction |
| J | Light slash |
| K | Heavy slash |
| Space | Dodge in facing direction |

The player retains the last movement direction when stationary. Attacks use that retained direction.

The movement-direction and forward attack-hit rules have six fast, dependency-free unit tests in `crates/game-rules`.

## Current limitations

- No animation, sound, HUD, menus, or final art.
- No parry or Resolve implementation yet.
- No enemy attack telegraphs or distinct enemy behaviours yet.
- No wave director, intermissions, settlement, or win/loss flow.
- No collision separation between enemies; overlapping is currently possible.
- Placeholder attack hit detection is a forward-facing range check, not a finished sword hitbox.
- Balance values are provisional.

## Acceptance criteria for this milestone

1. The project builds on Windows.
2. Player movement is responsive and diagonal movement is normalized.
3. Facing follows movement and remains stable while stationary.
4. Light and heavy attacks only hit targets in front of the player.
5. Enemies can approach from all directions and surround the player.
6. Dodge creates a brief, readable escape opportunity.
7. The prototype remains responsive with several enemies active.

## Next combat work

After the first build is available for external testing:
1. Add a visible attack arc/trail and hit feedback.
2. Add enemy damage reactions and readable attack tells.
3. Prototype parry timing and Resolve.
4. Add health feedback and a basic defeat/reset loop.
5. Tune crowd pressure and attack recovery based on playtesting.
