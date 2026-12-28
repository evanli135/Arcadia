# Simulation entry points

The first-person client still runs its own loop while terrain work continues.
For headless runs, construct `World::onkeion()` with the same nine seconds of
river warm-up as the client. Use `World::default()` to start with an empty river.
Both start at player step zero.

- Call `World::step(&field, movement)` once per step from
  `Clock::advance_physics` (60 Hz). Supply the same collision field throughout
  a run. An empty field omits village obstacles.
- Handle `PlayerEvent::Respawned` by resetting the camera. Keep consuming
  the frame's remaining steps. Draw from `snapshot().previous` and
  `snapshot().player` using the clock fraction. The world handles teleport
  interpolation and steps the river internally.
- Clone the world between steps to branch a simulation in memory. To replay
  from a checkpoint, use the same field and subsequent per-step inputs.
  Frame timing, camera state, and static geometry are external.
- The farm example uses `Homestead` separately at 30 Hz with `Clock::advance`.
  Buffer a button press until a tick consumes it. A tick moves, resolves
  interaction at the occupied tile, then grows crops. The example has its own
  map. Its plot coordinates do not describe the village.

Run `./hill test --workspace` from the repository root. The simulation
integration tests are in `game/tests/simulation.rs`.
