# Baritone Rust port — phase 1

An unofficial offline preview prototype for future use in Starling. It is not
endorsed by the Baritone authors. It does not replace or integrate the original
Java movement, world or session engine; it does not control a game character.

Original project: [cabaletta/baritone](https://github.com/cabaletta/baritone);
authors: leijurv, avecowa and other Baritone contributors.
Source revision: [1119b73b46bd0bb0e3184b01b8d8f6382e94cdd9](https://github.com/cabaletta/baritone/commit/1119b73b46bd0bb0e3184b01b8d8f6382e94cdd9)
(1.21.4). The original files remain unchanged in this fork.

Modified 2026-12-28: Rust translation of goal membership and point heuristic
math, including the original fall-cost model. Widened integer arithmetic,
explicit cost scale validation, and optional empty composite results are
intentional modifications. Original author notices retained. The full
GoalNear baseline-heuristic overload, original pathfinder, block physics,
inventory, movement executor, and game/network binding are not ported.
The bounded static 2D route preview is newly written using the ported GoalXZ
octile function. It is intended for drawing a route on a local test map only.

Source file blobs at the checked revision:
- src/api/java/baritone/api/pathing/goals/GoalXZ.java — b7271128379c3b1fbc39903f863e6dc4278bc392
- src/api/java/baritone/api/pathing/goals/GoalBlock.java — 4bebe07a321a6ca968941c13dda4a7fb5bb95464
- src/api/java/baritone/api/pathing/goals/GoalYLevel.java — 442906ad16e6c3c28999bb5b5ef744a1c6de0baa
- src/api/java/baritone/api/pathing/goals/GoalNear.java — bed74e55a4b7e835238a8fbd8085c7f5ee7963e1
- src/api/java/baritone/api/pathing/goals/GoalComposite.java — 8e13a86e4d24d6647abfa0b669e469842aaa2f72
- src/api/java/baritone/api/pathing/movement/ActionCosts.java — e229374a4c4589aab52fb19ddce59587c784f66e

The Rust component is LGPL-3.0-or-later under COPYING.LGPL3 and COPYING.GPL3.
No warranty. The complete modified Rust source is included. If distributing a
combined APK later, review LGPL/GPL obligations, attribution, corresponding
source, and the user's ability to replace/relink the modified library before
release. This prototype is not an APK.

## Run

`cargo test --locked --offline`
`cargo run --locked --offline --example map_preview`

No third-party dependencies; Rust 1.95.0 tested locally. Only synthetic maps,
no real device, public servers or gameplay tested.
