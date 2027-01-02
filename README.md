# The Last Riven

A standalone action game set in the Irondahl universe.

One Riven. One sword. A settlement behind you. A horde coming through the Tear.

## Current status

Early combat prototype foundation. The current build is a placeholder arena used to validate movement-directed sword attacks, enemy pursuit, crowd pressure, and evasive movement. It is not yet representative of final art or content.

## Design pillars

- The player is the settlement's only defender.
- The player uses one sword; variety comes from techniques and upgrades, not weapon collection.
- Sword attacks follow the player's last movement direction.
- Enemies can approach and surround the player without artificial lane restrictions.
- Assaults escalate in distinct phases separated by brief intermissions.
- The experience has a finite assault and a proper conclusion.

## Controls (prototype)

| Input | Action |
| --- | --- |
| WASD | Move; also determines facing direction |
| J | Light slash |
| K | Heavy slash |
| Space | Dodge |

## Build

Requires a current stable Rust toolchain and Bevy 0.20.1.

```sh
cargo run
```

## Project structure

- `docs/GAMEPLAY.md` — current gameplay decisions and design boundaries.
- `docs/PROTOTYPE.md` — prototype scope, controls, and known limitations.
- `src/main.rs` — current placeholder combat sandbox.
- `crates/game-rules` — dependency-free combat rules and fast unit tests.

The game is independent of the Irondahl executable and codebase. It may use established Irondahl universe lore without changing that canon.
