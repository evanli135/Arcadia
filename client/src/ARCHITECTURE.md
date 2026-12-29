# First-person client and simulation

Use a fixed-step world with commands in and read-only snapshots out. MVC can organize a trading screen. For the world, a villager, an input device and a scripted test should all be able to request the same action. One simulation validates it and commits the outcome, even with no camera present.

## Current source map

| File | Responsibility |
|---|---|
| engine/src/lib.rs | Accumulate time at 60 Hz for physics and 30 Hz for the legacy demo and expose a fractional tick for interpolation |
| game/src/walk.rs | Continuous terrain height, path, solid footprints and movement with acceleration and sliding. Regions bring their own height and blocked grids, bounds, slope limit and spawn point |
| game/src/atlas.rs | Which places border which, and the reachable spot where each road leaves a place |
| game/src/raid.rs | Monsters that walk in by a road, hunt the nearest villager, are knocked back by blows and run when beaten |
| game/src/flock.rs | Strayed sheep that follow the player once called and stay at the fold |
| game/src/health.rs | The player's hearts: hurt by a monster's touch, halved by armor, mending after a rest, and falling at none |
| game/src/trial.rs | The five trials of the outlying regions, and foes that keep their ground until the player comes near, then give chase |
| game/src/tale.rs | The story script and the work it asks for: chapters, spoken lines, plots, purse, sowing, reaping and selling |
| game/src/ladon.rs | Channel limits, shared wave height, flow and rigid crate dynamics |
| client/src/river.rs and river.frag | Water grid, foam, cargo meshes and warning and death overlays |
| game/src/lib.rs | Legacy turnip rules for client/examples/farm.rs |
| client/src/main.rs | Input, fixed physics steps, interpolated eye position, look controls, preview capture and frame submission |
| client/src/wash.rs and wash.frag | Render at physical display resolution, supersample smaller windows and apply limited sharpening and paper texture before drawing UI |
| client/src/look.rs | Sun, shade tones, lamps, haze, fog, sky and lens for a place. The defaults are Onkeion |
| client/src/geometry.rs | Reusable colored triangle batches, geometry helpers, and the tiles that leave out what is not in view |
| client/src/glb.rs | Read triangles, vertex colors and node and material names from GLB models, without textures or animation |
| client/src/json.rs | Small JSON reader shared by models and region settings |
| client/src/scene.rs | What the main loop draws and walks in, for Onkeion or a region |
| client/src/region/mod.rs | Read a region's settings from art/regions |
| client/src/region/layout.rs | Sort a region's nodes into kinds and work out where a walker can go |
| client/src/region/build.rs | Turn a region's settings into its light, fog and sky, and its model into batches, swaying plants, water, glow and shadows |
| client/src/region/air.rs | Drifting motes and the halos around lamps |
| client/src/onkeion/residents.rs | Place models from art/models, with shadows and footprints |
| client/src/bot.rs | The `--playtest` player: walks the real maps, does what the story asks, fights and travels, and reports whether it reached the ending |
| client/src/sound.rs | Makes every sound effect and the music from sine waves and noise, and plays them when built with `--features sound` |
| client/src/play.rs | Puts the story on screen: plots, Ploutos, what E does here, the goal, the purse and spoken lines |
| client/src/onkeion/life.rs | Small movements: chickens peck, the dog wags its tail, villagers turn to look at the walker |
| client/src/onkeion/mod.rs | Place landscape, river, vegetation and buildings with a repeatable seed |
| client/src/onkeion/village.rs | Assemble houses, awnings, shrine and obstacle footprints |
| client/src/onkeion/light.rs | Build the sky dome and sun disk, and bake a directional shadow map at startup |

Use meters with positive Y up, negative Z north and positive X east. The first-person eye sits 1.62 m above terrain. Keep look responsive at render cadence. Interpolate position between completed ticks. The current controller uses axis-separated horizontal collision, a fixed footprint and terrain height. It does not model vertical impacts or walkable steps.

## Next changes in dependency order

1. Extract game/src/regions/onkeion.rs. Move landmark transforms, dimensions and solid definitions out of the mesh builder into a shared layout. Right now the client populates Field during construction. Make headless tests load the same layout as the client. Keep decorative random numbers independent of gameplay seeds.
2. Extract client/src/input.rs and camera.rs. Map controls into movement and use commands. Validate tool reach from the simulated eye, excluding decorative head motion. Offer head bob and sensitivity settings.
3. Add engine/src/physics.rs for Rapier capsule sweeps, slope limits, stepping and dynamic contacts. Keep a shared terrain height source for render vertices and colliders. Test approaching stairs, stopping on slopes and running diagonally into corners.
4. Add game/src/world.rs and terrain.rs. Own the tick order and editable chunks here. Rebuild only dirty collision and render chunks after digging. Keep moisture and flow in game/src/water.rs. Save changed cells against a versioned layout.
5. Add actors, jobs and combat as systems over shared actor data when villagers arrive. Start with ordinary structs and introduce hecs for shared components. Publish effects after simulation commits. Store persistent IDs separately from physics or ECS handles.
6. Profile rendering before extending the map. The prototype submits every batch every frame and lighting is static. Split by region bounds for culling, instance vegetation, then test a moving sun and dynamic shadows. Keep renderer resources inside the client.

For each biome, preserve a recognizable homeward landmark, a readable walkable path and a distinct lighting palette. Use Onkeion's ochre paths, teal shutters, honey-colored fields and shrine silhouette as the baseline. Check the opening view plus the riverbank and cottage courtyards at player eye height.
