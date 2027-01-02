# AGENTS.md

Instructions for AI agents and automated contributors working on **The Last Riven**.

## 1. Sources of truth

Inspect the current repository and relevant project documents before changing code. Use each document for its intended responsibility:

- [README.md](README.md): project overview, current setup, controls, and build instructions.
- [docs/GAMEPLAY.md](docs/GAMEPLAY.md): established gameplay direction and non-negotiable design decisions.
- [docs/PROTOTYPE.md](docs/PROTOTYPE.md): current prototype scope, actual behaviour, limitations, and acceptance criteria.
- [Cargo.toml](Cargo.toml): package metadata and dependencies.
- [Cargo.lock](Cargo.lock): exact dependency resolution for this application.

Do not treat chat history, old drafts, or speculative ideas as current authority when they conflict with these files. The owner is the final authority on unresolved design decisions.

## 2. Product constraints

Preserve the established identity:

- One playable Riven, one sword, and no other player-controlled defenders.
- The Riven personally holds creatures back from a small settlement.
- Sword attacks follow the player's last non-zero movement direction.
- Enemies may approach and surround the player freely; do not impose lanes or artificial approach limits.
- Assault phases have brief intermissions.
- This is real-time horde action, not tower defense, army management, settlement simulation, or an adventure RPG.
- Do not add weapon inventories, automated defenses, troops, crafting systems, or horror mechanics.

Do not silently change established decisions. If a proposed change materially alters the game, explain the trade-off and obtain owner approval before implementation.

## 3. Engineering workflow

- Use a dedicated feature branch and a pull request for implementation work.
- Prefer coherent, reviewable milestone deliveries over artificial micro-PRs.
- Inspect the current branch, related implementation, documentation, and CI state before editing.
- Keep changes focused; do not bundle unrelated refactors.
- Use the latest stable Bevy release for new work; the current baseline is Bevy 0.20.1. Check the official migration guide before adopting a newer major Bevy release. Preserve the Rust/Bevy architecture and avoid unnecessary dependencies.
- Keep gameplay values and content data-driven when that makes iteration simpler and safer.
- Update the relevant documentation when actual behaviour or accepted design decisions change.
- Do not merge pull requests or bypass the owner's review and merge process.

## 4. CI, caching, and validation

The canonical automated validation is GitHub Actions in `.github/workflows/ci.yml`.

- Keep action versions current and explicit. Prefer the established Irondahl versions already used here: `actions/checkout@v7.0.1`, `actions-rust-lang/setup-rust-toolchain@v1.17.0`, `actions/cache@v6`, and `actions/upload-artifact@v7.0.1`.
- Preserve concurrency cancellation so obsolete PR runs do not waste runner time.
- Main-branch runs are the trusted cache-warming source. PR jobs restore available caches but must not overwrite the shared main cache.
- Keep Rust dependency/build caches keyed by runner, toolchain, and dependency/configuration inputs. Restore compatible prior cache keys where safe.
- Keep incremental compilation state separate from the dependency cache and use explicit restore prefixes.
- Avoid duplicate compilation jobs and unnecessary target matrices. The jam target is Windows x86_64.
- The Windows release artifact retention period is exactly **2 days**. Do not increase it.
- Run formatting and Clippy against the default shipped feature set in CI (do not use `--all-features`, which needlessly compiles unrelated engine subsystems), and produce a Windows release build for PR verification.
- Keep gameplay rules covered by fast, dependency-free unit tests in `crates/game-rules`. Run `cargo test -p last-riven-rules --locked` in CI; do not use `cargo test --workspace` or compile the Bevy application test harness for routine validation. The owner has explicitly authorized these tests.
- Do not claim that CI compilation proves runtime correctness, combat feel, performance under a real horde, or visual quality.

The owner does not have a working desktop for local Windows playtesting. Treat CI as the build/compile environment and arrange external runtime testing when a playable Windows artifact is needed. Report exactly which checks passed and which remain unverified.

## 5. Assets and content

- Prefer code-generated, procedural, or modular assets when they reduce production cost without compromising readability.
- Use placeholders when final art is unavailable; do not block independent gameplay work on final artwork.
- Keep enemy silhouettes, attack tells, sword arcs, hit feedback, and player state readable during dense combat.
- Respect asset provenance and licensing. Do not introduce unlicensed third-party art, audio, fonts, or other content.
- Avoid expanding the visual scope beyond what the jam schedule can support.

## 6. Documentation ownership

- Put established gameplay rules in `docs/GAMEPLAY.md`.
- Put current prototype behaviour, known limitations, and acceptance criteria in `docs/PROTOTYPE.md`.
- Keep `README.md` concise and focused on project setup and current status.
- Keep this file focused on contributor and agent workflow; link to design sources instead of duplicating their full contents.
- Distinguish implemented behaviour from planned behaviour in every document.

## 7. Completion reports

Every substantial delivery report must include:

- What changed and why.
- The branch, pull request, and relevant commits.
- Documentation updated.
- CI checks and build artifacts, with their actual status.
- Known limitations and work still required.

Never describe planned or unverified behaviour as implemented.
