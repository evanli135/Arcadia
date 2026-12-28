# Guard and Farmhand implementation plan

Proposed first slice of the [Arcadia village simulation](arcadia.md). Build it in
the [headless game](../game/README.md) first. All timing and balance values below
are initial test settings.

## First playable encounter

A Farmhand walks to a ripe plot. A monster rounds a cottage during harvest.
The Farmhand raises an alarm, releases the plot and heads for shelter.
A Guard leaves patrol, intercepts the monster and fights it. When the path
is safe, the Farmhand checks the field again and finishes the harvest.
If the player harvested during the fight, the worker plants instead.
The outcome should be understandable from movement and world state alone.

Only villagers have a role, either Guard or Farmhand. A monster is a hostile
actor. The first monster pursues the closest reachable visible villager and
uses the same melee rules as a Guard. Allow it to switch to a Guard who hits it.
Use a scripted spawn so tests control exactly when work is interrupted.

## Decisions

Use a small state machine per actor. Check immediate danger and invalid targets
every game tick. Reconsider routine work every six game ticks, staggered by
actor ID. Keep a valid plan until it finishes or a higher priority interrupts.
Break ties by path cost, then stable target ID. Record the decision reason.

| Role | Priority from highest to lowest | Recovery |
| --- | --- | --- |
| Guard | Intercept a monster threatening a worker, engage nearby hostiles, investigate a reported position, patrol assigned waypoints | Stop at the patrol boundary. Search the last known position for three seconds, then return to post. |
| Farmhand | Escape danger, deliver carried produce, harvest ripe plots, plant empty plots, wait near the field | After two safe seconds, check the route and select fresh work. Keep carried produce through interruptions. |

- Perception uses distance and an unobstructed line of sight. An alarm shares
  a last seen position and observation tick with nearby allies. It expires
  after three seconds. Lose sight and the target stops updating remotely.
- Prefer a reachable shelter whose route avoids known threats. If trapped,
  move to the reachable cell with greatest threat clearance and call for help.
  Suppress repeated alarms while the same sighting is active.
- A Guard may interrupt patrol immediately. A melee attack has a windup,
  one impact and recovery. At impact check attacker, target, reach and cover
  again. Interrupting before impact deals no damage. Resolve simultaneous
  valid hits together. Incapacitated actors stop acting and release claims.
- Start with a one-load carrying limit and one communal bin. Reuse the demo's
  free planting and timed growth. Add watering once plots have moisture.
  A full bin leaves produce in hand. Retry when capacity changes.

## State and ownership

| Proposed location | Responsibility |
| --- | --- |
| game/src/actors.rs | Stable ActorId, faction, role for villagers, position, facing, health, home or post, carried goods, current task, timers and last sighting |
| game/src/jobs.rs | PlotId, revision, requested operation, worker claim, expiry tick and work progress |
| game/src/ai.rs | Read observations and propose moves, actions and alarms. Expose current target and decision reason for debugging. |
| game/src/combat.rs | Shared attack phases, hit validation, health changes and incapacitation |
| engine/src/navigation.rs | Grid A* and visibility queries over supplied obstacle data. No role or farming rules. |
| game/src/world.rs | Own actors, plots, storage, claims, tick order and committed events. Include actor views in snapshots and durable state in clones. |

Keep the existing 60 Hz World::step interface. Derive a 30 Hz game tick from
every pair of physics steps using the existing step counter. Do not run a
second wall clock. On the first substep, observe the previous committed state,
expire claims, choose intentions and arbitrate competing requests. Move on
both substeps. On the second, resolve combat before work, grow crops once,
then publish outcomes. Preserve the current player event return contract.
Give each NPC event a step and sequence number so a client processing several
steps per frame can collect them in order.

For work, claim a specific plot and revision before walking. Grant competing
claims by urgency, route cost and actor ID. Renew only on progress. Release on
danger, invalidation, timeout, incapacitation or blocked route. At completion,
validate the claim, revision, operation, reach and carrying capacity together.
Update the plot, revision and worker inventory atomically. A stale harvest must
never become a plant command. Emit one outcome after success. Route player
actions through the same validation, allowing direct player work to invalidate
an NPC claim. Store stable IDs and in-progress timers in checkpoints. Rebuild
derived paths from the same layout on restore.

## Delivery order and acceptance tests

1. **Shared layout and actors.** Add a tiny fixture with a wall, doorway,
   two plots, bin, post and shelter. Define shared walkability using Field's
   clearance rules and terrain bounds. Exclude the lethal river for villagers.
   Prevent diagonal corner cutting. Verify blocked paths time out and replan
   when the route opens. Keep the fixture independent of mountain geometry.
2. **Farmhand loop.** Extract explicit plant and harvest operations from
   Farm::try_interact. Separate crop state from the demo player's balance.
   Keep Homestead as a compatible adapter. Run two workers against one ripe
   plot in both insertion orders. Require one harvest, one delivery and no
   lost or duplicated produce. Test a stale claim and full storage.
3. **Guard loop.** Add patrol, perception, alarm response and one melee enemy.
   Test cover, interrupted windup, a moving target leaving reach, one hit per
   swing, pursuit limits and return to post.
4. **Combined encounter.** Script the opening story. Assert no work commits
   while fleeing, no attack through the cottage and no abandoned claim.
   Repeat with the player harvesting during the alarm. Clone mid-windup and
   mid-delivery. Compare ordered events, actor states and crop totals after
   replay at 30, 60 and 144 render FPS.
5. **Village integration.** Once the first-person loop uses World, supply real
   Onkeion plots, posts and shelters from shared layout data. The legacy demo
   has unrelated tile coordinates. Remove promoted residents from both static
   geometry and Field footprints in client/src/onkeion/residents.rs. Draw
   moving models from snapshots and use dynamic collision. Check for duplicate
   bodies, shadows and invisible obstacles at old spawn locations.

First milestone ends at step 2. Defer new roles, dialogue, equipment economies,
ranged attacks, offscreen scheduling and disk persistence until the combined
encounter is reliable.
