# Blue Hill • Arcadia architecture

Design proposal for a single-player 3D game set in a mythic ancient Greek Arcadia. The existing demo implements movement, six plots, a growth timer and a local sale. Everything below is planned.

## The first journey

Plow a plot at Onkeion, divert water into it, harvest, load a wagon, pass through the east gate, travel through Asphodel Vale, trade at the street market in Thelpusa and return. A villager keeps working while the player travels. This journey tests whether the same world survives travel, autonomous work and a save halfway through a trip.

## World topology

Connections show travel routes. Only the four exits of Onkeion have fixed compass directions. Branches beyond the Vale are schematic.

```text
                           Black Crag
                               N
                               |
Broken Marches — Ladon — W  Onkeion  E — Wall / Gate — Asphodel Vale — Thelpusa
                               |                              ├── Silverwood
                               S                              └── Singing Hills
                           The Hollow
                               |
                         Sunless Garden
```

Use Ladon, Broken Marches, Singing Hills and Thelpusa as provisional display names. Keep stable internal IDs independent of spelling. Treat the Garden as a deep area reached through the Hollow. Start with only the eastern exit traversable from home. The near riverbank can support fishing before crossing. Keep Vale branches independently configurable.

Each route records its endpoints, entry transforms, clearance, travel modes, unlock condition and physical barrier. Check access separately for walkers, wagons, herds, climbers and attackers. An intact wall can admit a climber while blocking a wagon. A broken gate changes physical access, never unrelated story flags. Test initial reachability and eventual access to every destination.

| Area | Gameplay | First environmental test |
|---|---|---|
| Onkeion | Farm, orchards, villagers, building, Demeter | A worker irrigates a field while the player is away |
| Black Crag | Ore, smelting, forging, Titan | A boulder blocks a working channel |
| Ladon River | Fishing, aquatic spawns, eventual crossing | A monster finds a valid bank exit |
| Asphodel Vale | Trade road and wall approaches | A wagon and a guard pass through the gate |
| Silverwood | Hunting and timber | A startled animal escapes around a fallen tree |
| Singing Hills | Herding and breeding | A flock follows a leader through a narrow opening |
| Thelpusa | Street market, purchase and barter | Only cargo present at the stall can be exchanged |
| Broken Marches | Battles beyond the river | Mixed enemies take different routes to a target |
| The Hollow | Southern passage and mystery | Progress persists on return |
| Sunless Garden | Hidden encounters | Entry requires reaching the deeper Hollow |

Author a biome record with habitat tags, critter populations, monster spawn rules, resource tables, shrine and one resident god. Validate these references at content load. Locations may share a biome, so decide whether the town and river need independent patrons before writing their encounters. Demeter is confirmed for Onkeion. Leave other identities open. Give each god a meeting point, dialogue state, offerings, favor and a distinct interaction. A proposed first interaction lets Demeter bless one irrigated plot for a day. Track the Titan separately.

## Rust boundaries

Keep the three crates until compilation or ownership warrants another split.

| Owner | Proposed modules and contract |
|---|---|
| hill-engine | clock, physics, navigation, spatial queries, scene extraction. Accept bodies and geometry, return contacts and paths. No crop or deity rules. |
| hill-game | world, calendar, terrain, water, agriculture, actors, jobs, combat, construction, economy, encounters, faith, persistence. Own durable state and all action validation. Depend on hill-engine. |
| hill-client | input mapping, camera, animation, rendering, audio, UI and debug overlays. Submit intentions and read snapshots. |

Keep Macroquad for grayboxing. Introduce Rapier 3D for the first collision tests, Serde and RON for content, versioned saves for mutable state, and hecs for mobile actors once villagers arrive. Use ordinary Rust structs for the region graph, terrain arrays, inventories and job board. Keep GPU resources and runtime entity handles out of saves. Evaluate wgpu with a representative animated village before committing to an asset pipeline.

**First code change.** Move position and interaction targeting out of client/src/main.rs. Replace Farm::interact(tile) with a world step taking actor intentions. Resolve reach, facing, equipment and obstruction in the game. Use the same actions for workers and players. Replace the MARKET coordinate with a market entity and the six fixed plots with editable terrain. Keep the existing demo runnable through each migration.

### One simulation clock

1. Sample held movement and consume each queued action once. A 30 Hz game tick owns the timeline.
2. Update due calendar jobs, high-level AI and reservations. Stagger expensive path searches.
3. Apply movement and tool intentions. Start with two 1/60 s physics steps per tick. Sweep fast projectiles and collect contacts.
4. Resolve hits, work and transactions in stable order. Recheck ownership, range and target revision at commit. Apply terrain edits once.
5. Invalidate affected collision, navigation and water data before the next dependent query. Advance due water and growth updates. Publish presentation events and a snapshot.
6. Save at completed tick boundaries. Interpolate presentation between snapshots. Sleep advances scheduled events in order, with a defined interruption for imminent attacks.

Use typed events for consequences such as RockSettled, ChannelBlocked and JobCompleted. Only the owning system writes its state. For example, a collision reports an impact, terrain records the obstruction, water recomputes flow, and the job board advertises clearance. Audio and UI cannot grant resources.

## Physical world

Use meters, Y up and a shared spatial origin per loaded region. Start with 1 m editable farm cells grouped into 32 × 32 chunks. Keep fine movement continuous. Represent cliffs, bridges and buildings with separate collision meshes. Test smaller channel cells before finalizing scale.

| Mechanic | Implementation and failure case |
|---|---|
| Walking and herding | Capsule controllers, ground casts, slope limits and local separation. Test stairs, banks and crowd jams. |
| Soil and irrigation | Store ground elevation, channel depth, water volume, permeability and moisture. At a slower fixed cadence compute flows from surface height differences, cap total outflow by available water and apply deltas simultaneously. Account for sources, infiltration, evaporation and overflow. Verify mass balance, dry uphill branches and recovery after blockage. |
| Plowing and orchards | Tool sweeps validate reach and land rights. Plowing changes soil state. Watering adds moisture. Crops integrate moisture over game time. Trees reserve root and canopy space and store rootstock, compatible scion, graft date and fruiting stage. |
| Clearing and building | Damage thresholds split boulders into collectible resources. A felled trunk becomes a temporary dynamic body, then a stable obstacle. Use approved blueprints, foundations, sockets and footprint checks. Protect roads, exits and critical water access. Charge materials only after validation. |
| Blade and bow | Sweep the blade between animation poses during active frames, deduplicate hits per swing. Launch arrows with velocity and gravity, use continuous collision against thin targets and cover. Reuse damage and perception for wildlife and monsters. |
| Wagon | Prototype a loaded rigid chassis with ground probes, traction, braking, steering and a tow constraint. Cargo changes mass and center of mass. Test loaded hill starts, turning radius, tipping, gate clearance and safe recovery without cargo duplication. |
| Titan | Telegraph a launch from the Crag. Simulate the final ballistic approach, bounce and roll near home. A settled rock obstructs the cells its footprint covers. Clearing it restores flow. Keep a recoverable landing outcome when home is unloaded. |
| Wall and river | Track gate angle, segment health, breach geometry and climb links. Navigation must change with collision. Fishing uses cast range, water depth, habitat and a bite timer. River monsters use water-to-bank transition points. |

## People, animals and threats

**Villagers.** Arrivals create persistent residents with a home, needs, relationships, skills and schedules. Allow meals, rest, conversation, worship and idle time. A shared job board offers chopping regrowth, tending fields, repairing channels and guarding. Score candidates by urgency, skill, distance and personal needs. Reserve targets, tools and destination capacity with expiring claims. Walk, work, commit once, release. Cancel safely if the player takes the tool, a tree disappears or a threat interrupts. Give residents shelter and care requests even when they have no productive role.

**Animals.** Share perception, navigation and health between prey, livestock and mythic species. Herds use a group destination, neighbor separation and player pressure. Track feed, trust, maturity, lineage, pairing eligibility, gestation and offspring traits. Mythic species add data-driven habitat or divine requirements. Keep named animals persistent and cap wild populations by habitat.

**Threats.** Schedule river incursions, wall assaults and Titan throws separately. Monsters evaluate villagers and player targets, then choose an open path, climb link or destructible segment. Guards respond to alarms and civilians seek reachable shelter. Expose warning time, cooldowns and damage budgets for playtesting. A proposed cozy default limits unattended losses and warns the player before irreversible harm.

**Trade and smithing.** Use one inventory transfer service for hands, storage, wagon, forge and stall. Check quantities, weight, capacity and price together. Commit both sides of barter or neither. Persist transaction IDs and cargo ownership. Record revenue and costs separately. Forge jobs consume ore and fuel once and deliver an ingot or weapon once, even across a reload.

## Travel, persistence and tooling

Keep detailed physics near the player and preload adjacent road sections for uninterrupted wagon travel. Route the rest of the world through scheduled updates. Onkeion stays active logically. A distant villager advances work by elapsed game time with the same reservations and resource costs. For a distant Titan strike, persist a single scheduled impact and obstruction ID. On activation reconstruct the obstruction or resume the flight, never both. Compare equivalent trips with home loaded and unloaded.

Save a content version, world seed, clock, random streams, region unlocks, terrain deltas, actors, jobs, divine relationships, cargo, projectiles and pending encounters. Persist stable IDs, poses and velocities. Rebuild physics handles and derived caches on load. Write atomically with a backup and migration tests. Do not assume cross-platform rigid-body replay is exact.

Build debug views for collision shapes, water flux and volume, navigation clearance, AI decisions, claims, spawn points and region activity. Add a headless fast-forward runner and scripted scenarios. Track frame and simulation time separately, especially during terrain edits and mass path invalidation.

## Delivery gates

Rough planning ranges for one experienced Rust developer working full time with placeholder art. These cover prototypes, exclude production content and polish, and should be revised after the physics experiments.

| Order | Effort | Exit test |
|---|---|---|
| 1. World and collision | 2–4 weeks | Walk through the east gate, collide with the wall, save and reload. Other exits remain blocked. |
| 2. Water and destruction | 3–5 weeks | Plow, plant, irrigate, block a channel with a rock, clear it and harvest. Verify water accounting. |
| 3. Wagon and trade | 3–5 weeks | Complete the first market journey, reload mid-trip, barter and return without losing or duplicating cargo. |
| 4. Living hamlet | 3–6 weeks | A resident arrives, works while the player travels, worships, rests and responds to an alarm. Complete the first journey with the resident active. |
| 5. Defense | 4–7 weeks | Defend a villager with bow and blade, test a breach, a climb, a river spawn and a Titan strike. |
| 6. Regional expansion | Estimate after gate 4 | Deliver orchard grafts, limited construction, herds, mythic breeding, hunting, fishing, smithing and the remaining regions with their gods and encounters. |

Before expanding content, test a loaded wagon on a slope, a branching ditch under repeated impacts and a crowd rerouting through a breached gate. These experiments determine terrain resolution, road width, simulation cost and how much custom tooling is needed. Production will also require environment and character art, rigging, animation, encounter and dialogue design, sound, accessibility and balance testing.
