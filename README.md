# Blue Hill

A custom Rust 2024 engine and fantasy homestead game. Initial target is single-player desktop with an unseen first-person player and a persistent local world.

## Play the prototype

Run `./hill run` from this folder. The wrapper forwards arguments to Cargo and selects the installed macOS 26.5 SDK when available and SDKROOT is unset. The local linker failed on the default 27.0 SDK. On other setups use `cargo run` directly.

Click the game window to capture the mouse. Walk with WASD, hold left Shift to run, jump with Space, act with E, strike with F and press Esc to release the pointer.

The first story: speak with Demeter at her temple up the road, sow the six plots south of where you start, reap the barley when it ripens, carry it east through Asphodel Vale to Thelpusa and sell it to Ploutos. Then tell Demeter. After that Ploutos buys barley at three drachmae a sheaf and sells seed at one.

Once the first seed is in the ground, a monster comes to Onkeion every 75 seconds: Lycaon the wolf and the Erymanthian boar through the east gate, the giant crab out of the Ladon. Each makes for the nearest villager and carries them off unless you strike it enough times first (three, five and seven blows). A blow knocks it back, and it knocks you back if it touches you. A beaten monster runs and the village pays you. Taken villagers return when it has gone. Ploutos sells a bronze sword for 20 drachmae, which makes each blow count for two.

The east gate can be shut from the post just inside it. A shut gate holds the wolf or the boar for twenty seconds before it breaks, and a broken gate costs three drachmae to mend. The crab does not use the gate. You cannot take the east road while the gate is shut.

The second act begins once you have driven a monster off. Demeter first asks you to win the favor of the five gods who hold the country around Onkeion, one trial in each outlying region:

| Region | God | Trial |
|---|---|---|
| Black Crag | Hephaestus | He lends a pick. Mine three lumps of ore by the forge and he makes a sword whose blows count for three |
| Ladon Waters | Poseidon | Beat the giant crab on the bank |
| Silverwood | Artemis | Beat Lycaon in his den |
| Singing Hills | Pan | Beat the Erymanthian boar |
| Red Fallow | Ares | Beat three Stymphalian birds |

Four of the gods give something for their trial, and each gift does something:

| God | Gift | What it does |
|---|---|---|
| Poseidon | A bucket that never empties | Crops ripen in four fifths of the time |
| Artemis | A bow | F hits from up to nine meters, for one blow, if your aim is true |
| Pan | A scythe | Reaping one plot reaps every ripe plot |
| Ares | A helmet | A sixth heart |

These foes keep their ground until you come within about eleven meters, then chase you, and are tougher than the ones that raid the village. Each trial pays ten drachmae. With all five done, Demeter sends you down the south road to the Sunless Garden, where her veiled daughter gives you one undying seed. Sow it, guard the village for the fifty seconds it takes to ripen, reap it and bring it to Demeter. That ends the story and the raids. The other gods, one in each region, give a few drachmae the first time you speak with them.

Ploutos stocks better seed as the gods come round to you. Each kind takes longer and costs more, and fills more baskets, which he buys at three drachmae each:

| Trials done | Seed | Ripens in | Seed costs | Baskets a plot |
|---|---|---|---|---|
| 0 | Barley | 25 s | 1 | 2 |
| 1 | Wheat | 30 s | 2 | 3 |
| 2 | Grapes | 38 s | 3 | 5 |
| 3 | Olives | 46 s | 4 | 7 |
| 5 | Pomegranates | 55 s | 6 | 10 |

He sells the best kind you can pay for, and changes any seed you are carrying for it.

What you fight with shows in your hand: a sickle, then the bronze sword, then the forged one. A swing takes a little under half a second, and pressing F faster does not hit faster.

The game opens on a title over Onkeion. Enter begins, or continues a saved story. N starts a new one, which writes over the old. `--new` skips the title and the save.

A monster that gets what it came for flattens one plot of ordinary crop on its way out, once your first harvest is in. It never touches the undying wheat.

You can fish from the dock in Onkeion, just out over the water. The far end of the dock is the west road. E casts. Wait for the line that says the float has dipped, then press E again within a second and a half. Too soon or too late and the hook comes up bare. Each fish is a basket Ploutos will buy.

In the Singing Hills three of Pan's sheep have strayed. Walk within two and a half meters of one and it follows you. Lead all three to Pan and he pays eight drachmae. They stray again each time you come back.

Three sites in Onkeion are marked with stakes. With the silver, E builds on them, once each:

| What | Cost | What it does |
|---|---|---|
| A scarecrow, by the plots | 15 | A monster that feeds no longer flattens a plot |
| A grain store, south of the plots | 40 | Ploutos pays four drachmae a basket instead of three |
| A shrine to Demeter, by the south road | 30 | Monsters come half as often |

You have five hearts, shown under the purse. A monster's touch costs one, at most once a second, and the screen's edge flashes red. Left alone for six seconds you mend half a heart every two. At no hearts you fall: you wake in front of Demeter with full health and lose any barley you were carrying. Ploutos sells a bronze breastplate for 30 drachmae, once you have a sword, that halves each hurt. Drowning in the Ladon is separate and works as before.

`./hill run --release -- --playtest` hands the controls to a bot that plays the whole story on the real maps, as fast as the machine allows, and prints what it did and whether it reached the ending. It exits with an error if it is still going after an hour of game time. Run it after changing the story, the maps or the monsters.

Sound is off unless you ask for it: `./hill run --release --features sound`. That turns on macroquad's audio, which adds seven crates and, on Linux, needs the ALSA development library (`libasound2-dev`). The effects and the music are made in `client/src/sound.rs` from sine waves and noise, so there are no audio files.

Progress is written to `arcadia.save` in the folder the game is run from. Start over with `./hill run -- --new`.
 Arrow keys also look around. Use `./hill run --release` for smoother rendering. Run `./hill run -- --preview` to save the opening view to onkeion.png and exit.

![First-person view of Onkeion](onkeion.png)

This is a bounded walking study. The terrain sets eye height and simple footprints block movement. Buildings and crops are scenery. Animals, villagers and Demeter are models from [art](art/README.md) and stand still for now. Run `./hill run -- --pantheon` to meet the other gods and mythical creatures.

To reach the Ladon, follow the path toward the shrine and turn left at the crossroads. The water is lethal. Entering it triggers a 2.5 second death sequence and returns you to the village.

![Ladon rapids and drifting cargo](river.png)

The 36 m channel flows south at roughly 6 m/s. A crate starts underwater behind the upstream rocks every six seconds. The 60 Hz simulation integrates gravity, buoyancy, drag and torque at eight points per crate. Rendering samples the same wave heights. The current is prescribed and crates do not displace the rendered surface or collide with each other. Use `./hill run -- --preview --river` or `./hill run -- --preview --death` to capture either view.

Roads join Onkeion to eight more regions. A herm, a pale pillar with a gilded head, stands where each road leaves; walk up to one and press E. From Onkeion the Black Crag is north, the Ladon west, the Sunless Garden south and Asphodel Vale east. Thelpusa, Silverwood and the Singing Hills lie beyond the Vale, and the Red Fallow beyond the Ladon. Any region can also be opened directly with `./hill run --release -- --region silverwood`. The names are silverwood, black_crag, ladon_waters, singing_hills, asphodel_vale, sunless_garden, red_fallow and thelpusa. They are read from `art/regions` when the game starts. `./hill run --release -- --preview --region silverwood` saves the opening view to silverwood.png and exits; a picture of each region is beside onkeion.png. Water is shallow enough to wade, cliffs stop you, and there is nothing to do there yet but look. Add `--measure` to turn on the spot for 126 frames, print the frame time and exit; add `--draw-all` to turn off culling and compare.

The original orthographic turnip demo remains available through `./hill run --example farm`. In that example press E on a plot to plant or harvest after five seconds and E on the gold mat to sell.

Run `./hill test --workspace` and `./hill clippy --workspace --all-targets -- -D warnings`.

## Architecture

Use a fixed-step simulation with separate presentation and input. Keep MVC for future menus if helpful. See the [source layout and implementation sequence](client/src/ARCHITECTURE.md).

## Technology decisions

- Keep Macroquad as the initial platform layer. Before producing environment art, benchmark a representative farm with animated animals, vegetation and shadows. Target 60 fps at 1080p on a named baseline machine. If batching or custom lighting needs more control, implement a winit + wgpu + WGSL backend behind the same scene interface. Maintain one backend at a time.
- Author meshes in Blender and export GLB. Use one meter per unit, ground-level pivots and named sockets for tools. Validate one animated character and one modular house before scaling up asset production.
- Use flat tile arrays for soil, fences and building footprints. Store actors separately with stable IDs. Introduce hecs when actors share enough behavior to justify component queries. Start with grid A* for animals and monsters. Add Rapier 3D if slopes and moving colliders require it.
- Plan Serde + RON for item, species, crop, loot and recipe definitions. Validate IDs and references at startup. Use versioned JSON saves with a world seed, calendar, random state, entity IDs, placed objects, inventories and pending jobs. Write a temporary file and atomically rename it, retaining a backup. Test migrations and save/load equivalence.
- Start with explicit Rust systems. Add tracing for frame timings and transaction failures. Evaluate Kira for layered ambience and positional effects once the first zone is playable.

## Arcadia roadmap

See [Arcadia architecture and milestones](docs/arcadia.md) for the proposed world, physics, village simulation, and delivery plan. It supersedes the original development order. The legacy demo’s gold mat is a temporary stand-in for the street market in Thelpusa.
