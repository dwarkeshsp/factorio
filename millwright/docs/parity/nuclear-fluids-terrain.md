# Nuclear power, fluids and terrain, against the wiki

Each line is a rule of the real base game (2.0) and where it stands here. "Tested" means a test in `tests/nuclear.rs` checks it against the wiki's number.

## Nuclear power
- [x] Reactor: 40 MW, 200 s to a cell, 10 MJ a degree, stops at 1,000 degrees and wastes the rest. Tested.
- [x] A used cell comes out and must be taken away, or the reactor stops. Tested.
- [x] Neighbour bonus of 100% for each running reactor that touches with all three connections. Tested.
- [x] Passes heat on whether it burns or not (1 + P/387 degrees each).
- [x] Destroyed above 900 degrees it goes up like an atomic bomb, and others with it. Tested.
- [x] Heat pipe: 1 MJ a degree, loses 1 + P/15 degrees each. Tested. Can be walked over; glows when hot.
- [x] Exchanger: 10 MW, works from 500 degrees, 103 steam of 500 degrees a second, ten steam to one water. Tested.
- [x] Turbine: 60 steam a second, 5.82 MW from steam of 500 degrees, 1.8 MW from a boiler's. Tested.
- [x] Centrifuge: ore, reprocessing, enrichment and nuclear fuel; products by chance. Tested.
- [x] Reactors, heat pipes and exchangers have circuit network settings (circuits.md).

## Uranium
- [x] One acid to one ore, none for what productivity adds; not by hand or burner drill. Tested.
- [x] Drills pass acid on to each other. Tested.
- [x] The ore glows at night.

## Fluids
- [x] A run of pipes and tanks is one body, filled evenly; 320 tiles at most from pump to pump, with a warning. Tested.
- [x] Pumps: 1,200 a second, less when the source is under 20% or the target over 80%. Tested.
- [x] Steam keeps its heat and mixes by amount. Tested.
- [x] What a removed pipe or tank held goes to the rest of its run. Tested.
- [x] A chemical plant takes the only fluid of a recipe at either opening and gives an only one at either; pipes on both are one run (public blueprints use both alike). Tested in `tests/rates.rs`.
- [x] Barrels hold 50 and come back empty. Tested.
- [x] Coal liquefaction. Tested.
- [x] The window of a pipe or tank can empty it.
- [x] An offshore pump goes on when the water around it is filled in.
- [ ] Pumps load and empty fluid wagons (with trains).

## Terrain
- [x] Cliffs in broken lines, none near the start, block walking and building, drop nothing. Tested.
- [x] Cliff explosives work on cliffs only; atomic bombs remove cliffs too. Tested.
- [ ] Marked cliffs are blown up by robots with explosives (with robots).
- [x] Fish: five to a catch, by hand or inserter; heal 80, with a pause; five put one back. Tested.
- [x] Landfill and blasts kill fish.
- [ ] Bullets and flames kill fish (with weapons). Marked water is fished by robots (with robots).
- [x] Landfill can be dug out again; brush of one to five tiles. Tested.
- [ ] Robots lay landfill under plans on water and take it up again (with robots).

## Different on purpose
- Cliffs are two tiles square and drawn as a ridge, so a long-handed inserter cannot reach across one.
- The map is 2,048 tiles across, not endless.

## Items on the ground

- One item lies on a tile; the real game lets several lie closer together.
- The wreck at the start is one ship and four pieces, always in the same places, unless something is in the way there.

## Belts, inserters and drills

- [x] A splitter given two full belts of different things puts an equal share of both on each way out. Tested.
- [x] Inserters set things down at one spot of the belt, so the rates from chest to belt come within 5% of the wiki's table. Tested.
- [x] Uranium takes twice as long to mine as other ores, and the drill's panel says so. Tested.
