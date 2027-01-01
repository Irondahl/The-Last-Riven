# Gameplay Direction

## High concept

The Last Riven is a finite, single-player, top-down action game set during the events surrounding Serathiel's Tear in the Irondahl universe.

Creatures emerge from the Tear and threaten a small settlement. The player is one Riven, the settlement's sole defender. The player personally holds the horde back with a single sword.

## Non-negotiable design decisions

- One playable Riven.
- One sword for the entire game.
- Real-time top-down melee combat.
- Attacks are movement-directed: the last non-zero movement direction determines the sword's facing and attack direction.
- Enemies may approach from any direction and freely surround the player. Do not constrain them to lanes or scripted approach points.
- Assault phases are separated by brief intermissions.
- The settlement is the objective; the Riven is the defense.
- No tower defense, troops, automated defenses, army management, weapon collection, crafting inventory, open-world exploration, or horror gameplay.
- The game has a finite assault, climax, and conclusion.

## Combat vocabulary

- **Light slash:** Fast, repeatable sword attack.
- **Heavy slash:** Slower, stronger attack intended to create room in a crowd.
- **Dodge:** Short evasive movement in the current facing direction.
- **Parry:** Timed defensive action. Its final input window and reward will be tuned in the combat prototype.
- **Resolve:** Combat resource earned through skilled actions and spent on sword techniques.
- **Sword techniques:** Variations on the same weapon, not additional weapons.

## Enemy behaviour

Enemy families must have distinct silhouettes and readable attack tells. Their movement must permit encirclement and pressure from multiple directions. Crowd difficulty should come from combinations, timing, and positioning rather than invisible damage or arbitrary movement restrictions.

Initial family candidates:
1. Swarm creature — weak individually, dangerous in groups.
2. Brute — slow, durable, and punishing.
3. Stalker — fast and opportunistic.
4. Disruptor — ranged or area pressure that forces repositioning.

These are content targets, not a requirement to implement all families before combat feels good.

## Assault pacing

The assault has a beginning, escalation, climax, and resolution. It is divided into phases with brief intermissions. Intermissions are short recovery and choice windows, not long settlement-management segments.

## Progression

Between phases, offer a small selection of upgrades to the Riven:
- Offense: attack damage, speed, reach, stagger.
- Defense: health, dodge recovery, parry forgiveness.
- Resolve: generation, capacity, technique effectiveness.

Progression should create meaningful combat variations without adding equipment inventories or complex RPG statistics.

## Prototype decisions

- Movement direction controls facing.
- The player retains the last facing direction while stationary.
- Light and heavy attacks use that facing direction.
- Enemies pursue freely and can converge from all sides.
- Brief intermissions are the intended assault pacing.

## Deferred decisions

These require playtesting rather than speculation:
- Exact light/heavy attack arcs, range, recovery, and stagger.
- Parry timing and Resolve economy.
- Whether enemy contact causes damage continuously or only through telegraphed attacks.
- Settlement integrity and breach rules.
- Number and duration of assault phases.
- Final enemy roster and boss design.
