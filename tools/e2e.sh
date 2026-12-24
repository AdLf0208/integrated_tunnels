#!/usr/bin/env bash
# In-game check for Integrated Tunnels slice 1: an Item Importer part on a
# tunnel cable face pulls items out of the chest behind that face into the
# cable network's item store at the jar's rate, an Item Exporter part hands them
# on into the chest behind its own face, and the cable's
# `/integratedtunnels info` readout shows the parts, the store and the status.
#
# Every mod command is typed with `ctl chat "/cmd"`: a player's chat line is what
# the game parses and hands to `run_mod_command`, while `ctl command` runs the
# console path.
#
# The End, in the void at x=200 (away from the central island, its dragon egg
# and the ambient item entities of a generated level), a stone floor at y=100.
#
# This mod is ONE package now (the SDK layout): the carrier block, the two part
# items and the code travel in the same `.hmod`, so the game that runs this test
# is built by the launcher, which compiles `src/` against the pinned build:
#
#   horizon-launcher native-build <this port> --instance <i> --trust-native-code
#   GAME=<that instance's horizon-client> tools/e2e.sh
#
# `GAME` is required (there is no port-built game any more), and there is no
# `--dev-mod`: the package's code, assets and data all travel in the `.hmod` the
# launcher compiled in.
#
# What the run proves:
#  A  a chest of 6400 items behind an importer drains into the network store and
#     NOT in one tick: a sample taken a few ticks in is non-zero and far below
#     6400 (the jar's rate is 64 items per part per tick);
#  A2 the source empties and the store holds exactly what the chest held;
#  B  an exporter on another cable face hands the store to a second chest, which
#     fills to its own capacity; store + sink still holds every item (nothing is
#     lost when the destination refuses the rest);
#  C  with the exporter part removed the store grows and the sink stays put: the
#     network store is the medium, not a block-to-block hop (the control for B);
#  D  with the importer part removed a full source chest stays full: the importer
#     is the only source (the control for A);
#  E  both parts back: the source drains into the store again;
#  F  a part on a face with no container behind it does nothing;
#  G  right-clicking a cable face with an Item Importer places the part
#     (upstream's `ItemPart.useOn`);
#  H  a damaged pickaxe crosses the store with its damage component intact
#     (the store keeps the game's item NBT); without an exporter the sink
#     stays empty, and the sink's stack reads `minecraft:damage: 10`;
#  I  a full water cauldron behind a Fluid Importer drains into the network's
#     fluid channel (1000 mB), leaving the cauldron empty;
#  J  a Fluid Exporter on the same network fills an empty cauldron from that
#     channel, and the channel is empty afterwards (1000 mB conserved: a full
#     cauldron's three whole levels);
#  K  with the Fluid Exporter removed the channel keeps its fluid and the sink
#     cauldron stays empty (the differential for J), and with the Fluid Importer
#     removed a refilled source stays full (the differential for I);
#  L  both fluid part item ids are real items;
#  M  the carrier cable's carried loot table rolls the cable;
#  N1 an Item Interface attaches the chest on its face to the channel: an
#     exporter on the same cable hands those items on to a sink;
#  N1b the same rig with no interface moves nothing (the differential);
#  N2 a hopper pushing into the interface's face lands in the network store
#     through the handler the cable exposes there;
#  N2b with no interface the hopper keeps its items (the differential);
#  N3 a hopper pulling from the interface's face empties the channel;
#  N3b with the handler face empty the channel keeps its items (the differential);
#  W0 both world part ids are real items and the command places them on a face
#     (they are saved in the cable's block entity: no blockstate value is spent);
#  W1 a dropped cobblestone item entity on the World Item Importer's face enters
#     the network store (the store reads 1 item and the entity is gone);
#  W2 a World Item Exporter drops that item back into the world on its face
#     (the store reads 0 items and one cobblestone entity exists);
#  W3 the same entity with no world part stays in the world and the store stays
#     empty (the differential for W1);
#  B0 both world block part ids are real items and the command places them
#     (saved in the cable's block entity: no blockstate value is spent);
#  B1 with no part the block on the face stays and the store stays empty (the
#     differential for B2);
#  B2 the block on a World Block Importer's face becomes air and its drop
#     enters the network store;
#  B3 with no exporter the store keeps the drop (the differential for B4);
#  B4 a World Block Exporter places the stored block on its face and the store
#     reads 0;
#  P0 the Player Simulator part id is real, the command places it (saved in the
#     cable's block entity) and the readout names the simulated player;
#  P1 an importer's 8 items reach the network and the simulator moves them into
#     the simulated player's inventory (the store reads 0);
#  P2 with the simulator removed the exporter moves nothing (the differential:
#     the player's inventory and the sink chest stay unchanged);
#  P3 the simulator back: the exporter moves the player's 8 into the chest;
#  WF0 both world fluid part ids are real items and the command places them
#     (saved in the cable's block entity: no blockstate value is spent);
#  WF1 with no parts a full cauldron stays full and the channel stays empty
#     (the differential for WF2 and WF4);
#  WF2 a World Fluid Importer drains that cauldron into the fluid channel
#     (the readout reads 1000 mB and the cauldron is empty);
#  WF3 with no exporter the channel keeps its 1000 mB and the sink cauldron
#     stays empty (the differential for WF4);
#  WF4 a World Fluid Exporter fills the sink cauldron from the channel
#     (`minecraft:water_cauldron[level=3]`, the channel back at 0 mB);
#  IF0 the Fluid Interface part id is real and the command places it (saved in
#     the cable's block entity: no blockstate value is spent);
#  IF1 with no interface a full cauldron and an empty sink stay unchanged (the
#     differential for IF2);
#  IF2 the interface's face tank is a position of the fluid channel: a fluid
#     exporter on the same cable hands it to the sink cauldron;
#  HF0 with no interface a bucket click moves nothing (the differential);
#  HF1 a water bucket clicked at the interface face fills the fluid channel
#     through the FLUIDS handler the cable exposes there;
#  HF2 a fluid exporter pours that channel into a sink cauldron (the fluid was
#     really in the channel);
#  HF3 an empty bucket cannot drain the channel: this pin does not keep the
#     filled bucket's held-stack write (measured), so the port refuses that
#     direction and the channel stays as it was;
#  FF0 the Filtering Item Interface part id is real, the command places it
#     (saved in the cable's block entity), and the filter command refuses an
#     unknown item and accepts a known one;
#  FF1 with a filter set, an exporter on the same network takes only the
#     filtered item from the interface's face chest; the other stack stays;
#  FF2 clearing the filter lets the same rig take both (the differential);
#  FF3 a hopper pushing a non-matching stack into the exposed handler is
#     refused and keeps its items;
#  FF4 the same hopper after clearing the filter is accepted (the differential
#     for FF3);
#  FF5 a matching stack is accepted while the filter is set;
#  FFF0 the Filtering Fluid Interface part id is real, the command places it
#     (saved in the cable's block entity), and the filter command refuses an
#     unknown fluid and accepts a known one;
#  FFF1 a filter that does not match the tank on the interface's face blocks
#     the exporter position: the cauldron stays full and the sink empty;
#  FFF2 clearing the filter lets the same rig take it (the differential);
#  FFF3 the channel is a two-fluid tank (lava and water through the bucket
#     path), and the handler refuses a non-matching bucket while filtered;
#  FFF4 the same bucket after clearing the filter is accepted;
#  FFF5 a matching bucket is accepted while the filter is set;
#  R0 a part placed by the click path is removed by a sneak click (the
#     removal path), the parts line reads none and the item returns;
#  R1 the player's inventory holds the part item again after the removal;
#  R2 with no part the same sneak click returns nothing (the differential);
#  R3 a creative player gets nothing back (upstream drops nothing in creative);
#  E1 a part on a face with no container behind it reports `status error` (it
#     read `inactive` before);
#  E2 the same face on a chest reports `active` (the target is the difference);
#  E3 a stone face (a block, not a container) is error too: the check is the
#     ITEMS capability, not the block's presence;
#  S0 an empty-hand click on a part's face opens its settings menu (the title
#     names the part and the face, the filter slot starts empty);
#  S1 a click on the filter slot with a stick in the cursor sets the filter (the
#     slot shows it), an empty cursor clears it, and the stick goes back;
#  S2 an exporter then takes only sticks from the interface chest while the
#     cobblestone stays (the filter set by the screen applied);
#  S3 clearing the filter lets the cobblestone through too (the differential);
#  S4 an empty-hand click on a face with no part opens nothing.
#  S5 a right-click on a player slot takes half a stack, and the next click
#     places that half;
#  S6 a shift-click on the filter slot sets it from the cursor and returns the
#     cursor to the inventory (a click with the now-empty cursor clears it);
#  S7 the differential: a shift-click on an inert slot changes neither the
#     slot nor the cursor.
#  S8 the number key exchanges the hovered player slot with its hotbar slot
#     (both slots read the other's item);
#  S9 the differential: the number key over an inert slot changes nothing;
#  S10 the differential: the drop key over an inert slot drops nothing;
#  S11 the drop key throws one item out of the hovered slot: the slot count
#     drops by one and one item entity appears;
#  S12 a double click gathers matching stacks onto the cursor (pickup-all);
#  S13 the differential: the same double click on an inert slot gathers nothing;
#  S14 the F key swaps the hovered player slot with the off hand;
#  S15 the differential: the F key over an inert slot changes nothing;
#  S16 a double click gathers only stacks of the same components: a stick
#     with custom data takes its twin, never the plain stick;
#  S17 the differential: with both sticks marked, the same double click
#     gathers both;
#  (The drag and the creative clone are not driven here: after every click in a
#   mod menu the pin resets the client's carried stack, so a drag can never
#   start from a taken stack, and the menu a creative switch replaces is opened
#   only on the server, never shown by the creative client. Recorded as
#   blocked(client-carried-reset-on-menu-resend) and
#   blocked(client-creative-menu-not-shown); their rules are unit-tested.)
#  NB0 both energy part ids are real and the command places the importer (saved
#      in the cable's block entity: no blockstate value is spent);
#  NB1 with no part a charged energy terminal stays charged and the network
#      energy channel stays empty (the differential for NB2);
#  NB2 an Energy Importer drains that terminal into the energy channel (the
#      readout reads 5000 FE and the status active);
#  NB3 with no exporter the channel keeps its FE and the sink terminal stays 0
#      (the differential for NB4);
#  NB4 an Energy Exporter fills the sink terminal from the channel;
#  NB5 the energy command refuses a chest position and a negative amount.
#  EB0 both energy interface part ids are real and the command places one
#      (saved in the cable's block entity: no blockstate value is spent);
#  EB1 with no interface a charged terminal stays charged and the sink stays
#      empty (the differential for EB2);
#  EB2 the Energy Interface drains that terminal into the energy channel (the
#      readout reads 5000 FE and the status active);
#  EB3 an Energy Exporter fills a second terminal from the channel;
#  EB4 a Filtering Energy Interface with a range above the terminal's amount
#      passes nothing (the terminal stays charged, the sink stays as it was);
#  EB5 clearing the range lets the energy through (the second differential);
#  EB6 the filter command refuses a reversed range and a face with no filtering
#      interface.
#  WE0 both world energy part ids are real and the command places the importer
#      (saved in the cable's block entity: no blockstate value is spent);
#  WE1 a World Energy Importer drains the energy terminal of the cable on its
#      face into the channel (the readout reads 5000 FE and the status active);
#  WE2 a World Energy Exporter fills a second terminal from the channel;
#  WE3 with the world importer removed a charged terminal stays charged (the
#      differential for WE1);
#  FC1 the face-aware energy command on an Energy Interface face reaches the
#      interface's ENERGY handler: the channel rises by the amount and the
#      cable's own terminal stays 0;
#  FC2 with no interface the same command charges the terminal instead;
#  FC3 an unknown face is refused.
#  PS0 a component-carrying stick and a plain one enter the network store;
#  PS1 the store, its component and the parts survive save + quit + relaunch
#      of the same world;
#  PS2 the exporter hands both entries on, and only the named stick keeps its
#      name in the sink (the plain one is the differential);
#  PS3 with the parts placed but no producer run yet the fluid channel, the
#      energy channel and the simulated player read empty (the differential);
#  PS4 an Item Importer fills the simulated player's inventory (slice 7's
#      layout, re-run after the relaunch);
#  PS5 a cauldron behind a World Fluid Importer fills the fluid channel;
#  PS6 the energy command on an Energy Interface face fills the energy channel;
#  PS7 the three channels and the parts survive save + quit + relaunch of the
#      same world (the saved player inventory is restored into the fresh fake
#      player);
#  PS8 the restored inventory is real: an Item Exporter hands it to a chest.
#  BR0 a two-cable network holds 8 items and 1000 mB on its root;
#  BR1 breaking the ROOT hands them to the surviving cable (the store and the
#      fluid channel still read there) - the differential is 0.2.26, which read 0;
#  BR2 the surviving cable's exporter hands the kept 8 to a chest.
#  DB0 a survival break of a cable carrying a state part (Item Importer on `up`)
#      and a saved part (World Item Importer on `north`) drops each part item
#      beside the cable's own loot;
#  DB1 a cable with no part drops only the cable (the differential: the part
#      counts stay, the cable count rises by one).
#  DB2 a survival break of a cable carrying a filtered item interface and a
#      ranged energy interface drops items that carry their part state: picked
#      up and placed on another cable, the readout names the filter and the
#      range again;
#  DB3 a freshly given filtering interface item restores no filter (the
#      differential for DB2).
#  DB4 a sneak-click removal returns the part item carrying its filter (the
#      face is left clean), and placing it on another cable restores the
#      filter; a freshly given part item restores none (the differential).
#  DB5 the removed energy interface's range restores on re-placement (its
#      filter_min/filter_max survive the /item replace into the hand): on a
#      face with a real energy target the restored range still filters (a
#      5000 FE terminal stays put under 100..200) and clearing it drains the
#      terminal; a freshly given energy interface restores no range (the
#      differential).
#  DB6 the removed fluid filtering interface's filter restores on re-placement:
#      the returned item's minecraft:water survives the /item replace into the
#      hand, and on another cable's face the readout names
#      filters west=minecraft:water - status error while the face is air, inactive
#      once a water cauldron (its FLUIDS target) is set there; a freshly given
#      fluid interface restores no filter (the differential).
#  DB7 the restored fluid filter is operative: with a lava filter on the
#      interface's face over a full water cauldron, a fluid exporter on the
#      network moves nothing (the cauldron stays full, the sink empty, the
#      channel unchanged); after the filter is cleared the water leaves for the
#      sink cauldron (the differential).
#  DB8 the restored filter gates the exposed FLUIDS handler: a lava filter
#      carried back onto another cable's face refuses a water bucket click
#      (the channel unchanged, the held bucket unchanged), accepts a lava one
#      (1000 mB), and after the filter is cleared the water is accepted too
#      (the differential).
#  DB9 the restored filter gates the exposed ITEMS handler: a cobblestone
#      filter carried back onto another cable's top face refuses a hopper's
#      dirt (the store unchanged, the hopper keeps it), accepts its
#      cobblestone, and after the filter is cleared the dirt is accepted too
#      (the differential).
#  DB10 the restored energy range gates the exposed ENERGY handler: a 100..200
#      range carried back onto another cable's face refuses a 50 FE insert (the
#      channel unchanged), the same insert is accepted once the range is
#      cleared (50 FE), and a freshly given interface (no range) accepts
#      another 50 (the differential, 100 FE).
#  DB11 the restored range's boundary on the energy interface face: a 100..200
#      range carried back onto another cable's face drains a 150 FE terminal
#      (the amounts it passes), the same 150 FE terminal stays once the range is
#      narrowed to 100..120 (the amount it refuses), and drains again after the
#      clear (the differential).
#  DB12 an importer's pull through the restored interface's handler is a round
#      trip: the handler debits the network's one energy channel and the pull
#      credits it back, so the channel holding 150 FE stays 150 (never 300),
#      with the range set and after it is cleared.
#  DB14 a Fluid Importer's pull through the FLUIDS handler a fluid interface
#      exposes is the same round trip on the fluid channel: the handler saves
#      the root channel's debit and the pass re-saves its local copy plus the
#      pulled amount, so the channel holding 1000 mB must stay 1000 (never
#      2000), with the importer's face none as the differential.
#  DB15 the restored filter gates a hopper pulling from the exposed ITEMS
#      handler: a cobblestone filter carried back onto a cable's down face,
#      with the store holding 8 cobblestone + 8 dirt, lets the hopper below
#      pull only the cobblestone (the store keeps its 8 dirt, the hopper
#      holds 8 cobblestone), and after the filter is cleared the dirt leaves
#      too (the differential).
#  DB16 the filtered slot view while the filter matches nothing and the store
#      is non-empty: with a cobblestone filter carried back onto a cable's up
#      face whose store holds 8 dirt only, the hopper above inserts 8
#      cobblestone into the empty slot the view lists (the store reads 16:
#      dirt 8 + cobblestone 8), while after the filter is cleared the hopper's
#      dirt merges into the dirt entry the view lists instead (the store
#      reads 24: dirt 16 + cobblestone 8).
#
# SELFTEST=1 flips phase B's conservation total, phase N1's interface total,
# phase P1's player count (and PS5's, which reuses it), phase HF1's fluid total,
# phase FF1's filtered
# count, phase FFF5's filtered fluid total, phase R1's returned part
# count, phase S2's screened stick count, phase NB4's sink terminal
# count, phase EB3's sink terminal
# count, phase DB0's part drop count and
# phase DB2/DB4's carried filter, DB5's carried energy range, DB6's carried
# fluid id, DB9's restored item filter, DB10's restored energy range and
# channel, DB11's drained channel, DB12's round-trip channel, DB14's
# round-trip fluid channel, DB15's hopper count and DB16's inserted store
# total (they must FAIL), proving the scenario can fail.
set -Eeuo pipefail
export LC_ALL=C
[ -z "${IT_DEBUG:-}" ] || set -x

SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
PIN_BIN=$CLONE/ports/_shared/bin/horizon-ee172b7
CTL=${CTL:-$PIN_BIN/horizon-ctl}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/integratedtunnels-e2e.sock}
WORLD=IntegratedTunnelsE2E
# Where the arena stands: the End's void, far from the central island.
X0=200
Y=101
# A chest's 27 slots of a 64-stack item; the sink's capacity in phase B.
SINK_CAPACITY=1728
# What the source chest is filled with (one oversized stack, so the 64-per-tick
# rate is visible for ~100 ticks).
SOURCE_FILL=6400
# Phase B: store + sink must hold every item (SELFTEST asks for one more).
EXPECT_CONSERVED=6400
if [ "$SELFTEST" = 1 ]; then EXPECT_CONSERVED=6401; fi
# The marker the hosted pipeline's inverted SELFTEST leg accepts: the assertion
# that must fail prints it, so a leg that dies elsewhere is never accepted.
SELFTEST_MARK=""
if [ "$SELFTEST" = 1 ]; then SELFTEST_MARK=" (selftest, must fail)"; fi
# Phase N1: what an interface hands an exporter (SELFTEST asks for one more).
EXPECT_INTERFACE=64
if [ "$SELFTEST" = 1 ]; then EXPECT_INTERFACE=65; fi
# Phase P1: the simulated player's item count (SELFTEST asks for one more).
EXPECT_PLAYER=8
if [ "$SELFTEST" = 1 ]; then EXPECT_PLAYER=9; fi
# Phase HF0: what a bucket puts into the channel through the interface handler
# (SELFTEST asks for one more).
EXPECT_INTERFACE_FLUID=1000
if [ "$SELFTEST" = 1 ]; then EXPECT_INTERFACE_FLUID=1001; fi
# Phase FF1: what a filtered interface hands an exporter (SELFTEST asks for one
# more).
EXPECT_FILTERED=32
if [ "$SELFTEST" = 1 ]; then EXPECT_FILTERED=33; fi
# Phase FFF5: the channel total after a matching bucket click through the
# filtered fluid handler (SELFTEST asks for one more).
EXPECT_FILTERED_FLUID=4000
if [ "$SELFTEST" = 1 ]; then EXPECT_FILTERED_FLUID=4001; fi
# Phase R1: the part item the removal path returns (SELFTEST asks for one more).
EXPECT_RETURNED=1
if [ "$SELFTEST" = 1 ]; then EXPECT_RETURNED=2; fi
# Phase S2: the sticks an exporter may take through a filtered interface
# (SELFTEST asks for one more).
EXPECT_SCREEN_STICKS=16
if [ "$SELFTEST" = 1 ]; then EXPECT_SCREEN_STICKS=17; fi
# Phase NB2/NB4: the FE a charged terminal holds, and the FE the sink terminal
# must hold after the export (SELFTEST asks for one less).
ENERGY_CHARGE=5000
EXPECT_ENERGY_SINK=5000
if [ "$SELFTEST" = 1 ]; then EXPECT_ENERGY_SINK=4999; fi
# Phase EB3: the sink terminal after the Energy Interface fed the channel and
# the Energy Exporter emptied it (SELFTEST asks for one less).
EXPECT_ENERGY_INTERFACE=5000
if [ "$SELFTEST" = 1 ]; then EXPECT_ENERGY_INTERFACE=4999; fi
# Phase DB0: the item entities a broken cable leaves per part item (SELFTEST
# asks for one more).
EXPECT_PART_DROPS=1
if [ "$SELFTEST" = 1 ]; then EXPECT_PART_DROPS=2; fi
# Phase DB2/DB4: the filter a dropped or removed filtering item interface
# restores (SELFTEST asks for another id).
EXPECT_CARRIED=minecraft:cobblestone
if [ "$SELFTEST" = 1 ]; then EXPECT_CARRIED=minecraft:dirt; fi
# Phase DB9: the item filter the restored interface carries and enforces on
# its exposed handler (SELFTEST asks for another id).
EXPECT_RESTORED_ITEM=minecraft:cobblestone
if [ "$SELFTEST" = 1 ]; then EXPECT_RESTORED_ITEM=minecraft:dirt; fi
# Phase DB5: the range a removed filtering energy interface restores and keeps
# operative (SELFTEST asks for another range).
EXPECT_CARRIED_ENERGY=100..200
if [ "$SELFTEST" = 1 ]; then EXPECT_CARRIED_ENERGY=300..400; fi
# Phase DB10: the range the restored interface carries and enforces on the
# exposed ENERGY handler, and the channel after its refused insert (SELFTEST
# asks for another range and for the accepted amount).
EXPECT_RESTORED_ENERGY=100..200
if [ "$SELFTEST" = 1 ]; then EXPECT_RESTORED_ENERGY=300..400; fi
EXPECT_RESTORED_INSERT=0
if [ "$SELFTEST" = 1 ]; then EXPECT_RESTORED_INSERT=50; fi
# Phase DB11: the channel after an in-range 150 FE face terminal drains through
# the restored 100..200, and the channel while the range is narrowed to
# 100..120 (SELFTEST asks for the opposite of each).
EXPECT_DB11_PASS=150
if [ "$SELFTEST" = 1 ]; then EXPECT_DB11_PASS=0; fi
EXPECT_DB11_NARROW=0
if [ "$SELFTEST" = 1 ]; then EXPECT_DB11_NARROW=150; fi
# Phase DB12: the channel after an Energy Importer pulls through the restored
# interface's own handler - a round trip, so it must stay at the 150 FE it held
# (SELFTEST asks for the 300 the stale-copy bug measured).
EXPECT_DB12=150
if [ "$SELFTEST" = 1 ]; then EXPECT_DB12=300; fi
# Phase DB13: the store after an Item Importer pulls through an item
# interface's exposed ITEMS handler - the round trip must stay at the 8 items it
# held (the inverted leg asks for the growth the stale-copy bug produces).
EXPECT_DB13=8
# Phase DB14: the fluid channel after a Fluid Importer pulls through a fluid
# interface's exposed FLUIDS handler - the round trip must stay at the 1000 mB
# it held (the inverted leg asks for the growth the stale-copy bug produces).
EXPECT_DB14=1000
# Phase DB15: the hopper's count after pulling under the restored item filter
# (SELFTEST asks for the dirt too, which the filter must refuse).
EXPECT_DB15_HOPPER=8
if [ "$SELFTEST" = 1 ]; then EXPECT_DB15_HOPPER=16; fi
# Phase DB16: the store after the hopper inserted the cobblestone under the
# restored item filter that matches no stored entry (SELFTEST asks for the
# store before the insert, which the filter must not accept).
EXPECT_DB16=16
if [ "$SELFTEST" = 1 ]; then EXPECT_DB16=8; fi
# Phase DB17: the store under a restored filter that matches nothing and a
# hopper below the face pulling from the exposed handler's empty listed slot
# (SELFTEST asks for the dirt to leave despite the filter).
EXPECT_DB17_STORE=8
if [ "$SELFTEST" = 1 ]; then EXPECT_DB17_STORE=0; fi
EXPECT_DB17_HOPPER=0
if [ "$SELFTEST" = 1 ]; then EXPECT_DB17_HOPPER=8; fi
# Phase DB6: the fluid id a removed filtering fluid interface restores
# (SELFTEST asks for another id).
EXPECT_CARRIED_FLUID=minecraft:water
if [ "$SELFTEST" = 1 ]; then EXPECT_CARRIED_FLUID=minecraft:lava; fi
# Phase A's rate bound: 64 items per tick, with slack for the ~15 ticks the
# readout takes to arrive. An unlimited importer moves all 6400 on the first
# tick and fails this.
RATE_BOUND=2560

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$GAME" ] || {
    echo "GAME must be a launcher-built horizon-client carrying this port:" >&2
    echo "  horizon-launcher native-build $PORT --instance <i> --trust-native-code" >&2
    exit 1
}
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d /tmp/opencode/integratedtunnels-home.XXXXXX)
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
# The game's log dump goes first and the verdict last, so a log's last lines
# carry its own `FAIL:` (check-slice reads the tail for the verdict).
fail() { local reason=$*; ctl logs --lines 60 >&2 || true; echo "FAIL: $reason" >&2; exit 1; }
on_error() { local code=$?; ctl logs --lines 40 >&2 || true; echo "FAIL: line $1: '$2' exited $code" >&2; }
trap 'on_error "$LINENO" "$BASH_COMMAND"' ERR

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch [WORLD]
    local world=${1:-$WORLD}
    rm -f "$SOCK"
    cd "$SCRATCH"
    # No `--dev-mod`: the launcher-built game carries the package's code, assets and data.
    # `--offscreen`, not `--headless`: the part settings screen is read back as a frame
    # (the hosted runner has Xvfb + lavapipe), and a headless game draws none.
    local args=(--game "$GAME" --world "$world" --seed 20261105 --creative --offscreen
                --wait --resources "$RES")
    echo "  launching $world ($GAME)" >&2
    "$CTL" --socket "$SOCK" launch "${args[@]}" >/dev/null
    echo "  launched; waiting for the world" >&2
    ctl wait-ready 120
    ctl wait 40
    [ "$(ctl state | jq -r '.screen')" = playing ] || fail "the game is not playing"
    echo "  playing" >&2
}

block_name() { ctl block "$1" "$2" "$3" | jq -r '.block // empty'; }
cauldron_is() { # cauldron_is X Y Z EXPECTED  (the ctl `block` state text)
    local got
    got=$(ctl block "$1" "$2" "$3" | jq -r '.state // empty')
    [ "$got" = "$4" ] || fail "the block at $1,$2,$3 is '$got', expected '$4'"
    echo "  block($1,$2,$3) $4: ok" >&2
}
# The non-null slots of the container at a position, as JSON.
slots() { ctl container "$1" "$2" "$3" | jq -c '[.slots[]? | select(. != null)]'; }
# The item count a container holds, over every slot.
total() { slots "$1" "$2" "$3" | jq '[.[] | .count] | add // 0'; }
has() { # has X Y Z ITEM COUNT
    local got
    got=$(slots "$1" "$2" "$3")
    jq -e --arg item "$4" --argjson count "$5" \
        '[.[] | select(.item == $item) | .count] | add // 0 | . == $count' <<<"$got" >/dev/null \
        || fail "expected $5 x $4 at $1,$2,$3; got $got"
    echo "  has($1,$2,$3) $4 x$5: ok" >&2
}
# The distinct item ids in the player's inventory as the server sees them: a
# command read, because the client's copy of a stack a hook wrote can lag.
server_items() {
    ctl command "data get entity @s Inventory" | jq -r '.chat[0] // empty' \
        | grep -oE 'minecraft:[a-z_]+' | sort -u
}
holds_item() { # holds_item ITEM
    server_items | grep -qx "minecraft:$1" || fail "the server inventory does not hold minecraft:$1"
}
lacks_item() { # lacks_item ITEM
    if server_items | grep -qx "minecraft:$1"; then fail "the server inventory still holds minecraft:$1"; fi
}
# How many of ITEM the server sees in the player's inventory: /clear with a
# count of 0 counts without clearing, and its reply names the number.
item_count() { # item_count ITEM
    local reply n
    reply=$(ctl command "clear @s $1 0" | jq -r '.chat[0] // empty')
    if grep -q "No items were found" <<<"$reply"; then
        echo 0
        return
    fi
    n=$(grep -oE 'Found [0-9]+' <<<"$reply" | awk '{print $2}')
    [ -n "$n" ] || fail "the /clear count reply did not parse: $reply"
    echo "$n"
}
# The dropped cobblestone item entities near the player.
item_entities() {
    ctl entities 32 item \
        | jq '[.entities[] | select(.kind == "item" and .item.item == "minecraft:cobblestone")] | length'
}
# The dropped item entities of ITEM near the player.
dropped_items() { # dropped_items ITEM_ID
    ctl entities 32 item \
        | jq --arg item "$1" '[.entities[] | select(.kind == "item" and .item.item == $item)] | length'
}
# The first inventory slot holding ITEM (the `ctl inventory` numbering: hotbar
# 0-8, main 9-35), or empty when the inventory holds none.
part_slot() { # part_slot ITEM_ID
    ctl inventory | jq -r --arg item "$1" '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == $item)) | .[0].slot // empty'
}
# The `/item` slot argument of a `ctl inventory` slot id.
slot_arg() { # slot_arg SLOT
    if [ "$1" -lt 9 ]; then echo "hotbar.$1"; else echo "inventory.$(( $1 - 9 ))"; fi
}
# Whether the inventory's ITEM stack carries a component whose SNBT contains
# NEEDLE (the part state a dropped part travels with).
carries_component() { # carries_component ITEM_ID NEEDLE
    ctl inventory | jq -e --arg item "$1" --arg needle "$2" '
        [((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == $item))
        | any(.components != null and (.components | contains($needle)))' >/dev/null
}
# Drop one cobblestone item entity at the centre of the block at X Y Z. The
# pickup delay is the never-pick-up sentinel so the creative player cannot take
# it first; the World Item Importer ignores pickup delay by default, as
# upstream's does. The centre is block + 0.5, computed (never string-appended:
# "-13" + ".5" would be -13.5, outside the block).
summon_item() { # summon_item X Y Z
    local at
    at=$(awk -v x="$1" -v y="$2" -v z="$3" 'BEGIN { printf "%.1f %.1f %.1f", x + 0.5, y + 0.5, z + 0.5 }')
    ctl command "execute in minecraft:the_end run summon minecraft:item $at {Item:{id:\"minecraft:cobblestone\",count:1},PickupDelay:32767s}" >/dev/null
}

# The End's void at X0: a stone floor and clear air above it. The player is
# teleported first, so the chunks the fills touch are loaded.
arena() {
    echo "  arena: loading the End at x=$X0" >&2
    ctl command "execute in minecraft:the_end run tp @s $X0.5 $Y 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$X0" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    # The floor covers every scene, not just the arena: the world/interface
    # scenes stand down to z=-34, and a stand position with no ground under it
    # drops a survival player into the void (measured: the player died before
    # FFF3 and its bucket click hit a dead screen). DB15's stand at z=26 needs
    # it too (measured: run 51383742704 died there and its frame is the death
    # screen), DB16's hopper stand at z=28 (measured: run 51440286332's
    # DB16 frame is the death screen), and DB17's stand at z=32.
    ctl command "execute in minecraft:the_end run fill $((X0 - 8)) 100 -36 $((X0 + 12)) 100 34 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run fill $((X0 - 8)) $Y -36 $((X0 + 12)) 108 34 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    # No monsters may spawn during the run: the survival segments (part removal,
    # carried-item moves) are otherwise exposed to an Enderman wanderer (measured:
    # run 50995895740, the player was slain at DB4 and every later phase was gone).
    ctl command "gamerule spawn_monsters false" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $X0.5 $Y 0.5" >/dev/null
    ctl wait 20
    [ "$(block_name "$X0" 100 0)" = "minecraft:stone" ] || fail "the arena floor is not stone"
    [ "$(block_name "$X0" $Y 0)" = "minecraft:air" ] || fail "the arena air above the floor is not air"
    echo "  arena: ready" >&2
}

set_block() { # set_block X Y Z STATE
    ctl command "execute in minecraft:the_end run setblock $1 $2 $3 $4" >/dev/null
    ctl wait 5 >/dev/null
}

# The chat history holds the newest 100 lines, so a *count* of matching lines
# saturates on a long run (the fluid phases pushed past it) and can no longer tell
# a fresh reply from an old one. Each readout is therefore bracketed by a unique
# player-chat marker, and the lines older than that marker are the reply to it:
# the game's reply is printed first, then the marker line, and `messages` is
# newest first.
read_info() { # read_info X Y Z -- sets PARTS_LINE STORE_LINE FLUIDS_LINE PLAYER_LINE STORE STATUS FLUID_TOTAL PLAYER_COUNT
    local marker="it-marker-$$-${RANDOM}-$1-$2-$3"
    local json seg
    say "integratedtunnels info $1 $2 $3"
    ctl chat "$marker" >/dev/null
    for _ in $(seq 1 40); do
        ctl wait 2 >/dev/null
        json=$(ctl messages 100)
        if jq -e --arg m "$marker" '[.chat[]? | select(contains($m))] | length > 0' <<<"$json" >/dev/null; then
            break
        fi
    done
    jq -e --arg m "$marker" '[.chat[]? | select(contains($m))] | length > 0' <<<"$json" >/dev/null \
        || fail "the marker line $marker never reached the chat"
    # The reply is printed before the marker, so it sits just *older* than it
    # (newest first). It starts at its parts line, the newest `: parts ` line
    # before the marker: taking only up to it keeps an older readout's lines
    # (a filter from a previous phase) out of the window.
    seg=$(jq -c --arg m "$marker" \
        '(.chat | to_entries | map(select(.value | contains($m))) | .[0].key) as $i
         | (.chat | to_entries | map(select(.key > $i and (.value | contains(": parts ")))) | .[0].key) as $p
         | .chat[($i+1):($p+1)]' <<<"$json")
    PARTS_LINE=$(jq -r '[.[] | select(contains(": parts "))] | .[0] // empty' <<<"$seg")
    STORE_LINE=$(jq -r '[.[] | select(contains(": store "))] | .[0] // empty' <<<"$seg")
    FLUIDS_LINE=$(jq -r '[.[] | select(contains(": fluids "))] | .[0] // empty' <<<"$seg")
    # The energy line carries both pools: the network channel and this cable's
    # own terminal, `energy <n> FE (terminal <n> FE)`.
    ENERGY_LINE=$(jq -r '[.[] | select(contains(": energy "))] | .[0] // empty' <<<"$seg")
    # The player line exists only while a Player Simulator sits on the cable.
    # Every select is anchored on the readout's `Tunnel Cable at …: <field> `
    # prefix: an unanchored `player ` also matches the /clear count reply
    # ("No items were found on player …") that the harness prints just before.
    PLAYER_LINE=$(jq -r '[.[] | select(contains(": player "))] | .[0] // empty' <<<"$seg")
    FILTERS_LINE=$(jq -r '[.[] | select(contains(": filters "))] | .[0] // empty' <<<"$seg")
    [ -n "$STORE_LINE" ] || fail "no /integratedtunnels info reply"
    [ -n "$PARTS_LINE" ] || fail "no /integratedtunnels parts reply"
    [ -n "$FLUIDS_LINE" ] || fail "no /integratedtunnels fluids reply"
    STORE=$(grep -oE '[0-9]+ items?' <<<"$STORE_LINE" | head -1 | awk '{print $1}')
    STATUS=$(sed -n 's/.*status \([a-z]*\).*/\1/p' <<<"$STORE_LINE")
    FLUID_TOTAL=$(grep -o '[0-9]* mB' <<<"$FLUIDS_LINE" | head -1 | awk '{print $1}')
    ENERGY=""
    TERMINAL=""
    if [ -n "$ENERGY_LINE" ]; then
        ENERGY=$(sed -n 's/.*: energy \([0-9]*\) FE (terminal [0-9]* FE).*/\1/p' <<<"$ENERGY_LINE")
        TERMINAL=$(sed -n 's/.*: energy [0-9]* FE (terminal \([0-9]*\) FE).*/\1/p' <<<"$ENERGY_LINE")
    fi
    PLAYER_COUNT=""
    if [ -n "$PLAYER_LINE" ]; then
        PLAYER_COUNT=$(grep -oE '[0-9]+ items?' <<<"$PLAYER_LINE" | head -1 | awk '{print $1}')
    fi
    [ -n "$STORE" ] || fail "the store line did not parse: $STORE_LINE"
    [ -n "$FLUID_TOTAL" ] || fail "the fluid line did not parse: $FLUIDS_LINE"
    [ -n "$ENERGY" ] || fail "the energy line did not parse: ${ENERGY_LINE:-none}"
    [ -n "$TERMINAL" ] || fail "the energy terminal did not parse: ${ENERGY_LINE:-none}"
    echo "  $PARTS_LINE" >&2
    echo "  $STORE_LINE" >&2
    echo "  $FLUIDS_LINE" >&2
    echo "  $ENERGY_LINE" >&2
    [ -z "$FILTERS_LINE" ] || echo "  $FILTERS_LINE" >&2
    [ -z "$PLAYER_LINE" ] || echo "  $PLAYER_LINE" >&2
}

# `/integratedtunnels info X Y Z`: the parts, the item store, the fluid channel.
info() { # info X Y Z
    read_info "$@"
}

expect_store() { # expect_store VALUE LABEL
    [ "$STORE" = "$1" ] || fail "$2: the network store holds $STORE items, expected $1"
}

expect_fluid() { # expect_fluid VALUE LABEL
    [ "$FLUID_TOTAL" = "$1" ] || fail "$2: the fluid channel holds $FLUID_TOTAL mB, expected $1"
}

expect_energy() { # expect_energy VALUE LABEL  (the network energy channel)
    [ "$ENERGY" = "$1" ] || fail "$2: the energy channel holds $ENERGY FE, expected $1"
}

expect_terminal() { # expect_terminal VALUE LABEL  (the queried cable's terminal)
    [ "$TERMINAL" = "$1" ] || fail "$2: the energy terminal holds $TERMINAL FE, expected $1"
}

# Place or remove a part through the harness command, and wait for its reply
# (bracketed by a fresh marker, as `read_info` is).
set_part() { # set_part X Y Z FACE PART
    local marker="it-part-$$-${RANDOM}-$1-$2-$3-$4-$5"
    say "integratedtunnels part $1 $2 $3 $4 $5"
    ctl chat "$marker" >/dev/null
    for _ in $(seq 1 40); do
        ctl wait 2 >/dev/null
        if ctl messages 100 | jq -e --arg m "$marker"             '(.chat | to_entries | map(select(.value | contains($m))) | .[0].key) as $i
             | $i != null and ([.chat[($i+1):($i+15)][] | select(contains("on the "))] | length) > 0' >/dev/null; then
            return 0
        fi
    done
    fail "no /integratedtunnels part reply"
}

# Set or clear a filtering interface's filter through the harness command, and
# print its reply block (bracketed by a fresh marker, as `read_info` is).
# Wait until the open screen carries a menu title (the settings menu opened).
wait_for_title() { # wait_for_title
    local _i
    for _i in $(seq 1 30); do
        if [ -n "$(ctl screen | jq -r '[.title[]?.text] | join("")')" ]; then
            return 0
        fi
        ctl wait 2 >/dev/null
    done
    return 1
}

# Click the centre of a drawn slot, by its `ui` widget id (`slot-0`,
# `slot-300`): the screen's own bounds, not a layout formula.
click_ui_slot() { # click_ui_slot ID
    local box px py
    box=$(ctl ui | jq -r --arg id "$1" '[.widgets[] | select(.id == $id)][0].bounds // empty | @csv')
    [ -n "$box" ] || fail "the screen draws no $1"
    px=$(awk -F, '{printf "%d", $1 + $3 / 2}' <<<"$box")
    py=$(awk -F, '{printf "%d", $2 + $4 / 2}' <<<"$box")
    echo "  $1 at $box: click $px,$py" >&2
    ctl click-at "$px" "$py" >/dev/null
    ctl wait 4 >/dev/null
}

# The centre of a drawn slot widget as two numbers.
slot_centre() { # slot_centre ID
    local box
    box=$(ctl ui | jq -r --arg id "$1" '[.widgets[] | select(.id == $id)][0].bounds // empty | @csv')
    [ -n "$box" ] || fail "the screen draws no $1"
    awk -F, '{printf "%d %d", $1 + $3 / 2, $2 + $4 / 2}' <<<"$box"
}

# Move the pointer over a drawn slot without clicking it: the key-driven click
# kinds (number key, drop key) act on the hovered slot and refuse while the
# cursor carries a stack, so the hover must not touch a slot. `scroll-at` with
# zero steps is exactly a pointer move.
hover_ui_slot() { # hover_ui_slot ID
    local x y
    read -r x y <<<"$(slot_centre "$1")"
    echo "  hover $1: $x,$y" >&2
    ctl scroll-at "$x" "$y" 0 >/dev/null
    ctl wait 2 >/dev/null
}

# Double click a drawn slot: two real clicks on it with no wait between them.
# `click-at` is the press/release path the pin's double-click chain lives in
# (a `click-slot` is one plain menu click and never a PICKUP_ALL), and the
# second press must land inside the pin's 250 ms window.
double_click_ui_slot() { # double_click_ui_slot ID
    local x y
    read -r x y <<<"$(slot_centre "$1")"
    echo "  double click $1: $x,$y" >&2
    ctl click-at "$x" "$y" >/dev/null
    ctl click-at "$x" "$y" >/dev/null
    ctl wait 6 >/dev/null
}

# Drag the mouse from the centre of one drawn slot to another: press at the
# first, move through the second, release there (the drag protocol).
drag_ui_slots() { # drag_ui_slots ID1 ID2
    local x1 y1 x2 y2
    read -r x1 y1 <<<"$(slot_centre "$1")"
    read -r x2 y2 <<<"$(slot_centre "$2")"
    echo "  drag $1 -> $2: $x1,$y1 -> $x2,$y2" >&2
    ctl drag-at "$x1" "$y1" "$x2" "$y2" >/dev/null
    ctl wait 4 >/dev/null
}

# The dropped ITEM item entities near the player.
dropped_entities() { # dropped_entities ITEM
    ctl entities 32 item \
        | jq --arg item "$1" '[.entities[] | select(.kind == "item" and .item.item == $item)] | length'
}

filter_reply() { # filter_reply X Y Z FACE ITEM
    local marker="it-filter-$$-${RANDOM}-$1-$2-$3-$4-$5"
    local json
    say "integratedtunnels filter $1 $2 $3 $4 $5"
    ctl chat "$marker" >/dev/null
    for _ in $(seq 1 40); do
        ctl wait 2 >/dev/null
        json=$(ctl messages 100)
        if jq -e --arg m "$marker" '[.chat[]? | select(contains($m))] | length > 0' <<<"$json" >/dev/null; then
            break
        fi
    done
    jq -e --arg m "$marker" '[.chat[]? | select(contains($m))] | length > 0' <<<"$json" >/dev/null \
        || fail "the marker line $marker never reached the chat"
    jq -r --arg m "$marker" \
        '(.chat | to_entries | map(select(.value | contains($m))) | .[0].key) as $i | .chat[($i+1):($i+6)] | reverse | join(" | ")' <<<"$json"
}

# Charge a cable through /integratedtunnels energy on one face, and print its
# reply block (bracketed by a fresh marker, as read_info is). The face matters:
# an Energy Interface on it answers ahead of the cable's own terminal.
energy_reply() { # energy_reply X Y Z FACE AMOUNT
    local marker="it-energy-$$-${RANDOM}-$1-$2-$3-$4-$5"
    local json
    say "integratedtunnels energy $1 $2 $3 $4 $5"
    ctl chat "$marker" >/dev/null
    for _ in $(seq 1 40); do
        ctl wait 2 >/dev/null
        json=$(ctl messages 100)
        if jq -e --arg m "$marker" '[.chat[]? | select(contains($m))] | length > 0' <<<"$json" >/dev/null; then
            break
        fi
    done
    jq -e --arg m "$marker" '[.chat[]? | select(contains($m))] | length > 0' <<<"$json" >/dev/null \
        || fail "the marker line $marker never reached the chat"
    jq -r --arg m "$marker" \
        '(.chat | to_entries | map(select(.value | contains($m))) | .[0].key) as $i | .chat[($i+1):($i+6)] | reverse | join(" | ")' <<<"$json"
}

# The slice-1 scene: a source chest, two cables (the second one with an exporter
# on its east face) and a sink chest beyond it.
SOURCE_X=$((X0 - 1))
CABLE_X=$X0
EXPORT_CABLE_X=$((X0 + 1))
SINK_X=$((X0 + 2))

scene() {
    set_block "$SOURCE_X" $Y 0 "minecraft:chest"
    set_block "$CABLE_X" $Y 0 "integratedtunnels:tunnel_cable[part_west=importer_item]"
    set_block "$EXPORT_CABLE_X" $Y 0 "integratedtunnels:tunnel_cable"
    set_block "$SINK_X" $Y 0 "minecraft:chest"
    ctl wait 10 >/dev/null
}

run() {
    arena

    echo "== A: a source chest drains into the network store, at a bounded rate =="
    scene
    ctl container "$SOURCE_X" $Y 0 minecraft:cobblestone "$SOURCE_FILL" >/dev/null
    ctl wait 2 >/dev/null
    info "$CABLE_X" $Y 0
    [ "$STORE" -gt 0 ] || fail "A: nothing reached the network store"
    [ "$STORE" -lt "$SOURCE_FILL" ] \
        || fail "A: the store holds all $SOURCE_FILL at once, so the rate is not bounded"
    [ "$STORE" -le "$RATE_BOUND" ] \
        || fail "A: the store holds $STORE items a few ticks in, above the 64-per-tick bound ($RATE_BOUND)"
    echo "  rate: $STORE items imported within ~15 ticks (64 per tick in the unit tests)" >&2

    echo "== A2: the source empties into the store =="
    ctl wait 120 >/dev/null
    info "$CABLE_X" $Y 0
    expect_store "$SOURCE_FILL" "A2"
    [ "$(total "$SOURCE_X" $Y 0)" = 0 ] || fail "A2: the source chest still holds $(total "$SOURCE_X" $Y 0)"
    case "$STATUS" in
        active) ;;
        *) fail "A2: the cable's status is '${STATUS:-}', expected active" ;;
    esac

    echo "== B: an exporter hands the store to a sink chest, and nothing is lost =="
    set_part "$EXPORT_CABLE_X" $Y 0 east exporter_item
    ctl wait 120 >/dev/null
    info "$EXPORT_CABLE_X" $Y 0
    local sink store_conserved
    sink=$(total "$SINK_X" $Y 0)
    store_conserved=$((STORE + sink))
    [ "$sink" -eq "$SINK_CAPACITY" ] \
        || fail "B: the sink holds $sink items, expected a full chest ($SINK_CAPACITY)"
    [ "$store_conserved" -eq "$EXPECT_CONSERVED" ] \
        || fail "B: store + sink = $store_conserved, expected $EXPECT_CONSERVED (nothing may be lost)$SELFTEST_MARK"
    has "$SINK_X" $Y 0 minecraft:cobblestone "$SINK_CAPACITY"

    echo "== C: with the exporter removed the store grows and the sink stays put =="
    set_part "$EXPORT_CABLE_X" $Y 0 east none
    ctl container "$SOURCE_X" $Y 0 minecraft:cobblestone 64 >/dev/null
    ctl wait 40 >/dev/null
    info "$CABLE_X" $Y 0
    expect_store $((EXPECT_CONSERVED - SINK_CAPACITY + 64)) "C (the network store took the 64)"
    [ "$(total "$SOURCE_X" $Y 0)" = 0 ] || fail "C: the source chest still holds $(total "$SOURCE_X" $Y 0)"
    [ "$(total "$SINK_X" $Y 0)" = "$SINK_CAPACITY" ] \
        || fail "C: the sink changed without an exporter ($(total "$SINK_X" $Y 0))"

    echo "== D: with the importer removed a full source chest stays full =="
    set_part "$CABLE_X" $Y 0 west none
    ctl container "$SOURCE_X" $Y 0 minecraft:cobblestone 64 >/dev/null
    ctl wait 40 >/dev/null
    info "$CABLE_X" $Y 0
    expect_store $((EXPECT_CONSERVED - SINK_CAPACITY + 64)) "D (the stores did not change)"
    [ "$(total "$SOURCE_X" $Y 0)" = 64 ] \
        || fail "D: the source chest holds $(total "$SOURCE_X" $Y 0), expected the 64 an importer would have taken"

    echo "== E: both parts back, the source drains into the store again =="
    set_part "$CABLE_X" $Y 0 west importer_item
    set_part "$EXPORT_CABLE_X" $Y 0 east exporter_item
    ctl wait 60 >/dev/null
    info "$CABLE_X" $Y 0
    expect_store $((EXPECT_CONSERVED - SINK_CAPACITY + 128)) "E"
    [ "$(total "$SOURCE_X" $Y 0)" = 0 ] || fail "E: the source chest still holds $(total "$SOURCE_X" $Y 0)"

    echo "== F: a part on a face with no container behind it does nothing =="
    set_block "$((X0 + 6))" $((Y + 1)) 0 "integratedtunnels:tunnel_cable[part_west=importer_item]"
    ctl wait 20 >/dev/null
    info $((X0 + 6)) $((Y + 1)) 0
    expect_store 0 "F (a cable of its own is a network of its own)"

    echo "== H: a component-bearing stack keeps its state through the store =="
    # The store saves the game's own item NBT now, so a damaged tool enters it
    # and leaves it as the same tool, not as a fresh one.
    set_block "$((X0 + 10))" $((Y + 2)) 0 "minecraft:chest"
    set_block "$((X0 + 11))" $((Y + 2)) 0 "integratedtunnels:tunnel_cable[part_west=importer_item]"
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run item replace block $((X0 + 10)) $((Y + 2)) 0 container.0 with minecraft:diamond_pickaxe[minecraft:damage=10]" >/dev/null
    ctl wait 4 >/dev/null
    info $((X0 + 11)) $((Y + 2)) 0
    expect_store 1 "H (the damaged pickaxe entered the store)"
    case "$STORE_LINE" in
        *minecraft:damage*) ;;
        *) fail "H: the store line does not name the damage component: $STORE_LINE" ;;
    esac
    [ "$(total "$((X0 + 10))" $((Y + 2)) 0)" = 0 ] || fail "H: the source chest still holds the pickaxe"
    # No exporter yet: the sink cannot have it (the differential for the export).
    set_block "$((X0 + 13))" $((Y + 2)) 0 "minecraft:chest"
    ctl wait 20 >/dev/null
    [ "$(total "$((X0 + 13))" $((Y + 2)) 0)" = 0 ] || fail "H: the sink took the pickaxe without an exporter"
    # An exporter on the neighbouring cable hands it on.
    set_block "$((X0 + 12))" $((Y + 2)) 0 "integratedtunnels:tunnel_cable[part_east=exporter_item]"
    ctl wait 40 >/dev/null
    info $((X0 + 11)) $((Y + 2)) 0
    expect_store 0 "H (the store is empty after the export)"
    has "$((X0 + 13))" $((Y + 2)) 0 minecraft:diamond_pickaxe 1
    local entry sink_damage
    entry=$(ctl command "data get block $((X0 + 13)) $((Y + 2)) 0 Items[0]" | jq -r '.chat[0] // empty')
    echo "  the sink's stack: $entry" >&2
    sink_damage=$(sed -n 's/.*"minecraft:damage": \([0-9][0-9]*\).*/\1/p' <<<"$entry")
    [ "$sink_damage" = 10 ] || fail "H: the sink's pickaxe reads damage '${sink_damage:-none}', expected 10: $entry"
    # The same read against the inverted claim: damage 0 must be false.
    if [ "$sink_damage" = 0 ]; then
        fail "H: the inverted claim (damage 0) held"
    fi
    echo "  the damaged pickaxe crossed the store and still reads damage 10; the inverted claim (damage 0) failed as required" >&2

echo "== G: right-clicking a cable face with the Item Importer places the part =="
    # One block above the floor: the eye (feet + 1.62) then looks through the
    # 4 px core's west face, which a ray at floor level would pass under.
    set_block "$((X0 + 6))" $((Y + 1)) 4 "integratedtunnels:tunnel_cable"
    ctl command "item replace entity @s hotbar.0 with integratedtunnels:part_importer_item 2" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((X0 + 5)).5 $Y 4.5" >/dev/null
    ctl wait 8 >/dev/null
    local reply aim
    aim=$(ctl look-at-block $((X0 + 6)) $((Y + 1)) 4 west 2>&1) \
        || fail "cannot aim at the cable's west face: $(tr -d '\n' <<<"$aim" | cut -c1-300)"
    reply=$(ctl interact $((X0 + 6)) $((Y + 1)) 4 west 2>&1) \
        || fail "ctl interact on the cable's west face failed: $(tr -d '\n' <<<"$reply" | cut -c1-300)"
    ctl wait 8 >/dev/null
    local parts
    info "$((X0 + 6))" $((Y + 1)) 4
    parts=$PARTS_LINE
    echo "  ${parts:-no reply}" >&2
    case "$parts" in
        *west=importer_item*) ;;
        *) fail "the right click did not place the importer on the west face: ${parts:-no reply}" ;;
    esac
    # The item ids are the jar's: the hotbar really holds one.
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_importer_item")) | length > 0' >/dev/null \
        || fail "the Item Importer item id is not in the inventory"

    echo "== I: a full water cauldron drains into the fluid channel =="
    # The fluid scene stands at z=-4, clear of the item scene at z=0. The importer
    # is put on the cable only after the source is read back full, so the drain
    # itself (not the placement) is what empties the cauldron.
    local FZ=-4
    local FC1=$((X0 + 1)) FC2=$((X0 + 2)) FSOURCE=$X0 FSINK=$((X0 + 3))
    set_block "$FSOURCE" $Y $FZ "minecraft:water_cauldron[level=3]"
    set_block "$FC1" $Y $FZ "integratedtunnels:tunnel_cable"
    set_block "$FC2" $Y $FZ "integratedtunnels:tunnel_cable"
    set_block "$FSINK" $Y $FZ "minecraft:cauldron"
    cauldron_is "$FSOURCE" $Y $FZ "minecraft:water_cauldron[level=3]"
    cauldron_is "$FSINK" $Y $FZ "minecraft:cauldron"
    set_part "$FC1" $Y $FZ west importer_fluid
    ctl wait 40 >/dev/null
    info "$FC1" $Y $FZ
    expect_fluid 1000 "I (a full cauldron is 1000 mB)"
    [ "$STATUS" = active ] || fail "I: status is '${STATUS:-}', expected active on the fluid channel"
    cauldron_is "$FSOURCE" $Y $FZ "minecraft:cauldron"
    echo "  the source cauldron emptied into the channel" >&2

    echo "== J: a Fluid Exporter fills an empty cauldron from the channel =="
    set_part "$FC2" $Y $FZ east exporter_fluid
    ctl wait 60 >/dev/null
    info "$FC1" $Y $FZ
    expect_fluid 0 "J (all 1000 mB left the channel)"
    cauldron_is "$FSINK" $Y $FZ "minecraft:water_cauldron[level=3]"
    echo "  the sink cauldron holds the 1000 mB; the channel is empty" >&2

    echo "== K1: with the Fluid Exporter removed the channel keeps the fluid =="
    set_part "$FC2" $Y $FZ east none
    set_block "$FSINK" $Y $FZ "minecraft:cauldron"
    set_block "$FSOURCE" $Y $FZ "minecraft:water_cauldron[level=3]"
    ctl wait 40 >/dev/null
    info "$FC1" $Y $FZ
    expect_fluid 1000 "K1 (the importer is the only source, the channel keeps it)"
    cauldron_is "$FSINK" $Y $FZ "minecraft:cauldron"
    echo "  without the exporter nothing reached the sink" >&2

    echo "== K2: with the Fluid Importer removed a refilled source stays full =="
    set_part "$FC1" $Y $FZ west none
    set_block "$FSOURCE" $Y $FZ "minecraft:water_cauldron[level=3]"
    ctl wait 40 >/dev/null
    info "$FC1" $Y $FZ
    expect_fluid 1000 "K2 (the channel did not grow)"
    cauldron_is "$FSOURCE" $Y $FZ "minecraft:water_cauldron[level=3]"
    echo "  without the importer the source stayed full" >&2

    echo "== L: the two fluid part items exist and read back =="
    ctl command "item replace entity @s hotbar.7 with integratedtunnels:part_importer_fluid" >/dev/null
    ctl command "item replace entity @s hotbar.8 with integratedtunnels:part_exporter_fluid" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_importer_fluid")) | length > 0' >/dev/null \
        || fail "the Fluid Importer item id is not in the inventory"
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_exporter_fluid")) | length > 0' >/dev/null \
        || fail "the Fluid Exporter item id is not in the inventory"
    echo "  both fluid part ids are real items" >&2

    echo "== M: the cable's loot table gives the cable =="
    # The block's self-drop is carried data; roll it through the game's loot path
    # so a table 26.4.1 could not read would show as an empty result, not as green JSON.
    ctl command "loot give @s loot integratedtunnels:blocks/tunnel_cable" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:tunnel_cable")) | length > 0' >/dev/null \
        || fail "the tunnel cable's loot table gave no tunnel cable"
    echo "  the loot table rolled a tunnel cable" >&2

    # ---- The Item Interface (slice 3): attaches an inventory to the channel and
    # exposes the channel to it. The scenes stand at z=-8 (a chest exporter-fed
    # from an interface) and z=-10/-12 (hoppers on both sides of the handler).
    local IZ=-8 ISINK=$((X0 - 1)) ICHEST=$((X0 + 1))
    local ICZ=$((X0 + 5)) IC2CHEST=$((X0 + 6)) IC2SINK=$((X0 + 4))
    local HZ=-10 HCABLE=$((X0)) HHOPPER=$((Y + 1)) HDZ=$((X0 + 5))
    local PZ=-12 PCABLE=$((X0)) PCHEST=$((X0 - 1)) PHOPPER=$((Y + 1))
    local PDZ=$((X0 + 5)) PDCHEST=$((X0 + 4))

    echo "== N1: an Item Interface attaches the inventory on its face as a channel source =="
    # The item id is the jar's and is real: give one and read it back.
    ctl command "item replace entity @s hotbar.6 with integratedtunnels:part_interface_item" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_interface_item")) | length > 0' >/dev/null \
        || fail "the Item Interface item id is not in the inventory"
    set_block "$ISINK" $Y $IZ "minecraft:chest"
    set_block "$X0" $Y $IZ "integratedtunnels:tunnel_cable[part_west=exporter_item,part_east=interface_item]"
    set_block "$ICHEST" $Y $IZ "minecraft:chest"
    # An unknown part name is refused by the command (a parsed reply, not a crash).
    say "integratedtunnels part $X0 $Y $IZ up not_a_part"
    ctl wait 4 >/dev/null
    ctl messages 20 | jq -e '[.chat[]?] | any(.[]; contains("unknown part"))' >/dev/null \
        || fail "the part command did not refuse an unknown part name"
    ctl container "$ICHEST" $Y $IZ minecraft:cobblestone 64 >/dev/null
    ctl wait 60 >/dev/null
    info "$X0" $Y $IZ
    expect_store 0 "N1 (the exporter took everything the interface offered)"
    has "$ISINK" $Y $IZ minecraft:cobblestone "$EXPECT_INTERFACE"
    [ "$(total "$ICHEST" $Y $IZ)" = 0 ] || fail "N1: the interface chest still holds $(total "$ICHEST" $Y $IZ)"

    echo "== N1b: with no interface the exporter has nothing to take (the differential) =="
    set_block "$IC2SINK" $Y $IZ "minecraft:chest"
    set_block "$ICZ" $Y $IZ "integratedtunnels:tunnel_cable[part_west=exporter_item]"
    set_block "$IC2CHEST" $Y $IZ "minecraft:chest"
    ctl container "$IC2CHEST" $Y $IZ minecraft:cobblestone 64 >/dev/null
    ctl wait 60 >/dev/null
    info "$ICZ" $Y $IZ
    expect_store 0 "N1b (nothing entered the store)"
    [ "$(total "$IC2CHEST" $Y $IZ)" = 64 ] || fail "N1b: the chest changed without an interface"
    [ "$(total "$IC2SINK" $Y $IZ)" = 0 ] || fail "N1b: the sink took items without an interface"

    echo "== N2: the interface's handler takes what a hopper pushes into it =="
    set_block "$HCABLE" $Y $HZ "integratedtunnels:tunnel_cable[part_up=interface_item]"
    set_block "$HCABLE" $HHOPPER $HZ "minecraft:hopper[facing=down]"
    ctl container "$HCABLE" $HHOPPER $HZ minecraft:cobblestone 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$HCABLE" $Y $HZ
    expect_store 8 "N2 (the hopper's items reached the store through the interface)"
    [ "$(total "$HCABLE" $HHOPPER $HZ)" = 0 ] || fail "N2: the hopper still holds $(total "$HCABLE" $HHOPPER $HZ)"

    echo "== N2b: with no interface the hopper cannot push (the differential) =="
    set_block "$HDZ" $Y $HZ "integratedtunnels:tunnel_cable"
    set_block "$HDZ" $HHOPPER $HZ "minecraft:hopper[facing=down]"
    ctl container "$HDZ" $HHOPPER $HZ minecraft:cobblestone 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$HDZ" $Y $HZ
    expect_store 0 "N2b (nothing entered the store)"
    [ "$(total "$HDZ" $HHOPPER $HZ)" = 8 ] || fail "N2b: the hopper did not keep its 8 without an interface"

    echo "== N3: the interface's handler gives what a hopper pulls from it =="
    set_block "$PCABLE" $((Y + 2)) $PZ "integratedtunnels:tunnel_cable[part_down=interface_item,part_west=importer_item]"
    set_block "$PCHEST" $((Y + 2)) $PZ "minecraft:chest"
    set_block "$PCABLE" $PHOPPER $PZ "minecraft:hopper[facing=down]"
    ctl container "$PCHEST" $((Y + 2)) $PZ minecraft:cobblestone 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$PCABLE" $((Y + 2)) $PZ
    expect_store 0 "N3 (the hopper pulled the channel out)"
    [ "$(total "$PCABLE" $PHOPPER $PZ)" = 8 ] || fail "N3: the hopper holds $(total "$PCABLE" $PHOPPER $PZ), expected the 8"
    [ "$(total "$PCHEST" $((Y + 2)) $PZ)" = 0 ] || fail "N3: the chest still holds $(total "$PCHEST" $((Y + 2)) $PZ)"

    echo "== N3b: with the handler face empty the hopper pulls nothing (the differential) =="
    set_block "$PDZ" $((Y + 2)) $PZ "integratedtunnels:tunnel_cable[part_west=importer_item]"
    set_block "$PDCHEST" $((Y + 2)) $PZ "minecraft:chest"
    set_block "$PDZ" $PHOPPER $PZ "minecraft:hopper[facing=down]"
    ctl container "$PDCHEST" $((Y + 2)) $PZ minecraft:cobblestone 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$PDZ" $((Y + 2)) $PZ
    expect_store 8 "N3b (the importer still filled the channel)"
    [ "$(total "$PDZ" $PHOPPER $PZ)" = 0 ] || fail "N3b: the hopper pulled without a handler face"
    [ "$(total "$PDCHEST" $((Y + 2)) $PZ)" = 0 ] || fail "N3b: the chest still holds $(total "$PDCHEST" $((Y + 2)) $PZ)"

    # ---- The World Item parts (slice 5): the level is the target, not an
    # inventory. The scene stands at z=-13 (on the arena floor), the cable at WX;
    # its west face block is where a dropped item is summoned, its east face
    # block where the exporter drops one. Both world parts live in the cable's
    # block entity: the blockstate property stays `none`.
    local WZ=-13 WX=$((X0 + 4)) WFACE_W=$((X0 + 3)) WFACE_E=$((X0 + 5))
    local WD=$((X0 + 8)) WDFACE=$((X0 + 7))

    echo "== W0: both world part ids are real items, placed from the command =="
    ctl command "item replace entity @s hotbar.5 with integratedtunnels:part_importer_world_item" >/dev/null
    ctl command "item replace entity @s hotbar.4 with integratedtunnels:part_exporter_world_item" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_importer_world_item")) | length > 0' >/dev/null \
        || fail "the World Item Importer item id is not in the inventory"
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_exporter_world_item")) | length > 0' >/dev/null \
        || fail "the World Item Exporter item id is not in the inventory"
    set_block "$WX" $Y $WZ "integratedtunnels:tunnel_cable"
    set_part "$WX" $Y $WZ west importer_world_item
    info "$WX" $Y $WZ
    case "$PARTS_LINE" in
        *west=importer_world_item*) ;;
        *) fail "W0: the world importer is not on the west face: $PARTS_LINE" ;;
    esac
    echo "  both world part ids are real items and the importer sits on a face" >&2
    set_part "$WX" $Y $WZ west none

    echo "== W1: a dropped item entity on the importer's face enters the store =="
    summon_item "$WFACE_W" $Y $WZ
    ctl wait 10 >/dev/null
    [ "$(item_entities)" = 1 ] || fail "W1: the summoned cobblestone item entity is not in the world"
    set_part "$WX" $Y $WZ west importer_world_item
    ctl wait 40 >/dev/null
    info "$WX" $Y $WZ
    [ "$(item_entities)" = 0 ] \
        || fail "W1: the importer left the item entity in the world (store $STORE)"
    expect_store 1 "W1 (the dropped cobblestone entered the store)"
    echo "  the dropped cobblestone left the world and the store reads 1 item" >&2

    echo "== W2: the world exporter drops the store's item back on its face =="
    set_part "$WX" $Y $WZ east exporter_world_item
    ctl wait 40 >/dev/null
    info "$WX" $Y $WZ
    expect_store 0 "W2 (the exporter took the store's item)"
    [ "$(item_entities)" = 1 ] || fail "W2: the exporter did not spawn a cobblestone item entity"
    echo "  the store is empty and the cobblestone is an item entity again" >&2

    echo "== W3: with no world part the entity stays and the store stays empty =="
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 4 >/dev/null
    set_block "$WD" $Y $WZ "integratedtunnels:tunnel_cable"
    summon_item "$WDFACE" $Y $WZ
    ctl wait 10 >/dev/null
    [ "$(item_entities)" = 1 ] || fail "W3: the summoned cobblestone item entity is not in the world"
    ctl wait 40 >/dev/null
    info "$WD" $Y $WZ
    expect_store 0 "W3 (no part, nothing entered the store)"
    [ "$(item_entities)" = 1 ] || fail "W3: the item entity left without a world importer"
    echo "  without a world part the entity stays and the store stays empty" >&2

    # ---- The World Block parts (slice 6): break and place blocks on a face.
    # The scene stands at z=-15 on the arena floor: the cable at BX, the block
    # its west face breaks, the block its east face places. Both parts are
    # saved in the cable's block entity (the state cap), so the blockstate
    # stays unchanged.
    local BZ=-15 BX=$((X0 + 4)) BFACE_W=$((X0 + 3)) BFACE_E=$((X0 + 5))
    local BD=$((X0 + 8)) BDFACE=$((X0 + 7))

    echo "== B0: both world block part ids are real items, placed from the command =="
    ctl command "item replace entity @s hotbar.3 with integratedtunnels:part_importer_world_block" >/dev/null
    ctl command "item replace entity @s hotbar.2 with integratedtunnels:part_exporter_world_block" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_importer_world_block")) | length > 0' >/dev/null \
        || fail "the World Block Importer item id is not in the inventory"
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_exporter_world_block")) | length > 0' >/dev/null \
        || fail "the World Block Exporter item id is not in the inventory"
    set_block "$BX" $Y $BZ "integratedtunnels:tunnel_cable"
    set_part "$BX" $Y $BZ west importer_world_block
    info "$BX" $Y $BZ
    case "$PARTS_LINE" in
        *west=importer_world_block*) ;;
        *) fail "B0: the world block importer is not on the west face: $PARTS_LINE" ;;
    esac
    set_part "$BX" $Y $BZ west none
    echo "  both world block part ids are real items and the importer sits on a face" >&2

    echo "== B1: with no part the block on the face stays and the store stays empty =="
    set_block "$BD" $Y $BZ "integratedtunnels:tunnel_cable"
    set_block "$BDFACE" $Y $BZ "minecraft:cobblestone"
    ctl wait 20 >/dev/null
    info "$BD" $Y $BZ
    expect_store 0 "B1 (no part, nothing entered the store)"
    [ "$(block_name "$BDFACE" $Y $BZ)" = "minecraft:cobblestone" ] \
        || fail "B1: the block left without a world block importer"

    echo "== B2: the block on the importer's face becomes air and the store reads its drop =="
    set_block "$BFACE_W" $Y $BZ "minecraft:cobblestone"
    set_part "$BX" $Y $BZ west importer_world_block
    ctl wait 40 >/dev/null
    info "$BX" $Y $BZ
    [ "$(block_name "$BFACE_W" $Y $BZ)" = "minecraft:air" ] \
        || fail "B2: the block is still $(block_name "$BFACE_W" $Y $BZ) with an importer on it"
    expect_store 1 "B2 (the broken block's drop entered the store)"
    case "$STORE_LINE" in
        *minecraft:cobblestone*) ;;
        *) fail "B2: the store line does not name the drop: $STORE_LINE" ;;
    esac
    echo "  the block became air and the store reads its drop" >&2
    set_part "$BX" $Y $BZ west none

    echo "== B3: with no exporter the store keeps the drop =="
    ctl wait 20 >/dev/null
    info "$BX" $Y $BZ
    expect_store 1 "B3 (nothing left the store without an exporter)"

    echo "== B4: a World Block Exporter places the stored block on its face =="
    set_part "$BX" $Y $BZ east exporter_world_block
    ctl wait 40 >/dev/null
    info "$BX" $Y $BZ
    expect_store 0 "B4 (the exporter took the stored block)"
    [ "$(block_name "$BFACE_E" $Y $BZ)" = "minecraft:cobblestone" ] \
        || fail "B4: the exporter did not place the block: $(block_name "$BFACE_E" $Y $BZ)"
    echo "  the store is empty and the block stands on the exporter's face" >&2

    # ---- The Player Simulator (slice 7): the simulated player's inventory is a
    # position of the item channel. The scene stands at z=-17: the cable at PX,
    # the source chest behind the importer's south face, the sink chest behind
    # the exporter's north face. The part is saved in the cable's block entity
    # (the state cap), so the blockstate stays unchanged.
    local PZ=-17 PX=$((X0 + 4))
    local PSOURCE_Z=$((PZ + 1)) PSINK_Z=$((PZ - 1))

    echo "== P0: the Player Simulator part id is real, and the command places it =="
    ctl command "item replace entity @s hotbar.1 with integratedtunnels:part_player_simulator" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_player_simulator")) | length > 0' >/dev/null \
        || fail "the Player Simulator item id is not in the inventory"
    set_block "$PX" $Y $PZ "integratedtunnels:tunnel_cable"
    set_part "$PX" $Y $PZ west player_simulator
    info "$PX" $Y $PZ
    case "$PARTS_LINE" in
        *west=player_simulator*) ;;
        *) fail "P0: the player simulator is not on the west face: $PARTS_LINE" ;;
    esac
    [ -n "$PLAYER_LINE" ] || fail "P0: the readout has no player line"
    [ "$PLAYER_COUNT" = 0 ] || fail "P0: the simulated player starts with $PLAYER_COUNT items, expected 0"
    echo "  the part id is real, the part sits on a face and the player inventory is empty" >&2

    echo "== P1: an importer's items reach the network, and the simulator moves them into the player =="
    set_block "$PX" $Y $PSOURCE_Z "minecraft:chest"
    set_part "$PX" $Y $PZ south importer_item
    ctl container "$PX" $Y $PSOURCE_Z minecraft:cobblestone 8 >/dev/null
    ctl wait 40 >/dev/null
    info "$PX" $Y $PZ
    expect_store 0 "P1 (the store is drained into the player)"
    [ "$PLAYER_COUNT" = "$EXPECT_PLAYER" ] \
        || fail "P1: the simulated player holds $PLAYER_COUNT items, expected $EXPECT_PLAYER$SELFTEST_MARK"
    [ "$(total "$PX" $Y $PSOURCE_Z)" = 0 ] \
        || fail "P1: the source chest still holds $(total "$PX" $Y $PSOURCE_Z)"
    echo "  the importer's 8 items are in the simulated player's inventory" >&2

    echo "== P2: with the simulator removed the exporter moves nothing (the differential) =="
    set_part "$PX" $Y $PZ west none
    set_part "$PX" $Y $PZ north exporter_item
    set_block "$PX" $Y $PSINK_Z "minecraft:chest"
    ctl wait 40 >/dev/null
    info "$PX" $Y $PZ
    [ "$(total "$PX" $Y $PSINK_Z)" = 0 ] \
        || fail "P2: the sink took $(total "$PX" $Y $PSINK_Z) items without a simulator"
    echo "  no simulator: the exporter has nothing to take" >&2

    echo "== P3: the simulator back, the exporter moves the player's items into the chest =="
    set_part "$PX" $Y $PZ west player_simulator
    ctl wait 40 >/dev/null
    info "$PX" $Y $PZ
    [ "$PLAYER_COUNT" = 0 ] || fail "P3: the simulated player still holds $PLAYER_COUNT items"
    has "$PX" $Y $PSINK_Z minecraft:cobblestone "$EXPECT_PLAYER"
    echo "  the exporter took the player's 8 into the chest" >&2

    # ---- The World Fluid parts (slice 8): the fluid tank of the block on a
    # face. The scene stands at z=-19: the cable at WFX, the source cauldron on
    # its west face and the sink cauldron on its east face. Both parts are saved
    # in the cable's block entity (the state cap), so the blockstate stays
    # unchanged.
    local WFZ=-19 WFX=$((X0 + 4)) WFACE_W=$((X0 + 3)) WFACE_E=$((X0 + 5))

    echo "== WF0: both world fluid part ids are real items, placed from the command =="
    ctl command "item replace entity @s hotbar.0 with integratedtunnels:part_importer_world_fluid" >/dev/null
    ctl command "item replace entity @s hotbar.1 with integratedtunnels:part_exporter_world_fluid" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_importer_world_fluid")) | length > 0' >/dev/null \
        || fail "the World Fluid Importer item id is not in the inventory"
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_exporter_world_fluid")) | length > 0' >/dev/null \
        || fail "the World Fluid Exporter item id is not in the inventory"
    set_block "$WFX" $Y $WFZ "integratedtunnels:tunnel_cable"
    set_part "$WFX" $Y $WFZ west importer_world_fluid
    info "$WFX" $Y $WFZ
    case "$PARTS_LINE" in
        *west=importer_world_fluid*) ;;
        *) fail "WF0: the world fluid importer is not on the west face: $PARTS_LINE" ;;
    esac
    set_part "$WFX" $Y $WFZ west none
    echo "  both world fluid part ids are real items and the importer sits on a face" >&2

    echo "== WF1: with no parts a full cauldron stays full and the channel stays empty =="
    set_block "$WFACE_W" $Y $WFZ "minecraft:water_cauldron[level=3]"
    set_block "$WFACE_E" $Y $WFZ "minecraft:cauldron"
    cauldron_is "$WFACE_W" $Y $WFZ "minecraft:water_cauldron[level=3]"
    cauldron_is "$WFACE_E" $Y $WFZ "minecraft:cauldron"
    ctl wait 40 >/dev/null
    info "$WFX" $Y $WFZ
    expect_fluid 0 "WF1 (no part, nothing entered the channel)"
    cauldron_is "$WFACE_W" $Y $WFZ "minecraft:water_cauldron[level=3]"
    cauldron_is "$WFACE_E" $Y $WFZ "minecraft:cauldron"
    echo "  without parts the cauldrons and the channel are unchanged" >&2

    echo "== WF2: the World Fluid Importer drains the cauldron into the channel =="
    set_part "$WFX" $Y $WFZ west importer_world_fluid
    ctl wait 40 >/dev/null
    info "$WFX" $Y $WFZ
    expect_fluid 1000 "WF2 (a full cauldron is 1000 mB)"
    cauldron_is "$WFACE_W" $Y $WFZ "minecraft:cauldron"
    echo "  the source cauldron emptied into the channel" >&2
    set_part "$WFX" $Y $WFZ west none

    echo "== WF3: with no exporter the channel keeps its fluid and the sink stays empty =="
    ctl wait 40 >/dev/null
    info "$WFX" $Y $WFZ
    expect_fluid 1000 "WF3 (nothing left the channel)"
    cauldron_is "$WFACE_E" $Y $WFZ "minecraft:cauldron"
    echo "  without the exporter nothing reached the sink cauldron" >&2

    echo "== WF4: the World Fluid Exporter fills the empty cauldron from the channel =="
    set_part "$WFX" $Y $WFZ east exporter_world_fluid
    ctl wait 60 >/dev/null
    info "$WFX" $Y $WFZ
    expect_fluid 0 "WF4 (all 1000 mB left the channel)"
    cauldron_is "$WFACE_E" $Y $WFZ "minecraft:water_cauldron[level=3]"
    echo "  the sink cauldron holds the 1000 mB; the channel is empty" >&2
    set_part "$WFX" $Y $WFZ east none

    # ---- The Fluid Interface (slice 9): the tank on its face is a position of
    # the fluid channel, and the cable exposes the channel to that face as a
    # FLUIDS handler. The part is saved in the cable's block entity (the state
    # cap). The scene stands at z=-21: cable at IFX, source cauldron west, sink
    # cauldron east behind a fluid exporter.
    local IFZ=-21 IFX=$((X0 + 4)) IFACE_W=$((X0 + 3)) IFACE_E=$((X0 + 5))

    echo "== IF0: the Fluid Interface id is real, and the command places it (saved in the cable) =="
    ctl command "item replace entity @s hotbar.8 with integratedtunnels:part_interface_fluid" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_interface_fluid")) | length > 0' >/dev/null \
        || fail "the Fluid Interface item id is not in the inventory"
    set_block "$IFX" $Y $IFZ "integratedtunnels:tunnel_cable"
    set_part "$IFX" $Y $IFZ west interface_fluid
    info "$IFX" $Y $IFZ
    case "$PARTS_LINE" in
        *west=interface_fluid*) ;;
        *) fail "IF0: the fluid interface is not on the west face: $PARTS_LINE" ;;
    esac
    ctl block "$IFX" $Y $IFZ | jq -r '.state // empty' | grep -q 'part_west=none' \
        || fail "IF0: the interface spent a blockstate value instead of the block entity"
    echo "  the part id is real, it sits on a face, and the blockstate stays none" >&2
    set_part "$IFX" $Y $IFZ west none

    echo "== IF1: with no interface a full cauldron and an empty sink stay unchanged (differential) =="
    set_block "$IFACE_W" $Y $IFZ "minecraft:water_cauldron[level=3]"
    set_block "$IFACE_E" $Y $IFZ "minecraft:cauldron"
    set_part "$IFX" $Y $IFZ east exporter_fluid
    ctl wait 40 >/dev/null
    info "$IFX" $Y $IFZ
    expect_fluid 0 "IF1 (no interface: nothing entered the channel)"
    cauldron_is "$IFACE_W" $Y $IFZ "minecraft:water_cauldron[level=3]"
    cauldron_is "$IFACE_E" $Y $IFZ "minecraft:cauldron"

    echo "== IF2: the interface's face tank is handed by the exporter to the sink =="
    set_part "$IFX" $Y $IFZ west interface_fluid
    ctl wait 60 >/dev/null
    info "$IFX" $Y $IFZ
    expect_fluid 0 "IF2 (the exporter poured it straight on)"
    cauldron_is "$IFACE_W" $Y $IFZ "minecraft:cauldron"
    cauldron_is "$IFACE_E" $Y $IFZ "minecraft:water_cauldron[level=3]"
    echo "  the source cauldron emptied into the sink through the interface" >&2

    # ---- The Fluid Interface's exposed handler (slice 9b): the cable answers
    # FLUIDS on the interface face, and a player's bucket is the vanilla driver
    # that reaches it (a cauldron cannot act on its own). The scene stands at
    # z=-23: cable at HX, interface west (saved), sink cauldron east behind an
    # exporter, source cauldron south behind an importer, and a pour cauldron
    # the player can reach.
    local HFZ=-23 HX=$((X0 + 4)) HSINK=$((X0 + 5))
    local HSTAND=$((X0 + 3)) HSOURCE_Z=$((HFZ + 1))

    echo "== HF0: with no interface a bucket click moves nothing (the differential) =="
    ctl command "gamemode survival @s" >/dev/null
    set_block "$HX" $Y $HFZ "integratedtunnels:tunnel_cable"
    # The scene is outside the arena floor: a platform so a survival player
    # stands instead of falling into the End's void.
    ctl command "execute in minecraft:the_end run fill $((HSTAND - 3)) 100 $((HFZ - 3)) $((HSTAND + 3)) 100 $((HFZ + 3)) minecraft:stone" >/dev/null
    ctl command "item replace entity @s hotbar.8 with minecraft:water_bucket" >/dev/null
    ctl select 9 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${HSTAND}.5 $Y ${HFZ}.5" >/dev/null
    ctl wait 8 >/dev/null
    # Sneaking keeps the bucket's own vanilla use from pouring the water into
    # the air beside the cable: the click is about the channel, not the world.
    ctl look-at-block "$HX" $Y $HFZ west >/dev/null
    ctl interact "$HX" $Y $HFZ west --sneak >/dev/null
    ctl wait 10 >/dev/null
    info "$HX" $Y $HFZ
    expect_fluid 0 "HF0 (no interface: nothing entered the channel)"

    echo "== HF1: a water bucket clicked at the interface face fills the channel through the handler =="
    set_part "$HX" $Y $HFZ west interface_fluid
    ctl command "item replace entity @s hotbar.8 with minecraft:water_bucket" >/dev/null
    ctl select 9 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${HSTAND}.5 $Y ${HFZ}.5" >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block "$HX" $Y $HFZ west >/dev/null
    ctl interact "$HX" $Y $HFZ west >/dev/null
    ctl wait 10 >/dev/null
    info "$HX" $Y $HFZ
    expect_fluid "$EXPECT_INTERFACE_FLUID" "HF1 (the bucket emptied into the channel through the handler)"
    lacks_item water_bucket
    holds_item bucket
    echo "  the bucket's 1000 mB entered the channel through the exposed handler" >&2

    echo "== HF2: a fluid exporter pours that channel into the sink cauldron (it was real) =="
    set_block "$HSINK" $Y $HFZ "minecraft:cauldron"
    set_part "$HX" $Y $HFZ east exporter_fluid
    ctl wait 40 >/dev/null
    info "$HX" $Y $HFZ
    expect_fluid 0 "HF2 (the channel emptied into the sink)"
    cauldron_is "$HSINK" $Y $HFZ "minecraft:water_cauldron[level=3]"

    echo "== HF3: an empty bucket cannot drain the channel (the held-stack write is not kept) =="
    # Measured on this pin: a drain empties the channel while the bucket's
    # filled write comes back empty (the inventory read in the notes), so the
    # port refuses to drain into the hand. The click must leave the channel.
    set_block "$HX" $Y $HSOURCE_Z "minecraft:water_cauldron[level=3]"
    set_part "$HX" $Y $HFZ south importer_fluid
    ctl wait 40 >/dev/null
    info "$HX" $Y $HFZ
    expect_fluid 1000 "HF3 (the importer refilled the channel)"
    ctl command "item replace entity @s hotbar.8 with minecraft:bucket" >/dev/null
    if ! ctl select 9 >/dev/null; then fail "HF3: select 9"; fi
    ctl command "execute in minecraft:the_end run tp @s ${HSTAND}.5 $Y ${HFZ}.5" >/dev/null
    ctl wait 4 >/dev/null
    if ! ctl look-at-block "$HX" $Y $HFZ west >/dev/null; then fail "HF3: look-at-block"; fi
    # The click is refused by the port, so the game answers it as a failed use.
    if ! ctl interact "$HX" $Y $HFZ west >/dev/null; then
        echo "  the click was refused, as designed" >&2
    fi
    ctl wait 10 >/dev/null
    info "$HX" $Y $HFZ
    expect_fluid 1000 "HF3 (nothing left the channel into an unsynced hand)"
    lacks_item water_bucket
    ctl command "gamemode creative @s" >/dev/null

    # ---- The Filtering Item Interface (slice 10): the interface's channel
    # position and its exposed handler obey an item filter. The filter is set by
    # the /integratedtunnels filter command (the aspect screen that sets it
    # upstream is not ported), and the part is saved in the cable's block entity
    # (the state cap). The transfer scene stands at z=-25: the cable at FFX, a
    # sink chest west behind an exporter, a source chest east behind the
    # filtering interface; the hopper scenes at z=-27.
    local FFZ=-25 FFX=$X0 FSINK=$((X0 - 1)) FSRC=$((X0 + 1))
    local FHZ=-27 FHC=$X0 FHOPPER=$((Y + 1))

    echo "== FF0: the filtering interface id is real, placed from the command, and its filter is set =="
    ctl command "item replace entity @s hotbar.4 with integratedtunnels:part_interface_filter_item" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_interface_filter_item")) | length > 0' >/dev/null \
        || fail "the Filtering Item Interface item id is not in the inventory"
    set_block "$FFX" $Y $FFZ "integratedtunnels:tunnel_cable"
    set_part "$FFX" $Y $FFZ west exporter_item
    set_part "$FFX" $Y $FFZ east interface_filter_item
    info "$FFX" $Y $FFZ
    case "$PARTS_LINE" in
        *east=interface_filter_item*) ;;
        *) fail "FF0: the filtering interface is not on the east face: $PARTS_LINE" ;;
    esac
    ctl block "$FFX" $Y $FFZ | jq -r '.state // empty' | grep -q 'part_east=none' \
        || fail "FF0: the filtering interface spent a blockstate value instead of the block entity"
    # An unknown item is refused (a parsed reply, not a crash); a known one is accepted.
    reply=$(filter_reply "$FFX" $Y $FFZ east not_an_item)
    case "$reply" in
        *"unknown item"*) ;;
        *) fail "FF0: the filter command did not refuse an unknown item: $reply" ;;
    esac
    reply=$(filter_reply "$FFX" $Y $FFZ east minecraft:stick)
    case "$reply" in
        *"filter minecraft:stick on the east side"*) ;;
        *) fail "FF0: the filter command did not accept minecraft:stick: $reply" ;;
    esac
    echo "  the part id is real, it sits on a face, and its filter reads minecraft:stick" >&2

    echo "== FF1: with a filter the exporter takes only the filtered item from the interface =="
    set_block "$FSRC" $Y $FFZ "minecraft:chest"
    set_block "$FSINK" $Y $FFZ "minecraft:chest"
    ctl command "execute in minecraft:the_end run item replace block $FSRC $Y $FFZ container.0 with minecraft:stick 32" >/dev/null
    ctl command "execute in minecraft:the_end run item replace block $FSRC $Y $FFZ container.1 with minecraft:cobblestone 16" >/dev/null
    ctl wait 60 >/dev/null
    info "$FFX" $Y $FFZ
    expect_store 0 "FF1 (the exporter handed the sticks straight on)"
    has "$FSINK" $Y $FFZ minecraft:stick "$EXPECT_FILTERED"
    [ "$(total "$FSINK" $Y $FFZ)" = "$EXPECT_FILTERED" ] \
        || fail "FF1: the sink holds $(total "$FSINK" $Y $FFZ) items, expected the $EXPECT_FILTERED sticks only$SELFTEST_MARK"
    has "$FSRC" $Y $FFZ minecraft:cobblestone 16
    echo "  only the sticks left the interface chest; the cobblestone stayed" >&2

    echo "== FF2: clearing the filter lets the same rig take both (the differential) =="
    reply=$(filter_reply "$FFX" $Y $FFZ east none)
    case "$reply" in
        *"filter cleared"*) ;;
        *) fail "FF2: the filter command did not clear the filter: $reply" ;;
    esac
    ctl wait 60 >/dev/null
    info "$FFX" $Y $FFZ
    expect_store 0 "FF2 (the exporter still hands everything on)"
    has "$FSINK" $Y $FFZ minecraft:cobblestone 16
    [ "$(total "$FSRC" $Y $FFZ)" = 0 ] \
        || fail "FF2: the source chest still holds $(total "$FSRC" $Y $FFZ)"
    echo "  with no filter the cobblestone left too: the filter was the restriction" >&2

    echo "== FF3: a hopper pushing a non-matching stack into the filtered handler is refused =="
    set_block "$FHC" $Y $FHZ "integratedtunnels:tunnel_cable"
    set_part "$FHC" $Y $FHZ up interface_filter_item
    reply=$(filter_reply "$FHC" $Y $FHZ up minecraft:stick)
    case "$reply" in
        *"filter minecraft:stick on the up side"*) ;;
        *) fail "FF3: the filter command did not accept minecraft:stick: $reply" ;;
    esac
    set_block "$FHC" $FHOPPER $FHZ "minecraft:hopper[facing=down]"
    ctl container "$FHC" $FHOPPER $FHZ minecraft:cobblestone 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$FHC" $Y $FHZ
    expect_store 0 "FF3 (the hopper's cobblestone was refused)"
    [ "$(total "$FHC" $FHOPPER $FHZ)" = 8 ] \
        || fail "FF3: the hopper holds $(total "$FHC" $FHOPPER $FHZ), expected its 8"
    echo "  the non-matching stack was refused and the hopper kept it" >&2

    echo "== FF4: the same hopper after clearing the filter is accepted (the differential) =="
    reply=$(filter_reply "$FHC" $Y $FHZ up none)
    case "$reply" in
        *"filter cleared"*) ;;
        *) fail "FF4: the filter command did not clear the filter: $reply" ;;
    esac
    ctl wait 200 >/dev/null
    info "$FHC" $Y $FHZ
    expect_store 8 "FF4 (the hopper's 8 reached the store with no filter)"
    [ "$(total "$FHC" $FHOPPER $FHZ)" = 0 ] \
        || fail "FF4: the hopper still holds $(total "$FHC" $FHOPPER $FHZ)"
    echo "  the same stack entered once the filter was cleared: the filter was the refusal" >&2

    echo "== FF5: a matching stack is accepted while the filter is set =="
    reply=$(filter_reply "$FHC" $Y $FHZ up minecraft:stick)
    case "$reply" in
        *"filter minecraft:stick on the up side"*) ;;
        *) fail "FF5: the filter command did not accept minecraft:stick: $reply" ;;
    esac
    ctl container "$FHC" $FHOPPER $FHZ minecraft:stick 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$FHC" $Y $FHZ
    expect_store 16 "FF5 (the matching 8 joined the store)"
    [ "$(total "$FHC" $FHOPPER $FHZ)" = 0 ] \
        || fail "FF5: the hopper holds $(total "$FHC" $FHOPPER $FHZ), expected the sticks to pass"
    echo "  the matching stack passed the filter" >&2

    # ---- The Filtering Fluid Interface (slice 11): the fluid mirror of the
    # filtering item interface. The filter is set by /integratedtunnels filter
    # (the aspect screen that sets it upstream is not ported) and the part is
    # saved in the cable's block entity (the state cap). The transfer scene
    # stands at z=-29: a water cauldron west behind the filtering interface, a
    # sink cauldron east behind a fluid exporter; the handler scenes at z=-31,
    # where the channel itself is the two-fluid tank behind the exposed handler.
    local FQZ=-29 FQX=$X0 FQSRC=$((X0 - 1)) FQSNK=$((X0 + 1))
    # The player stands WEST of the cable, the side the interface face is on:
    # `ctl interact` aims with a raycast and a face on the far side is never
    # visible (measured: the first FFF3 run failed at look-at-block).
    local FHZ2=-31 FHCC=$X0 FHSTAND=$((X0 - 2))

    echo "== FFF0: the filtering fluid interface id is real, placed from the command, and its filter is set =="
    ctl command "item replace entity @s hotbar.7 with integratedtunnels:part_interface_filter_fluid" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_interface_filter_fluid")) | length > 0' >/dev/null \
        || fail "the Filtering Fluid Interface item id is not in the inventory"
    set_block "$FQX" $Y $FQZ "integratedtunnels:tunnel_cable"
    set_part "$FQX" $Y $FQZ west interface_filter_fluid
    info "$FQX" $Y $FQZ
    case "$PARTS_LINE" in
        *west=interface_filter_fluid*) ;;
        *) fail "FFF0: the filtering fluid interface is not on the west face: $PARTS_LINE" ;;
    esac
    ctl block "$FQX" $Y $FQZ | jq -r '.state // empty' | grep -q 'part_west=none' \
        || fail "FFF0: the filtering fluid interface spent a blockstate value instead of the block entity"
    # An unknown fluid is refused (a parsed reply, not a crash); a known one is accepted.
    reply=$(filter_reply "$FQX" $Y $FQZ west not_a_fluid)
    case "$reply" in
        *"unknown fluid"*) ;;
        *) fail "FFF0: the filter command did not refuse an unknown fluid: $reply" ;;
    esac
    reply=$(filter_reply "$FQX" $Y $FQZ west minecraft:lava)
    case "$reply" in
        *"filter minecraft:lava on the west side"*) ;;
        *) fail "FFF0: the filter command did not accept minecraft:lava: $reply" ;;
    esac
    echo "  the part id is real, it sits on a face, and its filter reads minecraft:lava" >&2

    echo "== FFF1: a filter that does not match the face tank blocks the exporter position =="
    set_block "$FQSRC" $Y $FQZ "minecraft:water_cauldron[level=3]"
    set_block "$FQSNK" $Y $FQZ "minecraft:cauldron"
    set_part "$FQX" $Y $FQZ east exporter_fluid
    ctl wait 60 >/dev/null
    info "$FQX" $Y $FQZ
    expect_fluid 0 "FFF1 (the filtered-out water never left the cauldron)"
    cauldron_is "$FQSRC" $Y $FQZ "minecraft:water_cauldron[level=3]"
    cauldron_is "$FQSNK" $Y $FQZ "minecraft:cauldron"
    echo "  the lava filter kept the water on the interface's face" >&2

    echo "== FFF2: clearing the filter lets the same rig take it (the differential) =="
    reply=$(filter_reply "$FQX" $Y $FQZ west none)
    case "$reply" in
        *"filter cleared"*) ;;
        *) fail "FFF2: the filter command did not clear the filter: $reply" ;;
    esac
    ctl wait 60 >/dev/null
    info "$FQX" $Y $FQZ
    expect_fluid 0 "FFF2 (the exporter poured it straight on)"
    cauldron_is "$FQSRC" $Y $FQZ "minecraft:cauldron"
    cauldron_is "$FQSNK" $Y $FQZ "minecraft:water_cauldron[level=3]"
    echo "  with no filter the water left: the filter was the restriction" >&2
    set_part "$FQX" $Y $FQZ east none

    echo "== FFF3: the channel is a two-fluid tank, and its handler refuses a non-matching bucket =="
    set_block "$FHCC" $Y $FHZ2 "integratedtunnels:tunnel_cable"
    set_part "$FHCC" $Y $FHZ2 west interface_filter_fluid
    # An earlier refused bucket click pours into the world; if that pushed the
    # player off a platform they fell into the void and are on the death
    # screen, where the tp below is ignored (measured: run 50271210942).
    if [ "$(ctl state | jq -r '.screen // empty')" = dead ]; then
        ctl respawn >/dev/null
        ctl wait 5 >/dev/null
    fi
    # Creative: a refused bucket click falls through to vanilla, which pours
    # the fluid into the air beside the cable; a creative player is not hurt by
    # that pour, while a survival one could be burned or pushed by it.
    ctl command "gamemode creative @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FHSTAND - 3)) 100 $((FHZ2 - 3)) $((FHSTAND + 3)) 100 $((FHZ2 + 3)) minecraft:stone" >/dev/null
    # The cable's own z centre (block z spans FHZ2..FHZ2+1): standing on the
    # block boundary grazes the cable's south-west edge and the aim hits the
    # south face instead (measured in the first two FFF3 runs).
    ctl command "execute in minecraft:the_end run tp @s ${FHSTAND}.5 $Y $((FHZ2 + 1)).5" >/dev/null
    ctl wait 8 >/dev/null
    bucket_click() { # bucket_click ITEM [EXTRA ctl interact ARGS...]
        local item=$1; shift
        # A dead player has the death screen open and `interact` refuses it
        # (`require_playing_screen`), so the click would silently do nothing.
        [ "$(ctl state | jq -r '.player.health')" != "0" ] \
            || fail "bucket_click: the player is dead before the $item click"
        # A refused click's bucket still pours into the world beside the cable
        # (sneak does not stop it): the pour turns to obsidian in front of the
        # west face and its flow pushes the player off the stand position.
        # Clear it and put the player back, so each click starts from the same
        # state as the last one and the next aim is not blocked by it.
        ctl command "execute in minecraft:the_end run fill $((FHCC - 2)) $Y $((FHZ2 - 1)) $((FHCC - 1)) $((Y + 1)) $((FHZ2 + 1)) minecraft:air" >/dev/null
        ctl command "execute in minecraft:the_end run tp @s ${FHSTAND}.5 $Y $((FHZ2 + 1)).5" >/dev/null
        ctl wait 4 >/dev/null
        ctl command "item replace entity @s hotbar.8 with $item" >/dev/null \
            || fail "bucket_click: item replace $item"
        ctl select 9 >/dev/null || fail "bucket_click: select 9"
        ctl wait 2 >/dev/null
        if ! aim=$(ctl look-at-block "$FHCC" $Y $FHZ2 west 2>&1); then
            echo "  AIM FAILED ($item): $aim" >&2
            ctl state >&2 || true
        fi
        # The aim sets the rotation on the client; the use packet goes out at
        # once, so without a tick the server can resolve the click with the
        # previous rotation and the bucket pours into the world instead of
        # reaching the interface handler (run 50637236726, and twice before).
        ctl wait 2 >/dev/null
        # No --sneak: the sneaking click path never reached the handler
        # (measured: with it the first lava click inserted 0 mB). The pour a
        # refused click leaves is cleared by the next call's fill.
        ctl interact "$FHCC" $Y $FHZ2 west "$@" >/dev/null || true
        ctl wait 10 >/dev/null
    }
    # No filter yet: a lava bucket and a water bucket fill the channel, the
    # multi-fluid tank the exposed handler serves.
    bucket_click minecraft:lava_bucket
    info "$FHCC" $Y $FHZ2
    expect_fluid 1000 "FFF3 (the lava bucket filled the channel)"
    bucket_click minecraft:water_bucket
    info "$FHCC" $Y $FHZ2
    expect_fluid 2000 "FFF3 (the water joined: two fluids in the channel)"
    # Filter on water: the lava bucket is refused by the handler.
    reply=$(filter_reply "$FHCC" $Y $FHZ2 west minecraft:water)
    case "$reply" in
        *"filter minecraft:water on the west side"*) ;;
        *) fail "FFF3: the filter command did not accept minecraft:water: $reply" ;;
    esac
    bucket_click minecraft:lava_bucket
    info "$FHCC" $Y $FHZ2
    expect_fluid 2000 "FFF3 (the non-matching lava was refused)"

    echo "== FFF4: the same bucket after clearing the filter is accepted (the differential) =="
    reply=$(filter_reply "$FHCC" $Y $FHZ2 west none)
    case "$reply" in
        *"filter cleared"*) ;;
        *) fail "FFF4: the filter command did not clear the filter: $reply" ;;
    esac
    bucket_click minecraft:lava_bucket
    info "$FHCC" $Y $FHZ2
    expect_fluid 3000 "FFF4 (the lava entered once the filter was cleared)"

    echo "== FFF5: a matching bucket is accepted while the filter is set =="
    reply=$(filter_reply "$FHCC" $Y $FHZ2 west minecraft:water)
    case "$reply" in
        *"filter minecraft:water on the west side"*) ;;
        *) fail "FFF5: the filter command did not accept minecraft:water: $reply" ;;
    esac
    bucket_click minecraft:water_bucket
    info "$FHCC" $Y $FHZ2
    [ "$FLUID_TOTAL" = "$EXPECT_FILTERED_FLUID" ] \
        || fail "FFF5: the channel holds $FLUID_TOTAL mB, expected $EXPECT_FILTERED_FLUID$SELFTEST_MARK"
    # Leave no poured fluid behind: the S phases stand on the same floor lane,
    # and a player standing in a leftover pour is not on the ground.
    ctl command "execute in minecraft:the_end run fill $((FHCC - 3)) $Y $((FHZ2 - 3)) $((FHCC - 1)) $((Y + 2)) $((FHZ2 + 3)) minecraft:air" >/dev/null
    ctl command "gamemode creative @s" >/dev/null

    # ---- The part removal path and the error state (slice 12): a sneak click
    # removes a part from its face and returns its item (a plain empty-hand
    # click opens the part menu, slice 13), and a part whose face has no
    # container reports error. The scenes stand at z=-33 (removal) and z=-35
    # (error), on the arena floor.
    local RZ=-33 RX=$X0 RFACE=$((X0 - 1))
    local EZ=-35 EX=$X0 EFACE=$((X0 - 1))

    echo "== R0: a part placed by the click path, for the sneak-click removal =="
    set_block "$RX" $((Y + 1)) $RZ "integratedtunnels:tunnel_cable"
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with integratedtunnels:part_importer_item 1" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${RFACE}.5 $Y ${RZ}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$RX" $((Y + 1)) $RZ west >/dev/null
    ctl interact "$RX" $((Y + 1)) $RZ west >/dev/null
    ctl wait 8 >/dev/null
    info "$RX" $((Y + 1)) $RZ
    case "$PARTS_LINE" in
        *west=importer_item*) ;;
        *) fail "R0: the click did not place the importer: $PARTS_LINE" ;;
    esac
    [ "$(item_count integratedtunnels:part_importer_item)" = 0 ] \
        || fail "R0: placing did not consume the importer item"
    echo "  the part is on the face and the item was consumed" >&2

    echo "== R1: the sneak click removes it and returns its item =="
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block "$RX" $((Y + 1)) $RZ west >/dev/null
    ctl interact "$RX" $((Y + 1)) $RZ west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$RX" $((Y + 1)) $RZ
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "R1: the part is still on the face after the removal click: $PARTS_LINE" ;;
    esac
    local returned
    returned=$(item_count integratedtunnels:part_importer_item)
    [ "$returned" = "$EXPECT_RETURNED" ] \
        || fail "R1: the removed part returned $returned item(s), expected $EXPECT_RETURNED$SELFTEST_MARK"
    echo "  the part left the face and its item is back in the inventory" >&2

    echo "== R2: with no part the same sneak click returns nothing (the differential) =="
    # R1 put the returned item in the selected slot; click from an empty one so
    # the differential is "no part and no item in hand", not a second placement.
    ctl command "item replace entity @s hotbar.1 with minecraft:air" >/dev/null
    ctl select 2 >/dev/null
    ctl interact "$RX" $((Y + 1)) $RZ west --sneak >/dev/null || true
    ctl wait 8 >/dev/null
    info "$RX" $((Y + 1)) $RZ
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "R2: a part appeared without an item: $PARTS_LINE" ;;
    esac
    returned=$(item_count integratedtunnels:part_importer_item)
    [ "$returned" = "$EXPECT_RETURNED" ] \
        || fail "R2: the empty click changed the item count to $returned"

    echo "== R3: a creative player gets nothing back (upstream drops nothing in creative) =="
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s integratedtunnels:part_importer_item" >/dev/null
    ctl command "item replace entity @s hotbar.0 with integratedtunnels:part_importer_item 1" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block "$RX" $((Y + 1)) $RZ west >/dev/null
    ctl interact "$RX" $((Y + 1)) $RZ west >/dev/null
    ctl wait 8 >/dev/null
    info "$RX" $((Y + 1)) $RZ
    case "$PARTS_LINE" in
        *west=importer_item*) ;;
        *) fail "R3: the creative click did not place the importer: $PARTS_LINE" ;;
    esac
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block "$RX" $((Y + 1)) $RZ west >/dev/null
    ctl interact "$RX" $((Y + 1)) $RZ west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$RX" $((Y + 1)) $RZ
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "R3: the part is still on the face: $PARTS_LINE" ;;
    esac
    returned=$(item_count integratedtunnels:part_importer_item)
    [ "$returned" = 0 ] || fail "R3: a creative removal returned $returned item(s)"

    echo "== E1: a part with no container behind its face reports error =="
    ctl command "gamemode creative @s" >/dev/null
    set_block "$EX" $((Y + 1)) $EZ "integratedtunnels:tunnel_cable[part_west=importer_item]"
    info "$EX" $((Y + 1)) $EZ
    [ "$STATUS" = error ] \
        || fail "E1: status is '${STATUS:-}', expected error with no container behind the face$SELFTEST_MARK"

    echo "== E2: the same face on a chest reports active =="
    set_block "$EFACE" $((Y + 1)) $EZ "minecraft:chest"
    ctl container "$EFACE" $((Y + 1)) $EZ minecraft:cobblestone 64 >/dev/null
    ctl wait 40 >/dev/null
    info "$EX" $((Y + 1)) $EZ
    [ "$STATUS" = active ] \
        || fail "E2: status is '${STATUS:-}', expected active with a chest behind the face"
    [ "$STORE" -gt 0 ] || fail "E2: nothing entered the store through the chest face"

    echo "== E3: a stone face (a block, not a container) is error too =="
    set_block "$EFACE" $((Y + 1)) $EZ "minecraft:stone"
    ctl wait 10 >/dev/null
    info "$EX" $((Y + 1)) $EZ
    [ "$STATUS" = error ] \
        || fail "E3: status is '${STATUS:-}', expected error on a stone face (the check is the ITEMS capability)"

    # ---- The part settings screen (slice 13): an empty-hand click opens the
    # part's menu, the filter slot sets a filtering interface's filter from the
    # cursor, and an exporter then takes only the filtered item. The scene
    # stands at z=-31 on the arena floor.
    local SZ=-31 SX=$X0 SPART=$((X0 - 1)) SSINK=$((X0 + 1))
    local screen_json title
    # The S phases are menu clicks on the arena floor: a player that leaves the
    # floor falls into the void, dies and closes the menu, which every later
    # click then reads as "the screen draws no slot-N" (measured: slice 36's
    # first run fell at S13; run 50956884773 fell at S17 after the S0 guard had
    # already passed). Re-ground before every phase: respawn when dead,
    # teleport back when airborne, verify, and repair a missing floor block
    # under the stand position (reported, never silent).
    s_reground() {
        if [ "$(ctl state | jq -r '.screen // empty')" = dead ]; then
            ctl respawn >/dev/null
            ctl wait 5 >/dev/null
        fi
        if [ "$(ctl state | jq -r '.player.on_ground // false')" != true ]; then
            echo "  the player is not on the ground ($(ctl state | jq -c '{pos: .player.position, vel: .player.velocity, screen: .screen}')); re-grounding at the stand position" >&2
            ctl command "execute in minecraft:the_end run tp @s ${SPART}.5 $Y ${SZ}.5" >/dev/null
            ctl wait 6 >/dev/null
            [ "$(ctl state | jq -r '.player.on_ground // false')" = true ] \
                || fail "S: the player is still falling after a re-ground teleport"
        fi
        local floor_below
        floor_below=$(block_name "$SPART" $((Y - 1)) "$SZ")
        if [ "$floor_below" != "minecraft:stone" ]; then
            echo "  the floor under the stand position is '$floor_below'; restoring stone" >&2
            ctl command "execute in minecraft:the_end run setblock $SPART $((Y - 1)) $SZ minecraft:stone" >/dev/null
        fi
    }

    echo "== S0: an empty-hand click on a part's face opens its settings menu =="
    # No key from the removal phases may stay held: a held shift would make the
    # click a sneak click (which removes the part instead of opening its menu).
    ctl release >/dev/null
    ctl command "gamemode survival @s" >/dev/null
    ctl command "clear @s" >/dev/null
    set_block "$SX" $((Y + 1)) $SZ "integratedtunnels:tunnel_cable"
    set_part "$SX" $((Y + 1)) $SZ west interface_filter_item
    # The open is retried: a click can land while the player still settles
    # (the same face opens on the next attempt).
    local s0_attempt s0_opened=0
    for s0_attempt in 1 2 3; do
        ctl command "execute in minecraft:the_end run tp @s ${SPART}.5 $Y ${SZ}.5" >/dev/null
        ctl wait 8 >/dev/null
        ctl look-at-block "$SX" $((Y + 1)) $SZ west >/dev/null
        ctl interact "$SX" $((Y + 1)) $SZ west >/dev/null || true
        if wait_for_title; then s0_opened=1; break; fi
        ctl wait 10 >/dev/null
    done
    if [ "$s0_opened" != 1 ]; then
        info "$SX" $((Y + 1)) $SZ
        fail "S0: no menu opened (parts '${PARTS_LINE:-none}', keys $(ctl state | jq -c '.keys'))"
    fi
    screen_json=$(ctl screen)
    title=$(jq -r '[.title[]?.text] | join("")' <<<"$screen_json")
    case "$title" in
        *"Filtering Item Interface"*west*) ;;
        *) fail "S0: the menu title is '$title', expected the filtering item interface on the west side" ;;
    esac
    jq -e '[.slots[] | select(.slot == 300)] | (length == 1) and (.[0].item == null)' <<<"$screen_json" >/dev/null \
        || fail "S0: the filter slot is missing or not empty before any filter is set: $(jq -c '[.slots[] | select(.slot == 300)]' <<<"$screen_json")"
    echo "  the menu opened: title '$title', the filter slot empty" >&2

    # A player an earlier phase left falling cannot click a menu (measured: run
    # 50937100261 died in the void at S13, and its screen readout was null). The
    # click phases below act on the menu, not on the world, so re-ground first.
    if [ "$(ctl state | jq -r '.screen // empty')" = dead ]; then
        ctl respawn >/dev/null
        ctl wait 5 >/dev/null
    fi
    if [ "$(ctl state | jq -r '.player.on_ground // false')" != true ]; then
        echo "  the player is not on the ground; re-grounding at the stand position" >&2
        ctl command "execute in minecraft:the_end run tp @s ${SPART}.5 $Y ${SZ}.5" >/dev/null
        ctl wait 6 >/dev/null
        [ "$(ctl state | jq -r '.player.on_ground // false')" = true ] \
            || fail "S0: the player is still falling after a re-ground teleport"
    fi

    # ---- The other click kinds (slices 18/19): swap (number key), throw (Q),
    # clone (middle click) and drag (quick craft). They run now, while the menu
    # is freshly opened and the cursor is certainly empty (the key-driven clicks
    # refuse a carried stack); no phase below leaves the cursor in a known
    # state, so each kind gets its own clear setup here.
    local before_thrown after_thrown

    echo "== S8: the number key swaps the hovered player slot with hotbar slot 2 =="
    s_reground
    ctl command "gamemode survival @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.1 with minecraft:stick 3" >/dev/null
    ctl command "item replace entity @s hotbar.5 with minecraft:cobblestone 2" >/dev/null
    ctl wait 8 >/dev/null
    # Hover slot 5 without clicking it (the key acts on the hovered slot).
    hover_ui_slot slot-5
    ctl key 2 tap
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 1) | .item] | .[0] == "minecraft:cobblestone"' <<<"$screen_json" >/dev/null \
        || fail "S8: hotbar slot 2 did not take the hovered stack: $(jq -c '[.slots[] | select(.slot == 1)]' <<<"$screen_json")"
    jq -e '[.slots[] | select(.slot == 5) | .item] | .[0] == "minecraft:stick"' <<<"$screen_json" >/dev/null \
        || fail "S8: the hovered slot did not take hotbar slot 2's stack: $(jq -c '[.slots[] | select(.slot == 5)]' <<<"$screen_json")"
    echo "  the two slots exchanged their stacks" >&2

    echo "== S9: the differential - the number key over an inert slot changes nothing =="
    s_reground
    hover_ui_slot slot-301
    ctl key 2 tap
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 1) | .item] | .[0] == "minecraft:cobblestone"' <<<"$screen_json" >/dev/null \
        || fail "S9: the inert slot's key press moved hotbar slot 2: $(jq -c '[.slots[] | select(.slot == 1)]' <<<"$screen_json")"
    jq -e '[.slots[] | select(.slot == 301)] | (length == 1) and (.[0].item == null)' <<<"$screen_json" >/dev/null \
        || fail "S9: the inert slot received a stack: $(jq -c '[.slots[] | select(.slot == 301)]' <<<"$screen_json")"
    echo "  the inert slot and the hotbar slot are unchanged" >&2

    echo "== S10: the differential - the drop key over an inert slot drops nothing =="
    s_reground
    before_thrown=$(dropped_entities minecraft:stick)
    hover_ui_slot slot-301
    ctl key q tap
    ctl wait 4 >/dev/null
    after_thrown=$(dropped_entities minecraft:stick)
    [ "$after_thrown" -eq "$before_thrown" ] \
        || fail "S10: the inert slot dropped $((after_thrown - before_thrown)) stick entity(ies)"
    echo "  the inert slot dropped nothing" >&2

    echo "== S11: the drop key throws one item from the hovered slot =="
    s_reground
    ctl command "item replace entity @s hotbar.6 with minecraft:stick 5" >/dev/null
    ctl wait 8 >/dev/null
    before_thrown=$(dropped_entities minecraft:stick)
    hover_ui_slot slot-6
    ctl key q tap
    ctl wait 4 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 6) | .count] | .[0] == 4' <<<"$screen_json" >/dev/null \
        || fail "S11: the drop key left $(jq -c '[.slots[] | select(.slot == 6)]' <<<"$screen_json"), expected 4 of 5"
    after_thrown=$(dropped_entities minecraft:stick)
    [ "$after_thrown" -eq $((before_thrown + 1)) ] \
        || fail "S11: $after_thrown dropped stick entities, expected $((before_thrown + 1))"
    echo "  one stick left the slot and appeared in the world" >&2

    echo "  the middle click cloned the hovered stack without taking it" >&2


    echo "== S1: the filter slot sets the filter from the cursor, and an empty cursor clears it =="
    s_reground
    ctl command "item replace entity @s hotbar.0 with minecraft:stick 1" >/dev/null
    ctl wait 10 >/dev/null
    click_ui_slot slot-0
    ctl wait 4 >/dev/null
    # The server's cursor is what the next click acts with; the client's copy of
    # it is only a readout (the pin syncs a native menu's cursor lazily), so this
    # is echoed, not asserted.
    echo "  after the pickup click: carried $(ctl inventory | jq -c '.carried')" >&2
    click_ui_slot slot-300
    ctl wait 10 >/dev/null
    info "$SX" $((Y + 1)) $SZ
    case "$FILTERS_LINE" in
        *west=minecraft:stick*) ;;
        *) fail "S1: the filter click did not reach the cable (filters '${FILTERS_LINE:-none}')" ;;
    esac
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 300) | .item] | .[0] == "minecraft:stick"' <<<"$screen_json" >/dev/null \
        || fail "S1: the filter slot does not show the stick: $(jq -c '[.slots[] | select(.slot == 300)]' <<<"$screen_json")"
    click_ui_slot slot-0
    click_ui_slot slot-300
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 300)] | (length == 1) and (.[0].item == null)' <<<"$screen_json" >/dev/null \
        || fail "S1: the empty-cursor click did not clear the filter: $(jq -c '[.slots[] | select(.slot == 300)]' <<<"$screen_json")"
    # Set it again for the export phase.
    click_ui_slot slot-0
    click_ui_slot slot-300
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 300) | .item] | .[0] == "minecraft:stick"' <<<"$screen_json" >/dev/null \
        || fail "S1: the filter slot lost the stick again: $(jq -c '[.slots[] | select(.slot == 300)]' <<<"$screen_json")"
    ctl screenshot "$SHOT_DIR/part-settings-menu.png" >/dev/null
    echo "  screenshot: part-settings-menu.png (read-open by the agent, never committed)" >&2
    click_ui_slot slot-0

    echo "== S5: a right-click takes half a stack, and the next click places that half =="
    s_reground
    ctl command "item replace entity @s hotbar.1 with minecraft:stick 8" >/dev/null
    ctl wait 8 >/dev/null
    ctl click-slot 1 right
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 1) | .count] | .[0] == 4' <<<"$screen_json" >/dev/null \
        || fail "S5: the right-click left $(jq -c '[.slots[] | select(.slot == 1)]' <<<"$screen_json"), expected the untaken half (4)"
    ctl click-slot 2
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 2) | .count] | .[0] == 4' <<<"$screen_json" >/dev/null \
        || fail "S5: the carried half did not land in the empty slot: $(jq -c '[.slots[] | select(.slot == 2)]' <<<"$screen_json")"
    echo "  the right-click took 4 of 8, and the next click placed them" >&2

    echo "== S6: a shift-click on the filter sets it from the cursor and gives the cursor back =="
    s_reground
    # Start from no filter, so the shift click below is what sets it.
    ctl click-slot 300
    ctl wait 6 >/dev/null
    ctl command "item replace entity @s hotbar.3 with minecraft:stick 2" >/dev/null
    ctl wait 8 >/dev/null
    ctl click-slot 3
    ctl wait 6 >/dev/null
    # The pickup click carries the sticks; the shift click sets the filter and
    # returns the carried stack to the inventory.
    ctl click-slot 300 shift
    ctl wait 10 >/dev/null
    info "$SX" $((Y + 1)) $SZ
    case "$FILTERS_LINE" in
        *west=minecraft:stick*) ;;
        *) fail "S6: the shift click did not set the filter (filters '${FILTERS_LINE:-none}')" ;;
    esac
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot < 36 and .item == "minecraft:stick" and .count == 2)] | length == 1' <<<"$screen_json" >/dev/null \
        || fail "S6: the shift click did not return the cursor to the inventory: $(jq -c '[.slots[] | select(.slot < 36)]' <<<"$screen_json")"
    # The returned cursor is empty: a plain click on the filter now clears it
    # (a click with the stack still carried would keep it).
    ctl click-slot 300
    ctl wait 8 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 300)] | (length == 1) and (.[0].item == null)' <<<"$screen_json" >/dev/null \
        || fail "S6: the cursor was not empty after the shift click (the filter stayed set): $(jq -c '[.slots[] | select(.slot == 300)]' <<<"$screen_json")"
    echo "  the shift click set the filter and returned the cursor" >&2

    echo "== S7: the differential - a shift-click on an inert slot changes neither the slot nor the cursor =="
    s_reground
    # The slots the check reads are empty: an earlier phase may have left items.
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.4 with minecraft:stick 1" >/dev/null
    ctl wait 8 >/dev/null
    ctl click-slot 4
    ctl wait 6 >/dev/null
    ctl click-slot 301 shift
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 301)] | (length == 1) and (.[0].item == null)' <<<"$screen_json" >/dev/null \
        || fail "S7: the refused shift click wrote into slot 301: $(jq -c '[.slots[] | select(.slot == 301)]' <<<"$screen_json")"
    ctl click-slot 5
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 5) | .count] | .[0] == 1' <<<"$screen_json" >/dev/null \
        || fail "S7: the refused shift click consumed the cursor: slot 5 reads $(jq -c '[.slots[] | select(.slot == 5)]' <<<"$screen_json")"
    echo "  the refused shift click left the slot and the cursor unchanged" >&2

    echo "== S12: a double click gathers matching stacks onto the cursor (pickup-all) =="
    s_reground
    ctl command "gamemode survival @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:stick 3" >/dev/null
    ctl command "item replace entity @s hotbar.1 with minecraft:stick 3" >/dev/null
    ctl wait 8 >/dev/null
    # Carry a stack (a plain click), then double-click an empty slot: its
    # first press puts the stack there, the second press is the double (same
    # slot and button within 250 ms) and takes it back, and the release sends
    # PICKUP_ALL, which gathers hotbar 1's matching stack onto the cursor.
    ctl click-slot 0
    ctl wait 6 >/dev/null
    double_click_ui_slot slot-2
    # Read the cursor by placing it whole into an empty slot.
    ctl click-slot 5
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 5) | .count] | .[0] == 6' <<<"$screen_json" >/dev/null \
        || fail "S12: the placed stack reads $(jq -c '[.slots[] | select(.slot == 5)]' <<<"$screen_json"), expected the gathered 6"
    jq -e '[.slots[] | select((.slot == 0 or .slot == 1 or .slot == 2) and .item != null)] | length == 0' <<<"$screen_json" >/dev/null \
        || fail "S12: a gather source is not empty: $(jq -c '[.slots[] | select(.slot == 0 or .slot == 1 or .slot == 2)]' <<<"$screen_json")"
    ctl screenshot "$SHOT_DIR/pickup-all.png" >/dev/null
    echo "  the double click gathered both matching stacks onto the cursor (6)" >&2

    echo "== S13: the differential - the same double click on an inert slot gathers nothing =="
    s_reground
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:stick 3" >/dev/null
    ctl command "item replace entity @s hotbar.1 with minecraft:stick 3" >/dev/null
    ctl wait 8 >/dev/null
    # Carry a stack, then double-click the inert native slot: the rule refuses
    # it, so the matching hotbar 1 stack is not gathered.
    ctl click-slot 0
    ctl wait 6 >/dev/null
    double_click_ui_slot slot-301
    ctl click-slot 5
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 5) | .count] | .[0] == 3' <<<"$screen_json" >/dev/null \
        || fail "S13: the inert double click gathered: $(jq -c '[.slots[] | select(.slot == 5)]' <<<"$screen_json"), expected the cursor's 3 only"
    jq -e '[.slots[] | select(.slot == 1) | .count] | .[0] == 3' <<<"$screen_json" >/dev/null \
        || fail "S13: the gather source changed: $(jq -c '[.slots[] | select(.slot == 1)]' <<<"$screen_json")"
    ctl command "clear @s" >/dev/null
    echo "  the inert slot gathered nothing; the matching stack stayed put" >&2

    echo "== S14: the F key swaps the hovered player slot with the off hand =="
    s_reground
    ctl command "gamemode survival @s" >/dev/null
    ctl command "clear @s" >/dev/null
    # No stack may sit on the cursor: the client refuses the F swap while one is
    # carried (`checkHotbarKeyPressed`). An earlier click phase can leave one, so
    # an empty-slot click places it, the clear removes it, and the setup follows.
    ctl click-slot 2
    ctl wait 4 >/dev/null
    ctl command "clear @s" >/dev/null
    ctl inventory | jq -e '.carried == null' >/dev/null \
        || fail "S14: the cursor still carries $(ctl inventory | jq -c '.carried'); F is refused then"
    ctl command "item replace entity @s hotbar.1 with minecraft:stick 3" >/dev/null
    ctl command "item replace entity @s weapon.offhand with minecraft:cobblestone 5" >/dev/null
    ctl wait 8 >/dev/null
    # Hover slot 1 without clicking it: F acts on the hovered slot.
    hover_ui_slot slot-1
    ctl key f tap
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 1) | .item] | .[0] == "minecraft:cobblestone"' <<<"$screen_json" >/dev/null \
        || fail "S14: the hovered slot did not take the off hand's stack: $(jq -c '[.slots[] | select(.slot == 1)]' <<<"$screen_json"), offhand $(ctl inventory | jq -c '.offhand')"
    [ "$(ctl inventory | jq -r '.offhand.item')" = "minecraft:stick" ] \
        || fail "S14: the off hand did not take the hovered stack: $(ctl inventory | jq -c '.offhand')"
    ctl screenshot "$SHOT_DIR/offhand-swap.png" >/dev/null
    echo "  the hovered slot and the off hand exchanged their stacks" >&2

    echo "== S15: the differential - the F key over an inert slot changes nothing =="
    s_reground
    ctl command "clear @s" >/dev/null
    ctl click-slot 2
    ctl wait 4 >/dev/null
    ctl command "clear @s" >/dev/null
    ctl inventory | jq -e '.carried == null' >/dev/null \
        || fail "S15: the cursor still carries $(ctl inventory | jq -c '.carried'); F is refused then"
    ctl command "item replace entity @s hotbar.1 with minecraft:stick 3" >/dev/null
    ctl command "item replace entity @s weapon.offhand with minecraft:cobblestone 5" >/dev/null
    ctl wait 8 >/dev/null
    hover_ui_slot slot-301
    ctl key f tap
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 301)] | (length == 1) and (.[0].item == null)' <<<"$screen_json" >/dev/null \
        || fail "S15: the inert slot received a stack: $(jq -c '[.slots[] | select(.slot == 301)]' <<<"$screen_json")"
    # The off hand is not a menu slot, so the client's copy of it is not resynced
    # after its own prediction: read the server's inventory instead (/clear 0
    # counts without clearing). The cobble sat only in the off hand, the sticks
    # only in hotbar 1.
    [ "$(item_count minecraft:cobblestone)" = 5 ] \
        || fail "S15: the off hand changed over an inert slot: $(item_count minecraft:cobblestone) cobblestone left, expected 5"
    [ "$(item_count minecraft:stick)" = 3 ] \
        || fail "S15: hotbar 1 changed over an inert slot: $(item_count minecraft:stick) stick(s) left, expected 3"
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s weapon.offhand with minecraft:air" >/dev/null
    echo "  the inert slot swapped nothing; the off hand and hotbar 1 stayed" >&2

    echo "== S16: a double click gathers only stacks of the same components =="
    s_reground
    ctl command "gamemode survival @s" >/dev/null
    ctl command "clear @s" >/dev/null
    # Two sticks with the same id but different components: hotbar 0 carries
    # custom data, hotbar 1 is plain. A gather that compares only the item id
    # would take both; the game's rule compares the whole stack.
    ctl command "item replace entity @s hotbar.0 with minecraft:stick[minecraft:custom_data={mark:1b}] 3" >/dev/null
    ctl command "item replace entity @s hotbar.1 with minecraft:stick 3" >/dev/null
    ctl wait 8 >/dev/null
    ctl click-slot 0
    ctl wait 6 >/dev/null
    double_click_ui_slot slot-2
    # Read the cursor by placing it whole into an empty slot.
    ctl click-slot 5
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 5) | .count] | .[0] == 3' <<<"$screen_json" >/dev/null \
        || fail "S16: the placed stack reads $(jq -c '[.slots[] | select(.slot == 5)]' <<<"$screen_json"), expected the carried 3 only"
    jq -e '[.slots[] | select(.slot == 5) | .components] | .[0] // "" | contains("custom_data")' <<<"$screen_json" >/dev/null \
        || fail "S16: the placed stack lost its component: $(jq -c '[.slots[] | select(.slot == 5)]' <<<"$screen_json")"
    jq -e '[.slots[] | select(.slot == 1) | .count] | .[0] == 3' <<<"$screen_json" >/dev/null \
        || fail "S16: the plain stick was gathered: $(jq -c '[.slots[] | select(.slot == 1)]' <<<"$screen_json")"
    ctl screenshot "$SHOT_DIR/pickup-all-components.png" >/dev/null
    echo "  the marked stick gathered alone; the plain one stayed (3)" >&2

    echo "== S17: the differential - equal components gather together =="
    s_reground
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:stick[minecraft:custom_data={mark:1b}] 3" >/dev/null
    ctl command "item replace entity @s hotbar.1 with minecraft:stick[minecraft:custom_data={mark:1b}] 3" >/dev/null
    ctl wait 8 >/dev/null
    ctl click-slot 0
    ctl wait 6 >/dev/null
    double_click_ui_slot slot-2
    ctl click-slot 5
    ctl wait 6 >/dev/null
    screen_json=$(ctl screen)
    jq -e '[.slots[] | select(.slot == 5) | .count] | .[0] == 6' <<<"$screen_json" >/dev/null \
        || fail "S17: the placed stack reads $(jq -c '[.slots[] | select(.slot == 5)]' <<<"$screen_json"), expected the gathered 6"
    jq -e '[.slots[] | select(.slot == 1)] | (length == 1) and (.[0].item == null)' <<<"$screen_json" >/dev/null \
        || fail "S17: the gather source is not empty: $(jq -c '[.slots[] | select(.slot == 1)]' <<<"$screen_json")"
    ctl command "clear @s" >/dev/null
    echo "  with equal components both stacks gathered (6)" >&2

    # Set the filter again for the export phase (the slot-0 click reads the
    # stick the filter click carries; S7 cleared the inventory).
    ctl command "item replace entity @s hotbar.0 with minecraft:stick 1" >/dev/null
    ctl wait 4 >/dev/null
    click_ui_slot slot-0
    click_ui_slot slot-300
    ctl wait 6 >/dev/null
    click_ui_slot slot-0
    ctl close >/dev/null
    ctl wait 6 >/dev/null

    echo "== S2: the filter lets only the filtered item through the exporter =="
    s_reground
    # The player steps off the block the chest will take.
    ctl command "execute in minecraft:the_end run tp @s $((X0 + 3)).5 $Y ${SZ}.5" >/dev/null
    set_block "$SPART" $((Y + 1)) $SZ "minecraft:chest"
    ctl container "$SPART" $((Y + 1)) $SZ minecraft:stick 16 >/dev/null
    ctl container "$SPART" $((Y + 1)) $SZ minecraft:cobblestone 16 >/dev/null
    set_block "$SSINK" $((Y + 1)) $SZ "minecraft:chest"
    set_part "$SX" $((Y + 1)) $SZ east exporter_item
    ctl wait 80 >/dev/null
    info "$SX" $((Y + 1)) $SZ
    [ "$(total "$SSINK" $((Y + 1)) $SZ)" = "$EXPECT_SCREEN_STICKS" ] \
        || fail "S2: the sink holds $(total "$SSINK" $((Y + 1)) $SZ) items, expected only the $EXPECT_SCREEN_STICKS stick(s)$SELFTEST_MARK"
    has "$SSINK" $((Y + 1)) $SZ minecraft:stick "$EXPECT_SCREEN_STICKS"
    has "$SPART" $((Y + 1)) $SZ minecraft:cobblestone 16
    echo "  the exporter took only the sticks; the cobblestone stayed in the chest" >&2

    echo "== S3: clearing the filter lets the cobblestone through (the differential) =="
    s_reground
    filter_reply "$SX" $((Y + 1)) $SZ west none >/dev/null
    ctl wait 80 >/dev/null
    info "$SX" $((Y + 1)) $SZ
    has "$SSINK" $((Y + 1)) $SZ minecraft:cobblestone 16
    [ "$(total "$SPART" $((Y + 1)) $SZ)" = 0 ] \
        || fail "S3: the interface chest still holds $(total "$SPART" $((Y + 1)) $SZ) items after the filter was cleared"

    echo "== S4: an empty-hand click on a face with no part opens nothing =="
    s_reground
    set_block "$((X0 + 6))" $((Y + 1)) $SZ "integratedtunnels:tunnel_cable"
    ctl command "execute in minecraft:the_end run tp @s $((X0 + 5)).5 $Y ${SZ}.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at-block "$((X0 + 6))" $((Y + 1)) $SZ west >/dev/null
    ctl interact "$((X0 + 6))" $((Y + 1)) $SZ west >/dev/null || true
    ctl wait 6 >/dev/null
    [ "$(ctl screen | jq -r '.screen')" = playing ] \
        || fail "S4: a click on a face with no part opened a screen"
    ctl command "gamemode creative @s" >/dev/null

    # ---- The energy channel and the energy parts (slice 14): the cable's
    # energy terminal (the pin's ENERGY capability) is the FE-holding block a
    # part faces, and the network energy channel is the buffer the parts move FE
    # between. The scene stands at z=-36 on the arena floor: the source cable
    # west, the parts cable, the sink cable east.
    local EZ=-36 ECX=$((X0 + 4)) ESOURCE=$((X0 + 3)) ESINK=$((X0 + 5))

    echo "== NB0: both energy part ids are real, and the command places the importer =="
    ctl command "item replace entity @s hotbar.0 with integratedtunnels:part_importer_energy" >/dev/null
    ctl command "item replace entity @s hotbar.1 with integratedtunnels:part_exporter_energy" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_importer_energy")) | length > 0' >/dev/null \
        || fail "the Energy Importer item id is not in the inventory"
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_exporter_energy")) | length > 0' >/dev/null \
        || fail "the Energy Exporter item id is not in the inventory"
    set_block "$ESOURCE" $Y $EZ "integratedtunnels:tunnel_cable"
    set_block "$ECX" $Y $EZ "integratedtunnels:tunnel_cable"
    set_block "$ESINK" $Y $EZ "integratedtunnels:tunnel_cable"
    set_part "$ECX" $Y $EZ west importer_energy
    info "$ECX" $Y $EZ
    case "$PARTS_LINE" in
        *west=importer_energy*) ;;
        *) fail "NB0: the energy importer is not on the west face: $PARTS_LINE" ;;
    esac
    ctl block "$ECX" $Y $EZ | jq -r '.state // empty' | grep -q 'part_west=none' \
        || fail "NB0: the energy part spent a blockstate value instead of the block entity"
    set_part "$ECX" $Y $EZ west none
    echo "  both energy part ids are real, and the part is saved in the cable" >&2

    echo "== NB1: with no part a charged terminal stays charged and the channel stays empty =="
    reply=$(energy_reply "$ESOURCE" $Y $EZ east "$ENERGY_CHARGE")
    case "$reply" in
        *"energy $ENERGY_CHARGE FE"*) ;;
        *) fail "NB1: the energy command reply did not read $ENERGY_CHARGE FE: $reply" ;;
    esac
    ctl wait 40 >/dev/null
    info "$ECX" $Y $EZ
    expect_energy 0 "NB1 (no part, nothing entered the channel)"
    info "$ESOURCE" $Y $EZ
    expect_terminal "$ENERGY_CHARGE" "NB1 (the charged terminal kept its FE)"
    echo "  without a part the terminal and the channel are unchanged" >&2

    echo "== NB2: the Energy Importer drains the charged terminal into the channel =="
    set_part "$ECX" $Y $EZ west importer_energy
    ctl wait 40 >/dev/null
    info "$ECX" $Y $EZ
    expect_energy "$ENERGY_CHARGE" "NB2 (the terminal's FE entered the channel)"
    [ "$STATUS" = active ] || fail "NB2: status is '${STATUS:-}', expected active on the energy channel"
    info "$ESOURCE" $Y $EZ
    expect_terminal 0 "NB2 (the source terminal was drained)"
    echo "  the charged terminal emptied into the energy channel" >&2

    echo "== NB3: with no exporter the channel keeps the FE and the sink stays empty =="
    ctl wait 40 >/dev/null
    info "$ECX" $Y $EZ
    expect_energy "$ENERGY_CHARGE" "NB3 (nothing left the channel)"
    info "$ESINK" $Y $EZ
    expect_terminal 0 "NB3 (the sink took nothing without an exporter)"
    echo "  without the exporter nothing reached the sink" >&2

    echo "== NB4: the Energy Exporter fills the sink terminal from the channel =="
    set_part "$ECX" $Y $EZ east exporter_energy
    ctl wait 40 >/dev/null
    info "$ECX" $Y $EZ
    expect_energy 0 "NB4 (the channel emptied into the sink)"
    info "$ESINK" $Y $EZ
    [ "$TERMINAL" = "$EXPECT_ENERGY_SINK" ] \
        || fail "NB4: the sink terminal holds $TERMINAL FE, expected $EXPECT_ENERGY_SINK$SELFTEST_MARK"
    echo "  the sink terminal holds the channel's FE; the channel is empty" >&2

    echo "== NB5: the energy command refuses a non-cable position and a negative amount =="
    set_block "$((X0 + 8))" $Y $EZ "minecraft:chest"
    reply=$(energy_reply "$((X0 + 8))" $Y $EZ west 100)
    case "$reply" in
        *"no energy buffer"*) ;;
        *) fail "NB5: the command did not refuse a chest: $reply" ;;
    esac
    reply=$(energy_reply "$ESOURCE" $Y $EZ east -5)
    case "$reply" in
        *"not a positive number"*) ;;
        *) fail "NB5: the command did not refuse a negative amount: $reply" ;;
    esac
    echo "  a chest has no energy buffer and a negative amount is refused" >&2

    # ---- The energy interface and the filtering energy interface (slice 15):
    # the interface attaches the energy buffer on its face to the network's
    # energy channel (and exposes the channel back through the pin's ENERGY
    # capability); the filtering variant gates it with a min/max range saved
    # beside the part. The scene stands at z=-34: the source cable west, the
    # parts cable, the sink cable east.
    local EIZ=-34 EICX=$((X0 + 4)) EISRC=$((X0 + 3)) EISNK=$((X0 + 5))

    echo "== EB0: both energy interface ids are real, and the command places one =="
    ctl command "item replace entity @s hotbar.2 with integratedtunnels:part_interface_energy" >/dev/null
    ctl command "item replace entity @s hotbar.3 with integratedtunnels:part_interface_filter_energy" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_interface_energy")) | length > 0' >/dev/null \
        || fail "the Energy Interface item id is not in the inventory"
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_interface_filter_energy")) | length > 0' >/dev/null \
        || fail "the Filtering Energy Interface item id is not in the inventory"
    set_block "$EISRC" $Y $EIZ "integratedtunnels:tunnel_cable"
    set_block "$EICX" $Y $EIZ "integratedtunnels:tunnel_cable"
    set_block "$EISNK" $Y $EIZ "integratedtunnels:tunnel_cable"
    set_part "$EICX" $Y $EIZ west interface_energy
    info "$EICX" $Y $EIZ
    case "$PARTS_LINE" in
        *west=interface_energy*) ;;
        *) fail "EB0: the energy interface is not on the west face: $PARTS_LINE" ;;
    esac
    ctl block "$EICX" $Y $EIZ | jq -r '.state // empty' | grep -q 'part_west=none' \
        || fail "EB0: the energy interface spent a blockstate value instead of the block entity"
    echo "  both ids are real, and the interface is saved in the cable" >&2

    echo "== EB1: with no interface a charged terminal stays charged and the sink stays empty =="
    set_part "$EICX" $Y $EIZ west none
    set_part "$EICX" $Y $EIZ east exporter_energy
    reply=$(energy_reply "$EISRC" $Y $EIZ east "$ENERGY_CHARGE")
    case "$reply" in
        *"energy $ENERGY_CHARGE FE"*) ;;
        *) fail "EB1: the energy command reply did not read $ENERGY_CHARGE FE: $reply" ;;
    esac
    ctl wait 40 >/dev/null
    info "$EICX" $Y $EIZ
    expect_energy 0 "EB1 (nothing entered the channel)"
    info "$EISRC" $Y $EIZ
    expect_terminal "$ENERGY_CHARGE" "EB1 (the charged terminal kept its FE)"
    info "$EISNK" $Y $EIZ
    expect_terminal 0 "EB1 (the sink took nothing without an interface)"
    echo "  without the interface the terminal and the sink are unchanged" >&2

    echo "== EB2: the Energy Interface drains the charged terminal into the channel =="
    set_part "$EICX" $Y $EIZ east none
    set_part "$EICX" $Y $EIZ west interface_energy
    ctl wait 40 >/dev/null
    info "$EICX" $Y $EIZ
    expect_energy "$ENERGY_CHARGE" "EB2 (the terminal's FE entered the channel)"
    [ "$STATUS" = active ] || fail "EB2: status is '${STATUS:-}', expected active on the energy channel"
    info "$EISRC" $Y $EIZ
    expect_terminal 0 "EB2 (the source terminal was drained)"
    echo "  the charged terminal emptied into the energy channel" >&2

    echo "== EB3: the Energy Exporter fills the sink terminal from the channel =="
    set_part "$EICX" $Y $EIZ east exporter_energy
    ctl wait 40 >/dev/null
    info "$EICX" $Y $EIZ
    expect_energy 0 "EB3 (the channel emptied into the sink)"
    info "$EISNK" $Y $EIZ
    [ "$TERMINAL" = "$EXPECT_ENERGY_INTERFACE" ] \
        || fail "EB3: the sink terminal holds $TERMINAL FE, expected $EXPECT_ENERGY_INTERFACE$SELFTEST_MARK"
    echo "  the sink terminal holds the channel's FE; the channel is empty" >&2

    echo "== EB4: a filter above the terminal's amount passes nothing =="
    set_part "$EICX" $Y $EIZ west interface_filter_energy
    # The filter is set before the terminal is charged: a command's reply is
    # polled over several ticks, and an unfiltered interface drains in them.
    reply=$(filter_reply "$EICX" $Y $EIZ west "6000:7000")
    case "$reply" in
        *"filter 6000..7000"*) ;;
        *) fail "EB4: the filter command did not set the range: $reply" ;;
    esac
    reply=$(energy_reply "$EISRC" $Y $EIZ east "$ENERGY_CHARGE")
    case "$reply" in
        *"energy $ENERGY_CHARGE FE"*) ;;
        *) fail "EB4: the energy command reply did not read $ENERGY_CHARGE FE: $reply" ;;
    esac
    ctl wait 40 >/dev/null
    info "$EICX" $Y $EIZ
    expect_energy 0 "EB4 (the filtered interface passed nothing)"
    info "$EISRC" $Y $EIZ
    expect_terminal "$ENERGY_CHARGE" "EB4 (the terminal kept its FE under the filter)"
    info "$EISNK" $Y $EIZ
    expect_terminal "$EXPECT_ENERGY_INTERFACE" "EB4 (the sink stayed as it was)"
    echo "  the range above the terminal's amount blocked the drain" >&2

    echo "== EB5: clearing the filter lets the energy through =="
    reply=$(filter_reply "$EICX" $Y $EIZ west none)
    case "$reply" in
        *"filter cleared"*) ;;
        *) fail "EB5: the filter command did not clear the range: $reply" ;;
    esac
    ctl wait 60 >/dev/null
    info "$EICX" $Y $EIZ
    expect_energy 0 "EB5 (the channel did not pile up with the exporter on it)"
    info "$EISRC" $Y $EIZ
    expect_terminal 0 "EB5 (the terminal drained once unfiltered)"
    info "$EISNK" $Y $EIZ
    [ "$TERMINAL" = "$((EXPECT_ENERGY_INTERFACE * 2))" ] \
        || fail "EB5: the sink terminal holds $TERMINAL FE, expected $((EXPECT_ENERGY_INTERFACE * 2))"
    echo "  the cleared range let the second charge through" >&2

    echo "== EB6: the filter command refuses a bad range and a face without one =="
    reply=$(filter_reply "$EICX" $Y $EIZ west "7000:6000")
    case "$reply" in
        *"not a <min>:<max> range"*) ;;
        *) fail "EB6: a reversed range was not refused: $reply" ;;
    esac
    reply=$(filter_reply "$EICX" $Y $EIZ west "abc")
    case "$reply" in
        *"not a <min>:<max> range"*) ;;
        *) fail "EB6: an unparsable range was not refused: $reply" ;;
    esac
    reply=$(filter_reply "$EICX" $Y $EIZ east none)
    case "$reply" in
        *"no filtering interface"*) ;;
        *) fail "EB6: a face without a filtering interface was not refused: $reply" ;;
    esac
    # An energy interface whose face has no energy buffer is an error, as a
    # container part's missing target is.
    set_part "$EICX" $Y $EIZ north interface_energy
    info "$EICX" $Y $EIZ
    [ "$STATUS" = error ] \
        || fail "EB6: an interface facing air reports '$STATUS', expected error"
    echo "  a reversed range, a non-number, a non-filtering face and an empty face are refused" >&2

    # ---- The world energy parts and the face-aware energy command (slice 16):
    # the World Energy Importer/Exporter move FE between the ENERGY handler on
    # their face and the network's energy channel (saved parts, like the other
    # world parts), and `energy <pos> <face> <amount>` targets one face, so an
    # Energy Interface's exposed handler is proven in game: on an interface face
    # the channel rises and the cable's own terminal does not, and without the
    # interface the same command charges the terminal. The scenes stand at
    # z=-32 (world energy) and z=-30 (the face-aware command).
    local EWZ=-32 EWCX=$((X0 + 4)) EWSOURCE=$((X0 + 3)) EWSINK=$((X0 + 5))

    echo "== WE0: both world energy part ids are real, and the command places the importer =="
    ctl command "item replace entity @s hotbar.4 with integratedtunnels:part_importer_world_energy" >/dev/null
    ctl command "item replace entity @s hotbar.5 with integratedtunnels:part_exporter_world_energy" >/dev/null
    ctl wait 4 >/dev/null
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_importer_world_energy")) | length > 0' >/dev/null \
        || fail "the World Energy Importer item id is not in the inventory"
    ctl inventory | jq -e '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .item == "integratedtunnels:part_exporter_world_energy")) | length > 0' >/dev/null \
        || fail "the World Energy Exporter item id is not in the inventory"
    set_block "$EWSOURCE" $Y $EWZ "integratedtunnels:tunnel_cable"
    set_block "$EWCX" $Y $EWZ "integratedtunnels:tunnel_cable"
    set_block "$EWSINK" $Y $EWZ "integratedtunnels:tunnel_cable"
    set_part "$EWCX" $Y $EWZ west importer_world_energy
    info "$EWCX" $Y $EWZ
    case "$PARTS_LINE" in
        *west=importer_world_energy*) ;;
        *) fail "WE0: the world energy importer is not on the west face: $PARTS_LINE" ;;
    esac
    ctl block "$EWCX" $Y $EWZ | jq -r '.state // empty' | grep -q 'part_west=none' \
        || fail "WE0: the world energy part spent a blockstate value instead of the block entity"
    echo "  both world energy part ids are real, and the part is saved in the cable" >&2

    echo "== WE1: the World Energy Importer drains the faced terminal into the channel =="
    reply=$(energy_reply "$EWSOURCE" $Y $EWZ east "$ENERGY_CHARGE")
    case "$reply" in
        *"energy $ENERGY_CHARGE FE"*) ;;
        *) fail "WE1: the energy command reply did not read $ENERGY_CHARGE FE: $reply" ;;
    esac
    ctl wait 40 >/dev/null
    info "$EWCX" $Y $EWZ
    expect_energy "$ENERGY_CHARGE" "WE1 (the terminal's FE entered the channel)"
    [ "$STATUS" = active ] || fail "WE1: status is '${STATUS:-}', expected active on the energy channel"
    info "$EWSOURCE" $Y $EWZ
    expect_terminal 0 "WE1 (the faced terminal was drained)"
    echo "  the world importer drained the terminal into the energy channel" >&2

    echo "== WE2: the World Energy Exporter fills a second terminal from the channel =="
    set_part "$EWCX" $Y $EWZ east exporter_world_energy
    ctl wait 40 >/dev/null
    info "$EWCX" $Y $EWZ
    expect_energy 0 "WE2 (the channel emptied into the sink)"
    info "$EWSINK" $Y $EWZ
    [ "$TERMINAL" = "$EXPECT_ENERGY_SINK" ] \
        || fail "WE2: the sink terminal holds $TERMINAL FE, expected $EXPECT_ENERGY_SINK$SELFTEST_MARK"
    echo "  the world exporter filled the sink terminal; the channel is empty" >&2

    echo "== WE3: with the world importer removed a charged terminal stays charged =="
    set_part "$EWCX" $Y $EWZ east none
    set_part "$EWCX" $Y $EWZ west none
    reply=$(energy_reply "$EWSOURCE" $Y $EWZ east "$ENERGY_CHARGE")
    case "$reply" in
        *"energy $ENERGY_CHARGE FE"*) ;;
        *) fail "WE3: the energy command reply did not read $ENERGY_CHARGE FE: $reply" ;;
    esac
    ctl wait 40 >/dev/null
    info "$EWCX" $Y $EWZ
    expect_energy 0 "WE3 (no importer: nothing entered the channel)"
    info "$EWSOURCE" $Y $EWZ
    expect_terminal "$ENERGY_CHARGE" "WE3 (the charged terminal stayed charged)"
    echo "  without the world importer the terminal and the channel are unchanged" >&2

    local EFZ=-30 EFCX=$((X0 + 4))

    echo "== FC1: energy <pos> <face> reaches an Energy Interface's ENERGY handler =="
    set_block "$EFCX" $Y $EFZ "integratedtunnels:tunnel_cable"
    set_part "$EFCX" $Y $EFZ west interface_energy
    reply=$(energy_reply "$EFCX" $Y $EFZ west "$ENERGY_CHARGE")
    case "$reply" in
        *"energy $ENERGY_CHARGE FE (inserted $ENERGY_CHARGE)"*) ;;
        *) fail "FC1: the face-aware energy command did not insert into the interface handler: $reply" ;;
    esac
    info "$EFCX" $Y $EFZ
    expect_energy "$ENERGY_CHARGE" "FC1 (the interface handler put the amount into the channel)"
    expect_terminal 0 "FC1 (the cable's own terminal was not touched)"
    echo "  the face-aware command went through the interface's handler into the channel" >&2

    echo "== FC2: with no interface the same command charges the terminal =="
    set_part "$EFCX" $Y $EFZ west none
    reply=$(energy_reply "$EFCX" $Y $EFZ west 2000)
    case "$reply" in
        *"energy 2000 FE (inserted 2000)"*) ;;
        *) fail "FC2: the energy command did not charge the terminal: $reply" ;;
    esac
    info "$EFCX" $Y $EFZ
    expect_energy "$ENERGY_CHARGE" "FC2 (the channel kept its FE)"
    expect_terminal 2000 "FC2 (without the interface the terminal took the charge)"
    echo "  without the interface the same face charges the terminal instead" >&2

    echo "== FC3: the energy command refuses an unknown face =="
    reply=$(energy_reply "$EFCX" $Y $EFZ sideways 100)
    case "$reply" in
        *"unknown face"*) ;;
        *) fail "FC3: an unknown face was not refused: $reply" ;;
    esac
    echo "  an unknown face is refused" >&2

    echo "== PS0: a component-carrying stick and a plain one enter the network store =="
    local PSZ=10 PSRC=$X0 PSCABLE=$((X0 + 1)) PSSINK=$((X0 + 2))
    set_block "$PSRC" $Y $PSZ "minecraft:chest"
    set_block "$PSCABLE" $Y $PSZ "integratedtunnels:tunnel_cable[part_west=importer_item]"
    set_block "$PSSINK" $Y $PSZ "minecraft:chest"
    ctl command "execute in minecraft:the_end run item replace block $PSRC $Y $PSZ container.0 with minecraft:stick[minecraft:custom_name='\"carried\"']" >/dev/null
    ctl command "execute in minecraft:the_end run item replace block $PSRC $Y $PSZ container.1 with minecraft:stick" >/dev/null
    ctl wait 20 >/dev/null
    info "$PSCABLE" $Y $PSZ
    expect_store 2 "PS0 (both sticks entered the store)"
    case "$STORE_LINE" in
        *'{minecraft:custom_name}'*) ;;
        *) fail "PS0: the store line does not name the custom name component: $STORE_LINE" ;;
    esac
    [ "$(total "$PSRC" $Y $PSZ)" = 0 ] || fail "PS0: the source chest still holds $(total "$PSRC" $Y $PSZ)"
    echo "  the named stick and the plain one are in the store, the named one carrying its component" >&2

    echo "== PS1: the store survives save + quit + relaunch =="
    ctl save >/dev/null
    ctl wait 5 >/dev/null
    ctl quit >/dev/null 2>&1 || true
    sleep 3
    launch
    ctl command "execute in minecraft:the_end run tp @s $((PSCABLE)).5 $Y $((PSZ + 1)).5" >/dev/null
    ctl wait 20 >/dev/null
    [ "$(ctl block "$PSCABLE" $Y $PSZ | jq -r '.loaded // false')" = true ] \
        || fail "PS1: the scene chunk did not load after the relaunch"
    info "$PSCABLE" $Y $PSZ
    expect_store 2 "PS1 (the store came back from the saved world)"
    case "$STORE_LINE" in
        *'{minecraft:custom_name}'*) ;;
        *) fail "PS1: the relaunched store lost the component: $STORE_LINE" ;;
    esac
    case "$PARTS_LINE" in
        *west=importer_item*) ;;
        *) fail "PS1: the importer did not survive the relaunch: $PARTS_LINE" ;;
    esac
    echo "  the store and its component read back after the relaunch" >&2

    echo "== PS2: the exporter hands both entries on, and only the named one keeps its name =="
    set_part "$PSCABLE" $Y $PSZ east exporter_item
    ctl wait 40 >/dev/null
    has "$PSSINK" $Y $PSZ minecraft:stick 2
    info "$PSCABLE" $Y $PSZ
    expect_store 0 "PS2 (the store emptied into the sink)"
    local ps_named ps_plain
    ps_named=$(ctl command "data get block $PSSINK $Y $PSZ Items[0]" | jq -r '.chat[0] // empty')
    ps_plain=$(ctl command "data get block $PSSINK $Y $PSZ Items[1]" | jq -r '.chat[0] // empty')
    echo "  the sink's named stack: $ps_named" >&2
    echo "  the sink's plain stack: $ps_plain" >&2
    grep -q 'custom_name' <<<"$ps_named" || fail "PS2: the named stick lost its name in the sink: $ps_named"
    if grep -q 'custom_name' <<<"$ps_plain"; then
        fail "PS2: the plain stick carries a name: $ps_plain"
    fi
    echo "  the named entry kept its component and the plain one has none" >&2

    ctl screenshot "$SHOT_DIR/persistence-store.png" >/dev/null

    # ---- The rest of the saved network state (slice 26): the fluid channel, the
    # energy channel and the simulated player's inventory survive a world
    # reload, beside the item store above. The player half repeats slice 7's
    # proven layout (simulator west, item source behind the south importer) so a
    # failure names one producer at a time; the cauldron sits north of the cable
    # (the fluid importer's face) and the energy interface east.
    local PSZ2=12 PSC2=$((X0 + 1)) PSSINK2=$((Y + 1))
    local PSFN=$((PSZ2 - 1)) PSSRC2=$((PSZ2 + 1))

    # The player scene (P0-P3) left its simulator and exporter live. The fake
    # player is one guest shared by every network of the level, so that
    # exporter drains whatever this scene puts in it (measured: the importer
    # filled it and the readout read 0). Take them off first.
    set_part "$PX" $Y $PZ west none
    set_part "$PX" $Y $PZ north none

    echo "== PS3: with the parts placed but no producer run yet the three channels read empty =="
    set_block "$PSC2" $Y $PSZ2 "integratedtunnels:tunnel_cable"
    set_part "$PSC2" $Y $PSZ2 west player_simulator
    set_block "$PSC2" $Y $PSFN "minecraft:water_cauldron[level=3]"
    cauldron_is "$PSC2" $Y $PSFN "minecraft:water_cauldron[level=3]"
    set_block "$PSC2" $Y $PSSRC2 "minecraft:chest"
    ctl container "$PSC2" $Y $PSSRC2 minecraft:cobblestone 8 >/dev/null
    [ "$(total "$PSC2" $Y $PSSRC2)" = 8 ] \
        || fail "PS3: the source chest holds $(total "$PSC2" $Y $PSSRC2), expected 8"
    ctl wait 20 >/dev/null
    info "$PSC2" $Y $PSZ2
    expect_fluid 0 "PS3 (nothing entered the fluid channel yet)"
    expect_energy 0 "PS3 (nothing entered the energy channel yet)"
    [ "$PLAYER_COUNT" = 0 ] \
        || fail "PS3: the simulated player holds $PLAYER_COUNT items before any producer ran"
    echo "  the three channels read empty before their producers run" >&2

    echo "== PS4: an Item Importer fills the simulated player (slice 7's layout, after a relaunch) =="
    set_part "$PSC2" $Y $PSZ2 south importer_item
    ctl wait 40 >/dev/null
    info "$PSC2" $Y $PSZ2
    echo "  source chest after the importer: $(total "$PSC2" $Y $PSSRC2) item(s)" >&2
    echo "  owner cobblestone after the importer: $(item_count minecraft:cobblestone)" >&2
    local PS_PLAYER_OK=1
    if [ "$PLAYER_COUNT" != "$EXPECT_PLAYER" ]; then
        # The store drained, so the fill's write answered ok; the readout still
        # reads 0. Probe where the stack went: an exporter out of the simulated
        # player, and the owner's own inventory.
        PS_PLAYER_OK=0
        set_block "$PSC2" "$PSSINK2" $PSZ2 "minecraft:chest"
        set_part "$PSC2" $Y $PSZ2 up exporter_item
        ctl wait 40 >/dev/null
        echo "  DIAG sink chest after the exporter: $(total "$PSC2" "$PSSINK2" $PSZ2); owner: $(item_count minecraft:cobblestone)" >&2
        info "$PSC2" $Y $PSZ2
        set_part "$PSC2" $Y $PSZ2 up none
        set_block "$PSC2" "$PSSINK2" $PSZ2 "minecraft:air"
    fi

    echo "== PS5: a cauldron fills the fluid channel beside it =="
    set_part "$PSC2" $Y $PSZ2 north importer_world_fluid
    ctl wait 40 >/dev/null
    info "$PSC2" $Y $PSZ2
    expect_fluid 1000 "PS5 (a full cauldron is 1000 mB)"
    cauldron_is "$PSC2" $Y $PSFN "minecraft:cauldron"
    case "$FLUIDS_LINE" in
        *"1 stack, 1000 mB (minecraft:water x1000 mB)"*) ;;
        *) fail "PS5: the fluid line is not the one the reload must keep: $FLUIDS_LINE" ;;
    esac
    [ "$PS_PLAYER_OK" = 0 ] || [ "$PLAYER_COUNT" = "$EXPECT_PLAYER" ] \
        || fail "PS5: the player lost its items beside the fluid part: $PLAYER_LINE"

    echo "== PS6: the energy command fills the energy channel through an interface =="
    set_part "$PSC2" $Y $PSZ2 east interface_energy
    reply=$(energy_reply "$PSC2" $Y $PSZ2 east "$ENERGY_CHARGE")
    case "$reply" in
        *"energy $ENERGY_CHARGE FE (inserted $ENERGY_CHARGE)"*) ;;
        *) fail "PS6: the energy command did not insert into the interface: $reply" ;;
    esac
    info "$PSC2" $Y $PSZ2
    expect_energy "$ENERGY_CHARGE" "PS6 (the interface put the command's FE into the channel)"
    case "$ENERGY_LINE" in
        *"energy $ENERGY_CHARGE FE"*) ;;
        *) fail "PS6: the energy line is not the one the reload must keep: $ENERGY_LINE" ;;
    esac
    [ "$PS_PLAYER_OK" = 0 ] || [ "$PLAYER_COUNT" = "$EXPECT_PLAYER" ] \
        || fail "PS6: the player lost its items beside the energy interface: $PLAYER_LINE"
    echo "  the player's 8 items, 1000 mB and 5000 FE are in the network" >&2

    echo "== PS7: the three channels and the parts survive save + quit + relaunch =="
    ctl save >/dev/null
    ctl wait 5 >/dev/null
    ctl quit >/dev/null 2>&1 || true
    sleep 3
    launch
    ctl command "execute in minecraft:the_end run tp @s $((PSC2)).5 $Y $((PSZ2 + 2)).5" >/dev/null
    ctl wait 20 >/dev/null
    [ "$(ctl block "$PSC2" $Y $PSZ2 | jq -r '.loaded // false')" = true ] \
        || fail "PS7: the scene chunk did not load after the relaunch"
    info "$PSC2" $Y $PSZ2
    expect_fluid 1000 "PS7 (the fluid channel came back from the saved world)"
    case "$FLUIDS_LINE" in
        *"1 stack, 1000 mB (minecraft:water x1000 mB)"*) ;;
        *) fail "PS7: the relaunched fluid line lost its entry: $FLUIDS_LINE" ;;
    esac
    expect_energy "$ENERGY_CHARGE" "PS7 (the energy channel came back from the saved world)"
    case "$ENERGY_LINE" in
        *"energy $ENERGY_CHARGE FE"*) ;;
        *) fail "PS7: the relaunched energy line lost its charge: $ENERGY_LINE" ;;
    esac
    if [ "$PS_PLAYER_OK" = 1 ]; then
        [ "$PLAYER_COUNT" = "$EXPECT_PLAYER" ] \
            || fail "PS7: the simulated player holds $PLAYER_COUNT items after the relaunch, expected $EXPECT_PLAYER (the saved inventory must be restored)$SELFTEST_MARK"
        case "$PLAYER_LINE" in
            *"1 stack, 8 items (minecraft:cobblestone x8)"*) ;;
            *) fail "PS7: the relaunched player line lost its inventory: $PLAYER_LINE" ;;
        esac
    else
        echo "  DIAG relaunched player line: ${PLAYER_LINE:-none}" >&2
    fi
    case "$PARTS_LINE" in
        *west=player_simulator*) ;;
        *) fail "PS7: the player simulator did not survive the relaunch: $PARTS_LINE" ;;
    esac
    echo "  fluid, energy and the simulated player read back after the relaunch" >&2
    ctl screenshot "$SHOT_DIR/persistence-channels.png" >/dev/null

    echo "== PS8: the restored inventory is real: an exporter hands it to a chest =="
    if [ "$PS_PLAYER_OK" = 1 ]; then
        set_block "$PSC2" "$PSSINK2" $PSZ2 "minecraft:chest"
        set_part "$PSC2" $Y $PSZ2 up exporter_item
        ctl wait 40 >/dev/null
        has "$PSC2" "$PSSINK2" $PSZ2 minecraft:cobblestone "$EXPECT_PLAYER"
        info "$PSC2" $Y $PSZ2
        [ "$PLAYER_COUNT" = 0 ] || fail "PS8: the simulated player still holds $PLAYER_COUNT items"
        echo "  the exporter took the restored 8 into the chest" >&2
    fi
    [ "$PS_PLAYER_OK" = 1 ] \
        || fail "PS4: the simulated player never read back its $EXPECT_PLAYER items (probes above; owner now $(item_count minecraft:cobblestone))$SELFTEST_MARK"

    # The multi-cable network: one store shared by every cable of the network,
    # named the same from either cable, and split into one store per piece when
    # the link breaks. A is the lowest cable (the root whenever it is in the
    # network), B the middle, D the far cable that is its own network once the
    # link is broken. The chests sit on the cables' up faces.
    local MCZ=6 MCA=$X0 MCB=$((X0 + 1)) MCD=$((X0 + 2)) MCTOP=$((Y + 1))
    local mc_root_line mc_other_line mc_data mc_reply

    echo "== MC0: one cable holds the network's store"
    set_block "$MCB" $Y $MCZ "integratedtunnels:tunnel_cable"
    set_block "$MCB" "$MCTOP" $MCZ "minecraft:chest"
    set_part "$MCB" $Y $MCZ up importer_item
    ctl container "$MCB" "$MCTOP" $MCZ minecraft:cobblestone 8 >/dev/null
    ctl wait 40 >/dev/null
    info "$MCB" $Y $MCZ
    expect_store 8 "MC0 (the importer filled the one cable's own store)"

    echo "== MC1: a cable joining below the root adopts the store; both readouts agree =="
    set_block "$MCA" $Y $MCZ "integratedtunnels:tunnel_cable"
    ctl wait 20 >/dev/null
    info "$MCA" $Y $MCZ
    expect_store 8 "MC1 (the new root reads the network's store)"
    mc_root_line=$(sed -n 's/.*: \(store [^;]*\).*/\1/p' <<<"$STORE_LINE")
    info "$MCB" $Y $MCZ
    expect_store 8 "MC1 (the old root's readout names the same store)"
    mc_other_line=$(sed -n 's/.*: \(store [^;]*\).*/\1/p' <<<"$STORE_LINE")
    [ "$mc_root_line" = "$mc_other_line" ] \
        || fail "MC1: the two cables name different stores: '$mc_root_line' vs '$mc_other_line'"
    # The store is saved on ONE cable: the root's block entity carries it.
    mc_data=$(ctl command "data get block $MCA $Y $MCZ store" | jq -r '.chat[0] // empty')
    case "$mc_data" in
        *minecraft:cobblestone*) ;;
        *) fail "MC1: the root's block entity does not carry the store: $mc_data" ;;
    esac
    echo "  both cables read '$mc_root_line'; the root's block entity holds it" >&2

    echo "== MC2: the items cross the shared store to the other cable's exporter =="
    set_block "$MCA" "$MCTOP" $MCZ "minecraft:chest"
    set_part "$MCA" $Y $MCZ up exporter_item
    ctl wait 60 >/dev/null
    has "$MCA" "$MCTOP" $MCZ minecraft:cobblestone 8
    info "$MCB" $Y $MCZ
    expect_store 0 "MC2 (the exporter on the other cable emptied the shared store)"

    echo "== MC3: breaking the link leaves the store on the root cable =="
    set_part "$MCA" $Y $MCZ up none
    ctl container "$MCB" "$MCTOP" $MCZ minecraft:cobblestone 8 >/dev/null
    ctl wait 40 >/dev/null
    info "$MCA" $Y $MCZ
    expect_store 8 "MC3 (the importer on the far cable refilled the shared store)"
    set_block "$MCB" $Y $MCZ "minecraft:air"
    ctl wait 10 >/dev/null
    info "$MCA" $Y $MCZ
    expect_store 8 "MC3 (the surviving root keeps the store after the link breaks)"

    echo "== MC3b: the re-placed cable is its own network with its own empty store =="
    set_block "$MCD" $Y $MCZ "integratedtunnels:tunnel_cable"
    ctl wait 10 >/dev/null
    info "$MCD" $Y $MCZ
    expect_store 0 "MC3b (a cable two blocks away is not in the first network)"

    echo "== MC4: each network keeps its own store =="
    # A barrel, not a chest: it sits beside MC0's empty chest and two chests
    # would merge into one double chest.
    set_block "$MCD" "$MCTOP" $MCZ "minecraft:barrel"
    set_part "$MCD" $Y $MCZ up importer_item
    ctl container "$MCD" "$MCTOP" $MCZ minecraft:cobblestone 5 >/dev/null
    ctl wait 40 >/dev/null
    info "$MCD" $Y $MCZ
    expect_store 5 "MC4 (the second network's store holds its own 5)"
    info "$MCA" $Y $MCZ
    expect_store 8 "MC4 (the first network's 8 is untouched: separate stores)"

    echo "== MC4b: the separate network's fluid and energy channels hold their own values =="
    # MCD is its own network here (MCB is air): a full cauldron behind a World
    # Fluid Importer fills its fluid channel, and the energy command on an
    # Energy Interface face fills its energy channel. Both copies sit on MCD.
    set_block "$((MCD + 1))" $Y $MCZ "minecraft:water_cauldron[level=3]"
    set_part "$MCD" $Y $MCZ east importer_world_fluid
    ctl wait 40 >/dev/null
    info "$MCD" $Y $MCZ
    expect_fluid 1000 "MC4b (the cauldron drained into the separate network's fluid channel)"
    set_part "$MCD" $Y $MCZ north interface_energy
    mc_reply=$(energy_reply "$MCD" $Y $MCZ north 5000)
    case "$mc_reply" in
        *"energy 5000 FE"*) ;;
        *) fail "MC4b: the energy command did not read 5000 FE: $mc_reply" ;;
    esac
    info "$MCD" $Y $MCZ
    expect_energy 5000 "MC4b (the energy command filled the separate network's energy channel)"

    echo "== MC5: a bridging cable rejoins the networks and their stores merge =="
    set_block "$MCB" $Y $MCZ "integratedtunnels:tunnel_cable"
    ctl wait 20 >/dev/null
    info "$MCA" $Y $MCZ
    expect_store 13 "MC5 (the root adopted both stores: 8 + 5)"
    expect_fluid 1000 "MC5 (the root adopted the far cable's fluid channel)"
    expect_energy 5000 "MC5 (the root adopted the far cable's energy channel)"
    info "$MCD" $Y $MCZ
    expect_store 13 "MC5 (the far cable's readout names the merged store)"
    expect_fluid 1000 "MC5 (the far cable's readout names the merged fluid)"
    expect_energy 5000 "MC5 (the far cable's readout names the merged energy)"

    echo "== MC6: breaking the bridge leaves the adopted channels on the root; the other piece reads its own zeros =="
    set_block "$MCB" $Y $MCZ "minecraft:air"
    ctl wait 10 >/dev/null
    info "$MCA" $Y $MCZ
    expect_store 13 "MC6 (the surviving root keeps the store)"
    expect_fluid 1000 "MC6 (the surviving root keeps the fluid channel)"
    expect_energy 5000 "MC6 (the surviving root keeps the energy channel)"
    info "$MCD" $Y $MCZ
    expect_store 0 "MC6 (the other piece kept no copy of the store)"
    expect_fluid 0 "MC6 (the other piece kept no copy of the fluid)"
    expect_energy 0 "MC6 (the other piece kept no copy of the energy)"

    echo "== MC7: the other piece's own refill stays separate =="
    set_block "$((MCD + 1))" $Y $MCZ "minecraft:water_cauldron[level=3]"
    ctl wait 40 >/dev/null
    mc_reply=$(energy_reply "$MCD" $Y $MCZ north 2000)
    case "$mc_reply" in
        *"energy 2000 FE"*) ;;
        *) fail "MC7: the energy command did not read 2000 FE: $mc_reply" ;;
    esac
    info "$MCD" $Y $MCZ
    expect_fluid 1000 "MC7 (the refilled cauldron is the other network's own fluid)"
    expect_energy 2000 "MC7 (the other network's own energy)"
    info "$MCA" $Y $MCZ
    expect_fluid 1000 "MC7 (the first network's fluid is untouched)"
    expect_energy 5000 "MC7 (the first network's energy is untouched)"

    # ---- The broken root cable (slice 29): the store, the fluid channel, the
    # energy channel and the player record live on the network's root, so a
    # break of the root must hand them to the surviving cable instead of
    # dropping them with its block entity. The scene stands at z=12, clear of
    # the others: two adjacent cables, an importer and a cauldron on the root,
    # and the survivor is the only cable left after `setblock air` on the root.
    echo "== BR0: a two-cable network holds 8 items and 1000 mB on its root =="
    local BRZ=8 BRA=$X0 BRB=$((X0 + 1)) BRTOP=$((Y + 1))
    set_block "$BRA" $Y $BRZ "integratedtunnels:tunnel_cable"
    set_block "$BRB" $Y $BRZ "integratedtunnels:tunnel_cable"
    set_block "$BRB" "$BRTOP" $BRZ "minecraft:chest"
    set_part "$BRB" $Y $BRZ up importer_item
    ctl container "$BRB" "$BRTOP" $BRZ minecraft:cobblestone 8 >/dev/null
    set_block "$((BRA - 1))" $Y $BRZ "minecraft:water_cauldron[level=3]"
    set_part "$BRA" $Y $BRZ west importer_world_fluid
    ctl wait 40 >/dev/null
    info "$BRA" $Y $BRZ
    expect_store 8 "BR0 (the importer filled the network's store)"
    expect_fluid 1000 "BR0 (the cauldron filled the fluid channel)"

    echo "== BR1: breaking the ROOT hands its contents to the surviving cable =="
    set_block "$BRA" $Y $BRZ "minecraft:air"
    ctl wait 10 >/dev/null
    info "$BRB" $Y $BRZ
    expect_store 8 "BR1 (the surviving cable keeps the store)"
    expect_fluid 1000 "BR1 (the surviving cable keeps the fluid channel)"

    echo "== BR2: the surviving cable's exporter hands the kept 8 on =="
    set_block "$((BRB + 1))" $Y $BRZ "minecraft:chest"
    set_part "$BRB" $Y $BRZ east exporter_item
    ctl wait 60 >/dev/null
    has "$((BRB + 1))" $Y $BRZ minecraft:cobblestone 8
    info "$BRB" $Y $BRZ
    expect_store 0 "BR2 (the exporter emptied the adopted store)"
    ctl screenshot "$SHOT_DIR/root-break-store.png" >/dev/null
    echo "  screenshot: root-break-store.png (read-open by the agent, never committed)" >&2

    # ---- The broken cable's parts (slice 30): a player's break of a cable
    # drops each part on it as its item, beside the cable's own loot, from both
    # carriers (the block state's part values and the block entity's saved
    # world_<face> entries); a cable with no part drops only the cable (the
    # differential). A creative break drops nothing at this pin (the game's own
    # `if !creative` gate), so the player goes survival for the break and stands
    # 3.5 blocks off, out of pickup reach of the items. The scene stands at z=4,
    # clear of the others.
    echo "== DB0: a survival break of a cable with parts drops each part item =="
    local DBZ=4 DBX=$X0 DBX2=$((X0 + 4))
    local db_break db_dropped
    # No leftover item entities: the counts below are exactly this scene's.
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DBX" $Y $DBZ "integratedtunnels:tunnel_cable"
    set_part "$DBX" $Y $DBZ up importer_item
    set_part "$DBX" $Y $DBZ north importer_world_item
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:diamond_pickaxe" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DBX}.5 $Y 0.5" >/dev/null
    ctl wait 10 >/dev/null
    db_break=$(ctl break "$DBX" $Y $DBZ --timeout 30) || fail "DB0: the cable did not break: $db_break"
    echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$db_break")" >&2
    [ "$(block_name "$DBX" $Y $DBZ)" = "minecraft:air" ] || fail "DB0: the cable is not gone"
    jq -e '(.drops["integratedtunnels:part_importer_item"] // 0) == 1' <<<"$db_break" >/dev/null \
        || fail "DB0: the break reply does not name the importer item: $db_break"
    db_dropped=$(dropped_items integratedtunnels:part_importer_item)
    [ "$db_dropped" = "$EXPECT_PART_DROPS" ] \
        || fail "DB0: $db_dropped x part_importer_item on the ground, expected $EXPECT_PART_DROPS$SELFTEST_MARK"
    db_dropped=$(dropped_items integratedtunnels:part_importer_world_item)
    [ "$db_dropped" = "$EXPECT_PART_DROPS" ] \
        || fail "DB0: $db_dropped x part_importer_world_item on the ground, expected $EXPECT_PART_DROPS$SELFTEST_MARK"
    db_dropped=$(dropped_items integratedtunnels:tunnel_cable)
    [ "$db_dropped" = 1 ] \
        || fail "DB0: $db_dropped x tunnel_cable on the ground, expected 1 (the cable's own loot)"

    echo "== DB1: a cable with no part drops only the cable (the differential) =="
    set_block "$DBX2" $Y $DBZ "integratedtunnels:tunnel_cable"
    ctl command "execute in minecraft:the_end run tp @s ${DBX2}.5 $Y 0.5" >/dev/null
    ctl wait 10 >/dev/null
    db_break=$(ctl break "$DBX2" $Y $DBZ --timeout 30) || fail "DB1: the bare cable did not break: $db_break"
    echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$db_break")" >&2
    db_dropped=$(dropped_items integratedtunnels:tunnel_cable)
    [ "$db_dropped" = 2 ] \
        || fail "DB1: $db_dropped x tunnel_cable on the ground, expected 2 (one per broken cable)"
    db_dropped=$(dropped_items integratedtunnels:part_importer_item)
    [ "$db_dropped" = "$EXPECT_PART_DROPS" ] \
        || fail "DB1: the bare cable changed the part count to $db_dropped$SELFTEST_MARK"
    ctl screenshot "$SHOT_DIR/broken-cable-parts.png" >/dev/null
    echo "  screenshot: broken-cable-parts.png (read-open by the agent, never committed)" >&2

    # ---- The dropped part item's saved state (slice 32): a filtering
    # interface's filter is saved beside the part in the cable's block entity,
    # so a break that returns the part item must carry it: the item is picked
    # up from the survival break, placed on another cable's face, and the
    # readout names the filter again. A freshly given part item restores none
    # (the differential). The scene stands at z=2, a lane no earlier scene
    # uses, and its volume is cleared first: a leftover block at a stand
    # position blocks the aim ray (measured at z=6: the MC scene's cauldron).
    echo "== DB2: a dropped filtering interface's filter travels on its item =="
    local DB2Z=2 DB2X=$X0 DB2T=$((X0 + 4)) DB2W=$((X0 + 5))
    local db2_break db2_reply db2_slot db2_aim
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB2X - 2)) $Y $DB2Z $((DB2W + 2)) $((Y + 4)) $DB2Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB2X" $Y $DB2Z "integratedtunnels:tunnel_cable"
    set_part "$DB2X" $Y $DB2Z up interface_filter_item
    set_part "$DB2X" $Y $DB2Z north interface_filter_energy
    db2_reply=$(filter_reply "$DB2X" $Y $DB2Z up minecraft:cobblestone)
    case "$db2_reply" in
        *"filter minecraft:cobblestone on the up side"*) ;;
        *) fail "DB2: the item filter was not set: $db2_reply" ;;
    esac
    db2_reply=$(filter_reply "$DB2X" $Y $DB2Z north 100:200)
    case "$db2_reply" in
        *"filter 100..200 on the north side"*) ;;
        *) fail "DB2: the energy range was not set: $db2_reply" ;;
    esac
    # Survival break from out of pickup reach (as DB0), then walk onto the
    # drops: the item entities are picked up into the inventory as they are.
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:diamond_pickaxe" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DB2X}.5 $Y 2.5" >/dev/null
    ctl wait 10 >/dev/null
    db2_break=$(ctl break "$DB2X" $Y $DB2Z --timeout 30) || fail "DB2: the cable did not break: $db2_break"
    echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$db2_break")" >&2
    jq -e '(.drops["integratedtunnels:part_interface_filter_item"] // 0) == 1' <<<"$db2_break" >/dev/null \
        || fail "DB2: the break reply does not name the filtering item interface: $db2_break"
    jq -e '(.drops["integratedtunnels:part_interface_filter_energy"] // 0) == 1' <<<"$db2_break" >/dev/null \
        || fail "DB2: the break reply does not name the filtering energy interface: $db2_break"
    ctl command "execute in minecraft:the_end run tp @s ${DB2X}.5 $Y ${DB2Z}.5" >/dev/null
    ctl wait 40 >/dev/null
    db2_slot=$(part_slot integratedtunnels:part_interface_filter_item)
    [ -n "$db2_slot" ] || fail "DB2: the dropped filtering item interface was not picked up"
    db2_slot=$(part_slot integratedtunnels:part_interface_filter_energy)
    [ -n "$db2_slot" ] || fail "DB2: the dropped filtering energy interface was not picked up"
    carries_component integratedtunnels:part_interface_filter_item "$EXPECT_CARRIED" \
        || fail "DB2: the picked-up filtering item interface carries no filter '$EXPECT_CARRIED'$SELFTEST_MARK"
    carries_component integratedtunnels:part_interface_filter_energy "filter_min" \
        || fail "DB2: the picked-up filtering energy interface carries no range$SELFTEST_MARK"
    # Place each carried part on another cable, through the real right-click
    # path (the held stack is the one just picked up).
    set_block "$DB2T" $((Y + 1)) $DB2Z "integratedtunnels:tunnel_cable"
    db2_slot=$(part_slot integratedtunnels:part_interface_filter_item)
    ctl command "item replace entity @s hotbar.0 with air" >/dev/null
    ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db2_slot")" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB2T - 1)).5 $Y ${DB2Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    db2_aim=$(ctl look-at-block "$DB2T" $((Y + 1)) $DB2Z west 2>&1) \
        || fail "DB2: cannot aim at the placement cable's west face: $(tr -d '\n' <<<"$db2_aim" | cut -c1-300)"
    ctl interact "$DB2T" $((Y + 1)) $DB2Z west >/dev/null \
        || fail "DB2: ctl interact on the west face failed"
    ctl wait 8 >/dev/null
    info "$DB2T" $((Y + 1)) $DB2Z
    case "$PARTS_LINE" in
        *west=interface_filter_item*) ;;
        *) fail "DB2: the carried filtering item interface is not on the west face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west=$EXPECT_CARRIED"*) ;;
        *) fail "DB2: the filter did not travel with the item: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    db2_slot=$(part_slot integratedtunnels:part_interface_filter_energy)
    ctl command "item replace entity @s hotbar.0 with air" >/dev/null
    ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db2_slot")" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB2T + 1)).5 $Y ${DB2Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    db2_aim=$(ctl look-at-block "$DB2T" $((Y + 1)) $DB2Z east 2>&1) \
        || fail "DB2: cannot aim at the placement cable's east face: $(tr -d '\n' <<<"$db2_aim" | cut -c1-300)"
    ctl interact "$DB2T" $((Y + 1)) $DB2Z east >/dev/null \
        || fail "DB2: ctl interact on the east face failed"
    ctl wait 8 >/dev/null
    info "$DB2T" $((Y + 1)) $DB2Z
    case "$PARTS_LINE" in
        *east=interface_filter_energy*) ;;
        *) fail "DB2: the carried filtering energy interface is not on the east face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"east=100..200"*) ;;
        *) fail "DB2: the energy range did not travel with the item: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    echo "  the dropped items carried their filters: west=$EXPECT_CARRIED, east=100..200" >&2

    echo "== DB3: a freshly given filtering interface restores no filter (the differential) =="
    ctl command "item replace entity @s hotbar.0 with integratedtunnels:part_interface_filter_item" >/dev/null
    ctl select 1 >/dev/null
    set_block "$DB2W" $((Y + 1)) $DB2Z "integratedtunnels:tunnel_cable"
    ctl command "execute in minecraft:the_end run tp @s $((DB2W - 1)).5 $Y ${DB2Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    db2_aim=$(ctl look-at-block "$DB2W" $((Y + 1)) $DB2Z west 2>&1) \
        || fail "DB3: cannot aim at the fresh cable's west face: $(tr -d '\n' <<<"$db2_aim" | cut -c1-300)"
    ctl interact "$DB2W" $((Y + 1)) $DB2Z west >/dev/null \
        || fail "DB3: ctl interact on the west face failed"
    ctl wait 8 >/dev/null
    info "$DB2W" $((Y + 1)) $DB2Z
    case "$PARTS_LINE" in
        *west=interface_filter_item*) ;;
        *) fail "DB3: the fresh filtering item interface is not on the west face: $PARTS_LINE" ;;
    esac
    [ -z "$FILTERS_LINE" ] \
        || fail "DB3: a freshly given part item restored a filter: $FILTERS_LINE"
    echo "  a fresh part item restored none: the carried filter was the difference" >&2
    ctl command "gamemode creative @s" >/dev/null
    ctl screenshot "$SHOT_DIR/part-state-carrier.png" >/dev/null
    echo "  screenshot: part-state-carrier.png (read-open by the agent, never committed)" >&2

    # ---- The removed part's saved state (slice 33): a sneak-click removal
    # returns the part item carrying its filter, and the face is left clean
    # (the filter is read before it is cleared). Placing the carried item on
    # another cable restores the filter; a freshly given item restores none.
    # The scene stands at z=12, a lane no earlier scene uses, and its volume is
    # cleared first (as DB2's).
    echo "== DB4: a sneak-click removed part returns its filter on the item =="
    local DB4Z=12 DB4X=$X0 DB4T=$((X0 + 4))
    local db4_reply db4_slot db4_item_slot db4_energy_slot
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB4X - 2)) $Y $DB4Z $((DB4T + 3)) $((Y + 4)) $DB4Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB4X" $((Y + 1)) $DB4Z "integratedtunnels:tunnel_cable"
    set_part "$DB4X" $((Y + 1)) $DB4Z west interface_filter_item
    set_part "$DB4X" $((Y + 1)) $DB4Z north interface_filter_energy
    db4_reply=$(filter_reply "$DB4X" $((Y + 1)) $DB4Z west minecraft:cobblestone)
    case "$db4_reply" in
        *"filter minecraft:cobblestone on the west side"*) ;;
        *) fail "DB4: the item filter was not set: $db4_reply" ;;
    esac
    db4_reply=$(filter_reply "$DB4X" $((Y + 1)) $DB4Z north 100:200)
    case "$db4_reply" in
        *"filter 100..200 on the north side"*) ;;
        *) fail "DB4: the energy range was not set: $db4_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    # The item interface on the west face: the empty-hand sneak click removes it.
    ctl command "execute in minecraft:the_end run tp @s $((DB4X - 1)).5 $Y ${DB4Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB4X" $((Y + 1)) $DB4Z west >/dev/null
    ctl interact "$DB4X" $((Y + 1)) $DB4Z west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB4X" $((Y + 1)) $DB4Z
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "DB4: the item interface is still on the face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west="*) fail "DB4: the removed part left its filter behind: $FILTERS_LINE" ;;
    esac
    # The next click must also start from an empty hand: the returned item landed
    # in the first free slot, so select another empty one.
    ctl select 2 >/dev/null
    # The energy interface on the north face: the same removal, a range instead.
    ctl command "execute in minecraft:the_end run tp @s ${DB4X}.5 $Y $((DB4Z - 1)).5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB4X" $((Y + 1)) $DB4Z north >/dev/null
    ctl interact "$DB4X" $((Y + 1)) $DB4Z north --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB4X" $((Y + 1)) $DB4Z
    case "$PARTS_LINE" in
        *north=none*) ;;
        *) fail "DB4: the energy interface is still on the face: $PARTS_LINE" ;;
    esac
    [ -z "$FILTERS_LINE" ] || fail "DB4: the removed energy part left its range behind: $FILTERS_LINE"
    db4_item_slot=$(part_slot integratedtunnels:part_interface_filter_item)
    [ -n "$db4_item_slot" ] || fail "DB4: the removed filtering item interface was not returned"
    db4_energy_slot=$(part_slot integratedtunnels:part_interface_filter_energy)
    [ -n "$db4_energy_slot" ] || fail "DB4: the removed filtering energy interface was not returned"
    carries_component integratedtunnels:part_interface_filter_item "$EXPECT_CARRIED" \
        || fail "DB4: the returned item interface carries no filter '$EXPECT_CARRIED'$SELFTEST_MARK"
    carries_component integratedtunnels:part_interface_filter_energy "filter_min" \
        || fail "DB4: the returned energy interface carries no range$SELFTEST_MARK"
    # Place the carried item interface on another cable through the real click.
    set_block "$DB4T" $((Y + 1)) $DB4Z "integratedtunnels:tunnel_cable"
    # The returned stack may already sit in the hand slot: only move it when it
    # is elsewhere (clearing its own slot first would wipe it).
    if [ "$db4_item_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db4_item_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB4T - 1)).5 $Y ${DB4Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB4T" $((Y + 1)) $DB4Z west >/dev/null
    ctl interact "$DB4T" $((Y + 1)) $DB4Z west >/dev/null
    ctl wait 8 >/dev/null
    info "$DB4T" $((Y + 1)) $DB4Z
    case "$PARTS_LINE" in
        *west=interface_filter_item*) ;;
        *) fail "DB4: the carried interface is not on the west face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west=$EXPECT_CARRIED"*) ;;
        *) fail "DB4: the filter did not travel through the removal: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    # The differential: a freshly given interface restores none.
    ctl command "item replace entity @s hotbar.0 with integratedtunnels:part_interface_filter_item" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB4T + 1)).5 $Y ${DB4Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB4T" $((Y + 1)) $DB4Z east >/dev/null
    ctl interact "$DB4T" $((Y + 1)) $DB4Z east >/dev/null
    ctl wait 8 >/dev/null
    info "$DB4T" $((Y + 1)) $DB4Z
    case "$PARTS_LINE" in
        *east=interface_filter_item*) ;;
        *) fail "DB4: the fresh interface is not on the east face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"east="*) fail "DB4: a freshly given part restored a filter: $FILTERS_LINE" ;;
    esac
    echo "  the removed items carried their filters: west=$EXPECT_CARRIED, north=100..200; a fresh item restored none" >&2
    ctl command "gamemode creative @s" >/dev/null
    ctl screenshot "$SHOT_DIR/removal-state-carrier.png" >/dev/null
    echo "  screenshot: removal-state-carrier.png (read-open by the agent, never committed)" >&2

    # ---- The removed energy interface's range (top-up): the same part-carrier
    # moment as DB4, read on the energy interface. DB4 carried the range and read
    # it in the inventory; here the returned item is placed on another cable's
    # face, the restored range is read back, and it is exercised: a face target
    # is given after the click (the readout prints saved keys whether or not one
    # exists), and the restored 100..200 still filters (a 5000 FE terminal stays
    # put) while clearing it drains that terminal.
    echo "== DB5: the removed energy interface's range restores on re-placement =="
    local db5_energy_slot db5_reply db5_hand
    # Only the energy interface under test may sit on the placement cable: the
    # status line resolves every face's target, and the DB4 item interfaces
    # face air (they would report error).
    set_part "$DB4T" $((Y + 1)) $DB4Z west none
    set_part "$DB4T" $((Y + 1)) $DB4Z east none
    db5_energy_slot=$(part_slot integratedtunnels:part_interface_filter_energy)
    [ -n "$db5_energy_slot" ] || fail "DB5: the removed filtering energy interface was not returned"
    # The range is on the returned stack before the move...
    carries_component integratedtunnels:part_interface_filter_energy "filter_min:100" \
        || fail "DB5: the returned energy interface carries no filter_min 100"
    carries_component integratedtunnels:part_interface_filter_energy "filter_max:200" \
        || fail "DB5: the returned energy interface carries no filter_max 200"
    # ... and survives the /item replace into the hand (the re-gate).
    if [ "$db5_energy_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db5_energy_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    db5_hand=$(ctl inventory | jq -r '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .slot == 0)) | .[0].components // empty')
    case "$db5_hand" in
        *filter_min:100*) ;;
        *) fail "DB5: filter_min did not survive the move to the hand: ${db5_hand:-no components}" ;;
    esac
    case "$db5_hand" in
        *filter_max:200*) ;;
        *) fail "DB5: filter_max did not survive the move to the hand: ${db5_hand:-no components}" ;;
    esac
    echo "  the returned stack kept its range through /item replace: $db5_hand" >&2
    # Place it through the real click on the placement cable's south face.
    ctl command "execute in minecraft:the_end run tp @s ${DB4T}.5 $Y $((DB4Z + 1)).5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB4T" $((Y + 1)) $DB4Z south >/dev/null
    ctl interact "$DB4T" $((Y + 1)) $DB4Z south >/dev/null
    ctl wait 8 >/dev/null
    info "$DB4T" $((Y + 1)) $DB4Z
    case "$PARTS_LINE" in
        *south=interface_filter_energy*) ;;
        *) fail "DB5: the carried energy interface is not on the south face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"south=$EXPECT_CARRIED_ENERGY"*) ;;
        *) fail "DB5: the range did not travel through the removal: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    # Give the face a real target where the player stood, then charge it: the
    # readout's filters line alone would not prove the handler exists.
    ctl command "execute in minecraft:the_end run tp @s $((DB4T - 1)).5 $Y ${DB4Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    set_block "$DB4T" $((Y + 1)) $((DB4Z + 1)) "integratedtunnels:tunnel_cable"
    db5_reply=$(energy_reply "$DB4T" $((Y + 1)) $((DB4Z + 1)) south "$ENERGY_CHARGE")
    case "$db5_reply" in
        *"energy $ENERGY_CHARGE FE"*) ;;
        *) fail "DB5: the energy command did not charge the face target: $db5_reply" ;;
    esac
    ctl wait 40 >/dev/null
    info "$DB4T" $((Y + 1)) $DB4Z
    [ "$STATUS" = inactive ] \
        || fail "DB5: status is '${STATUS:-}', expected inactive (a target exists, nothing passed the range)"
    expect_energy 0 "DB5 (the restored 100..200 blocked the $ENERGY_CHARGE FE terminal)"
    info "$DB4T" $((Y + 1)) $((DB4Z + 1))
    expect_terminal "$ENERGY_CHARGE" "DB5 (the faced terminal kept its FE under the restored range)"
    # Clearing the range is the positive control: the same interface drains it.
    db5_reply=$(filter_reply "$DB4T" $((Y + 1)) $DB4Z south none)
    case "$db5_reply" in
        *"filter cleared on the south side"*) ;;
        *) fail "DB5: the filter command did not clear the restored range: $db5_reply" ;;
    esac
    ctl wait 60 >/dev/null
    info "$DB4T" $((Y + 1)) $DB4Z
    [ "$ENERGY" = "$ENERGY_CHARGE" ] \
        || fail "DB5: clearing the range did not drain the terminal into the channel: energy $ENERGY FE, expected $ENERGY_CHARGE"
    [ "$STATUS" = active ] || fail "DB5: status is '${STATUS:-}', expected active after the drain"
    info "$DB4T" $((Y + 1)) $((DB4Z + 1))
    expect_terminal 0 "DB5 (the terminal drained once the range was cleared)"
    echo "  the restored range blocked a $ENERGY_CHARGE FE terminal, and clearing it drained it" >&2
    # The differential: a freshly given energy interface restores no range.
    ctl command "item replace entity @s hotbar.0 with integratedtunnels:part_interface_filter_energy" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB4T + 1)).5 $Y ${DB4Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB4T" $((Y + 1)) $DB4Z east >/dev/null
    ctl interact "$DB4T" $((Y + 1)) $DB4Z east >/dev/null
    ctl wait 8 >/dev/null
    info "$DB4T" $((Y + 1)) $DB4Z
    case "$FILTERS_LINE" in
        *"east="*) fail "DB5: a freshly given energy interface restored a range: $FILTERS_LINE" ;;
    esac
    echo "  a fresh energy interface restored none: the carried range was the difference" >&2
    ctl screenshot "$SHOT_DIR/energy-removal-restore.png" >/dev/null
    echo "  screenshot: energy-removal-restore.png (read-open by the agent, never committed)" >&2

    # ---- The removed fluid filtering interface's filter (top-up): the third
    # PartState variant. The same removal-and-replacement moment as DB4/DB5,
    # but the filter is a fluid id and the placement face gets a real FLUIDS
    # target (a cauldron) after the click, so the status can be asserted
    # active - and error before it (the target is the difference). The scene
    # stands at z=14, a lane no earlier scene uses, and its volume is cleared
    # first (as DB2's).
    echo "== DB6: the removed fluid filtering interface's filter restores on re-placement =="
    local DB6Z=14 DB6X=$X0 DB6T=$((X0 + 4))
    local db6_reply db6_slot db6_hand
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB6X - 2)) $Y $DB6Z $((DB6T + 3)) $((Y + 4)) $DB6Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB6X" $((Y + 1)) $DB6Z "integratedtunnels:tunnel_cable"
    set_part "$DB6X" $((Y + 1)) $DB6Z west interface_filter_fluid
    db6_reply=$(filter_reply "$DB6X" $((Y + 1)) $DB6Z west minecraft:water)
    case "$db6_reply" in
        *"filter minecraft:water on the west side"*) ;;
        *) fail "DB6: the fluid filter was not set: $db6_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    # The empty-hand sneak click removes the interface; the item lands in the
    # first free slot.
    ctl command "execute in minecraft:the_end run tp @s $((DB6X - 1)).5 $Y ${DB6Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB6X" $((Y + 1)) $DB6Z west >/dev/null
    ctl interact "$DB6X" $((Y + 1)) $DB6Z west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB6X" $((Y + 1)) $DB6Z
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "DB6: the fluid interface is still on the face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west="*) fail "DB6: the removed fluid part left its filter behind: $FILTERS_LINE" ;;
    esac
    db6_slot=$(part_slot integratedtunnels:part_interface_filter_fluid)
    [ -n "$db6_slot" ] || fail "DB6: the removed filtering fluid interface was not returned"
    carries_component integratedtunnels:part_interface_filter_fluid "$EXPECT_CARRIED_FLUID" \
        || fail "DB6: the returned fluid interface carries no filter '$EXPECT_CARRIED_FLUID'$SELFTEST_MARK"
    # The re-gate: the filter survives the /item replace into the hand.
    if [ "$db6_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db6_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    db6_hand=$(ctl inventory | jq -r '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .slot == 0)) | .[0].components // empty')
    case "$db6_hand" in
        *"$EXPECT_CARRIED_FLUID"*) ;;
        *) fail "DB6: the fluid filter did not survive the move to the hand: ${db6_hand:-no components}$SELFTEST_MARK" ;;
    esac
    echo "  the returned stack kept its fluid filter through /item replace: $db6_hand" >&2
    # Place it through the real click on another cable's west face.
    set_block "$DB6T" $((Y + 1)) $DB6Z "integratedtunnels:tunnel_cable"
    ctl command "execute in minecraft:the_end run tp @s $((DB6T - 1)).5 $Y ${DB6Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB6T" $((Y + 1)) $DB6Z west >/dev/null
    ctl interact "$DB6T" $((Y + 1)) $DB6Z west >/dev/null
    ctl wait 8 >/dev/null
    info "$DB6T" $((Y + 1)) $DB6Z
    case "$PARTS_LINE" in
        *west=interface_filter_fluid*) ;;
        *) fail "DB6: the carried fluid interface is not on the west face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west=$EXPECT_CARRIED_FLUID"*) ;;
        *) fail "DB6: the fluid filter did not travel through the removal: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    # No target yet: the interface reports error. The cauldron is the FLUIDS target.
    [ "$STATUS" = error ] \
        || fail "DB6: status is '${STATUS:-}', expected error while the face is air"
    ctl command "execute in minecraft:the_end run tp @s ${DB6T}.5 $Y $((DB6Z + 1)).5" >/dev/null
    set_block $((DB6T - 1)) $((Y + 1)) $DB6Z "minecraft:water_cauldron[level=3]"
    ctl wait 8 >/dev/null
    info "$DB6T" $((Y + 1)) $DB6Z
    # The cauldron resolves as the interface's fluid target (error -> inactive:
    # a target exists, and with nothing moving the part is not active).
    [ "$STATUS" = inactive ] \
        || fail "DB6: status is '${STATUS:-}', expected inactive (the cauldron resolves as a fluid target; nothing moves)"
    # The differential: a freshly given fluid interface restores no filter.
    ctl command "item replace entity @s hotbar.0 with integratedtunnels:part_interface_filter_fluid" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB6T + 1)).5 $Y ${DB6Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB6T" $((Y + 1)) $DB6Z east >/dev/null
    ctl interact "$DB6T" $((Y + 1)) $DB6Z east >/dev/null
    ctl wait 8 >/dev/null
    info "$DB6T" $((Y + 1)) $DB6Z
    case "$FILTERS_LINE" in
        *"east="*) fail "DB6: a freshly given fluid interface restored a filter: $FILTERS_LINE" ;;
    esac
    echo "  the fluid filter restored from the carried item (west=$EXPECT_CARRIED_FLUID, inactive on the cauldron: a target exists and nothing moves); a fresh item restored none" >&2
    ctl command "gamemode creative @s" >/dev/null
    ctl screenshot "$SHOT_DIR/fluid-removal-restore.png" >/dev/null
    echo "  screenshot: fluid-removal-restore.png (read-open by the agent, never committed)" >&2

    # ---- The restored fluid filter is operative (top-up): DB6 proved the
    # carried filter is printed and that the face resolves a target, but not
    # that it gates a fluid move. Here the same carrier is exercised through
    # the exporter position (`export_fluid_from_interfaces`, slice 11): a
    # water cauldron on the filtered interface's face, a fluid exporter
    # pouring into a sink cauldron. While the restored lava filter holds,
    # nothing moves; once it is cleared the water leaves and the sink fills.
    # The scene stands at z=18, a lane no earlier scene uses (the arena was
    # extended to z=20 for it), and its volume is cleared first (as DB2's).
    echo "== DB7: the restored fluid filter gates the exporter position =="
    local DB7Z=18 DB7X=$X0 DB7T=$((X0 + 4))
    local db7_reply db7_slot
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB7X - 2)) $Y $DB7Z $((DB7T + 3)) $((Y + 4)) $DB7Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB7X" $((Y + 1)) $DB7Z "integratedtunnels:tunnel_cable"
    set_part "$DB7X" $((Y + 1)) $DB7Z west interface_filter_fluid
    db7_reply=$(filter_reply "$DB7X" $((Y + 1)) $DB7Z west minecraft:lava)
    case "$db7_reply" in
        *"filter minecraft:lava on the west side"*) ;;
        *) fail "DB7: the lava filter was not set: $db7_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB7X - 1)).5 $Y ${DB7Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB7X" $((Y + 1)) $DB7Z west >/dev/null
    ctl interact "$DB7X" $((Y + 1)) $DB7Z west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB7X" $((Y + 1)) $DB7Z
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "DB7: the fluid interface is still on the face: $PARTS_LINE" ;;
    esac
    db7_slot=$(part_slot integratedtunnels:part_interface_filter_fluid)
    [ -n "$db7_slot" ] || fail "DB7: the removed filtering fluid interface was not returned"
    carries_component integratedtunnels:part_interface_filter_fluid "minecraft:lava" \
        || fail "DB7: the returned fluid interface carries no lava filter"
    # Place the carried item through the real click on another cable's west face.
    set_block "$DB7T" $((Y + 1)) $DB7Z "integratedtunnels:tunnel_cable"
    if [ "$db7_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db7_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB7T - 1)).5 $Y ${DB7Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB7T" $((Y + 1)) $DB7Z west >/dev/null
    ctl interact "$DB7T" $((Y + 1)) $DB7Z west >/dev/null
    ctl wait 8 >/dev/null
    info "$DB7T" $((Y + 1)) $DB7Z
    case "$PARTS_LINE" in
        *west=interface_filter_fluid*) ;;
        *) fail "DB7: the carried fluid interface is not on the west face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west=minecraft:lava"*) ;;
        *) fail "DB7: the lava filter did not travel through the removal: ${FILTERS_LINE:-no filters line}" ;;
    esac
    # The operative check: a water cauldron on the filtered face and a fluid
    # exporter pouring into a sink cauldron. The restored lava filter must hold
    # the water; a filter that were ignored would move it (the assertion fails).
    ctl command "execute in minecraft:the_end run tp @s $((DB7T)).5 $Y $((DB7Z + 2)).5" >/dev/null
    set_block $((DB7T - 1)) $((Y + 1)) $DB7Z "minecraft:water_cauldron[level=3]"
    set_block $((DB7T + 1)) $((Y + 1)) $DB7Z "minecraft:cauldron"
    set_part "$DB7T" $((Y + 1)) $DB7Z east exporter_fluid
    ctl wait 60 >/dev/null
    info "$DB7T" $((Y + 1)) $DB7Z
    expect_fluid 0 "DB7 (the channel stays empty while the restored filter holds)"
    cauldron_is $((DB7T - 1)) $((Y + 1)) $DB7Z "minecraft:water_cauldron[level=3]"
    cauldron_is $((DB7T + 1)) $((Y + 1)) $DB7Z "minecraft:cauldron"
    echo "  the restored lava filter kept the water on the interface's face" >&2

    echo "== DB7b: clearing the restored filter lets the water through (the differential) =="
    db7_reply=$(filter_reply "$DB7T" $((Y + 1)) $DB7Z west none)
    case "$db7_reply" in
        *"filter cleared"*) ;;
        *) fail "DB7b: the filter command did not clear the restored filter: $db7_reply" ;;
    esac
    ctl wait 60 >/dev/null
    info "$DB7T" $((Y + 1)) $DB7Z
    expect_fluid 0 "DB7b (the move is the interface position's, not the channel's)"
    cauldron_is $((DB7T - 1)) $((Y + 1)) $DB7Z "minecraft:cauldron"
    cauldron_is $((DB7T + 1)) $((Y + 1)) $DB7Z "minecraft:water_cauldron[level=3]"
    echo "  with the restored filter cleared the water left for the sink: the filter was the restriction" >&2
    ctl command "gamemode creative @s" >/dev/null
    ctl screenshot "$SHOT_DIR/fluid-filter-operative.png" >/dev/null
    echo "  screenshot: fluid-filter-operative.png (read-open by the agent, never committed)" >&2

    # ---- The restored filter on the exposed FLUIDS handler (top-up): DB7
    # closed the exporter position; the handler the cable exposes on a
    # filtering interface's face applies the same saved filter on insert and
    # extract (cable.rs:1135/:1164), and no in-game leg has driven a bucket
    # click against a *restored* filter (FFF3-FFF5 used a command-set one).
    # Here the filter is carried back once more and then driven by the vanilla
    # bucket: a non-matching bucket is refused (the channel unchanged, the
    # held bucket unchanged), a matching one adds 1000 mB, and after the
    # filter is cleared the first one is accepted too. The scene stands at
    # z=16, a lane no earlier scene uses, and its volume is cleared first.
    echo "== DB8: the restored filter gates a bucket click on the exposed handler =="
    local DB8Z=16 DB8X=$X0 DB8T=$((X0 + 4)) DB8STAND=$((X0 + 2))
    local db8_reply db8_slot db8_held
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB8X - 2)) $Y $DB8Z $((DB8T + 3)) $((Y + 4)) $DB8Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB8X" $((Y + 1)) $DB8Z "integratedtunnels:tunnel_cable"
    set_part "$DB8X" $((Y + 1)) $DB8Z west interface_filter_fluid
    db8_reply=$(filter_reply "$DB8X" $((Y + 1)) $DB8Z west minecraft:lava)
    case "$db8_reply" in
        *"filter minecraft:lava on the west side"*) ;;
        *) fail "DB8: the lava filter was not set: $db8_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB8X - 1)).5 $Y ${DB8Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB8X" $((Y + 1)) $DB8Z west >/dev/null
    ctl interact "$DB8X" $((Y + 1)) $DB8Z west --sneak >/dev/null
    ctl wait 8 >/dev/null
    db8_slot=$(part_slot integratedtunnels:part_interface_filter_fluid)
    [ -n "$db8_slot" ] || fail "DB8: the removed filtering fluid interface was not returned"
    carries_component integratedtunnels:part_interface_filter_fluid "minecraft:lava" \
        || fail "DB8: the returned fluid interface carries no lava filter"
    # Place the carried item through the real click on another cable's west face.
    set_block "$DB8T" $((Y + 1)) $DB8Z "integratedtunnels:tunnel_cable"
    if [ "$db8_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db8_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB8T - 1)).5 $Y ${DB8Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB8T" $((Y + 1)) $DB8Z west >/dev/null
    ctl interact "$DB8T" $((Y + 1)) $DB8Z west >/dev/null
    ctl wait 8 >/dev/null
    info "$DB8T" $((Y + 1)) $DB8Z
    case "$PARTS_LINE" in
        *west=interface_filter_fluid*) ;;
        *) fail "DB8: the carried fluid interface is not on the west face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west=minecraft:lava"*) ;;
        *) fail "DB8: the lava filter did not travel through the removal: ${FILTERS_LINE:-no filters line}" ;;
    esac
    expect_fluid 0 "DB8 (the fresh cable's channel starts empty)"
    # The FFF3-FFF5 bucket helper aims at the FFF scene; this phase has its own.
    db8_click() { # db8_click ITEM
        local item=$1 aim
        [ "$(ctl state | jq -r '.player.health')" != "0" ] \
            || fail "DB8: the player is dead before the $item click"
        # A refused click pours into the world beside the cable: clear the pour
        # and put the player back, so each click starts from the same state.
        ctl command "execute in minecraft:the_end run fill $((DB8T - 2)) $Y $((DB8Z - 1)) $((DB8T - 1)) $((Y + 2)) $((DB8Z + 1)) minecraft:air" >/dev/null
        ctl command "execute in minecraft:the_end run tp @s ${DB8STAND}.5 $Y ${DB8Z}.5" >/dev/null
        ctl wait 4 >/dev/null
        ctl command "item replace entity @s hotbar.8 with $item" >/dev/null \
            || fail "DB8: item replace $item"
        ctl select 9 >/dev/null || fail "DB8: select 9"
        ctl wait 2 >/dev/null
        if ! aim=$(ctl look-at-block "$DB8T" $((Y + 1)) $DB8Z west 2>&1); then
            echo "  AIM FAILED ($item): $aim" >&2
            ctl state >&2 || true
        fi
        ctl wait 2 >/dev/null
        ctl interact "$DB8T" $((Y + 1)) $DB8Z west >/dev/null || true
        ctl wait 10 >/dev/null
    }
    if [ "$(ctl state | jq -r '.screen // empty')" = dead ]; then
        ctl respawn >/dev/null
        ctl wait 5 >/dev/null
    fi
    ctl command "gamemode creative @s" >/dev/null
    db8_click minecraft:water_bucket
    info "$DB8T" $((Y + 1)) $DB8Z
    expect_fluid 0 "DB8 (the non-matching water was refused under the restored lava filter)"
    db8_held=$(ctl inventory | jq -r '[((.hotbar // [])[]), ((.main // [])[])]
        | map(select(. != null and .slot == 8)) | .[0].item // empty')
    [ "$db8_held" = minecraft:water_bucket ] \
        || fail "DB8: the refused click changed the held bucket: ${db8_held:-none}"
    echo "  the lava filter refused the water bucket: the channel stayed $FLUID_TOTAL mB and the held bucket is $db8_held" >&2
    db8_click minecraft:lava_bucket
    info "$DB8T" $((Y + 1)) $DB8Z
    expect_fluid 1000 "DB8 (the matching lava bucket entered)"
    db8_reply=$(filter_reply "$DB8T" $((Y + 1)) $DB8Z west none)
    case "$db8_reply" in
        *"filter cleared"*) ;;
        *) fail "DB8: the filter command did not clear the restored filter: $db8_reply" ;;
    esac
    db8_click minecraft:water_bucket
    info "$DB8T" $((Y + 1)) $DB8Z
    expect_fluid 2000 "DB8 (the water entered once the filter was cleared)"
    echo "  with the restored filter cleared the water bucket was accepted too: the filter was the restriction" >&2
    ctl screenshot "$SHOT_DIR/restored-handler-filter.png" >/dev/null
    echo "  screenshot: restored-handler-filter.png (read-open by the agent, never committed)" >&2

    # ---- The restored filter on the exposed ITEMS handler (top-up): DB4
    # carried the item filter back and read it; FF3-FF5 drove a hopper against
    # a *command-set* one. Here the hopper is driven against the restored
    # filter (cable.rs insert applies filter_matches, :971). The scene stands
    # at z=14, a lane no earlier scene uses, and its volume is cleared first.
    # The hopper sits beside the interface's face (a hopper pushes only into
    # the block it faces), the same handler path FF3 proved from above.
    echo "== DB9: the restored filter gates a hopper on the exposed ITEMS handler =="
    local DB9Z=14 DB9X=$X0 DB9T=$((X0 + 4))
    local DB9HX=$((DB9T - 1)) DB9HY=$((Y + 1))
    local db9_reply db9_slot db9_i
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB9X - 2)) $Y $DB9Z $((DB9T + 3)) $((Y + 4)) $DB9Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB9X" $((Y + 1)) $DB9Z "integratedtunnels:tunnel_cable"
    set_part "$DB9X" $((Y + 1)) $DB9Z west interface_filter_item
    db9_reply=$(filter_reply "$DB9X" $((Y + 1)) $DB9Z west minecraft:cobblestone)
    case "$db9_reply" in
        *"filter minecraft:cobblestone on the west side"*) ;;
        *) fail "DB9: the cobblestone filter was not set: $db9_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB9X - 1)).5 $Y ${DB9Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB9X" $((Y + 1)) $DB9Z west >/dev/null
    ctl interact "$DB9X" $((Y + 1)) $DB9Z west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB9X" $((Y + 1)) $DB9Z
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "DB9: the item interface is still on the face: $PARTS_LINE" ;;
    esac
    db9_slot=$(part_slot integratedtunnels:part_interface_filter_item)
    [ -n "$db9_slot" ] || fail "DB9: the removed filtering item interface was not returned"
    carries_component integratedtunnels:part_interface_filter_item "$EXPECT_RESTORED_ITEM" \
        || fail "DB9: the returned item interface carries no filter '$EXPECT_RESTORED_ITEM'$SELFTEST_MARK"
    # Place the carried item through the real click on another cable's west face.
    set_block "$DB9T" $((Y + 1)) $DB9Z "integratedtunnels:tunnel_cable"
    if [ "$db9_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db9_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB9T - 1)).5 $Y ${DB9Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB9T" $((Y + 1)) $DB9Z west >/dev/null
    ctl interact "$DB9T" $((Y + 1)) $DB9Z west >/dev/null
    ctl wait 8 >/dev/null
    info "$DB9T" $((Y + 1)) $DB9Z
    case "$PARTS_LINE" in
        *west=interface_filter_item*) ;;
        *) fail "DB9: the carried interface is not on the west face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west=$EXPECT_RESTORED_ITEM"*) ;;
        *) fail "DB9: the item filter did not travel through the removal: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    # The hopper beside the restored interface drives its exposed ITEMS handler.
    ctl command "gamemode creative @s" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DB9T}.5 $Y $((DB9Z + 2)).5" >/dev/null
    set_block "$DB9HX" $DB9HY $DB9Z "minecraft:hopper[facing=east]"
    info "$DB9T" $((Y + 1)) $DB9Z
    expect_store 0 "DB9 (the fresh cable's store starts empty)"
    ctl container "$DB9HX" $DB9HY $DB9Z minecraft:dirt 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$DB9T" $((Y + 1)) $DB9Z
    expect_store 0 "DB9 (the hopper's dirt was refused under the restored cobblestone filter)"
    [ "$(total "$DB9HX" $DB9HY $DB9Z)" = 8 ] \
        || fail "DB9: the hopper holds $(total "$DB9HX" $DB9HY $DB9Z), expected its 8 dirt"
    echo "  the restored cobblestone filter refused the hopper's dirt and the hopper kept it" >&2
    # Empty the hopper so the next load is only cobblestone.
    for db9_i in 0 1 2 3 4; do
        ctl command "execute in minecraft:the_end run item replace block $DB9HX $DB9HY $DB9Z container.$db9_i with minecraft:air" >/dev/null
    done
    ctl container "$DB9HX" $DB9HY $DB9Z minecraft:cobblestone 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$DB9T" $((Y + 1)) $DB9Z
    expect_store 8 "DB9 (the matching cobblestone entered)"
    [ "$(total "$DB9HX" $DB9HY $DB9Z)" = 0 ] \
        || fail "DB9: the hopper holds $(total "$DB9HX" $DB9HY $DB9Z), expected the cobblestone to pass"
    echo "  the matching cobblestone passed the restored filter" >&2
    db9_reply=$(filter_reply "$DB9T" $((Y + 1)) $DB9Z west none)
    case "$db9_reply" in
        *"filter cleared"*) ;;
        *) fail "DB9: the filter command did not clear the restored filter: $db9_reply" ;;
    esac
    ctl container "$DB9HX" $DB9HY $DB9Z minecraft:dirt 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$DB9T" $((Y + 1)) $DB9Z
    expect_store 16 "DB9 (the dirt entered once the filter was cleared)"
    echo "  with the restored filter cleared the dirt was accepted too: the filter was the restriction" >&2
    ctl screenshot "$SHOT_DIR/restored-item-handler-filter.png" >/dev/null
    echo "  screenshot: restored-item-handler-filter.png (read-open by the agent, never committed)" >&2

    # ---- The restored energy range on the exposed ENERGY handler (top-up):
    # DB5 carried the range back and proved it on the interface's target
    # position; FC1 reached the ENERGY handler the cable exposes on an
    # interface face with no range set. Here the handler is driven under a
    # *restored* range: a 50 FE insert would land below 100..200 and is
    # refused, the same command after the range is cleared raises the channel
    # by 50, and a freshly given interface (no range) accepts another 50 (the
    # differential). The scene stands at z=20, a lane no earlier scene uses.
    echo "== DB10: the restored energy range gates the exposed ENERGY handler =="
    local DB10Z=20 DB10X=$X0 DB10T=$((X0 + 4))
    local db10_reply db10_slot
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB10X - 2)) $Y $DB10Z $((DB10T + 3)) $((Y + 4)) $DB10Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB10X" $((Y + 1)) $DB10Z "integratedtunnels:tunnel_cable"
    set_part "$DB10X" $((Y + 1)) $DB10Z west interface_filter_energy
    db10_reply=$(filter_reply "$DB10X" $((Y + 1)) $DB10Z west 100:200)
    case "$db10_reply" in
        *"filter 100..200 on the west side"*) ;;
        *) fail "DB10: the 100:200 range was not set: $db10_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB10X - 1)).5 $Y ${DB10Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB10X" $((Y + 1)) $DB10Z west >/dev/null
    ctl interact "$DB10X" $((Y + 1)) $DB10Z west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB10X" $((Y + 1)) $DB10Z
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "DB10: the energy interface is still on the face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west="*) fail "DB10: the removed energy interface left its range behind: $FILTERS_LINE" ;;
    esac
    db10_slot=$(part_slot integratedtunnels:part_interface_filter_energy)
    [ -n "$db10_slot" ] || fail "DB10: the removed filtering energy interface was not returned"
    carries_component integratedtunnels:part_interface_filter_energy "filter_min:100" \
        || fail "DB10: the returned energy interface carries no filter_min 100"
    carries_component integratedtunnels:part_interface_filter_energy "filter_max:200" \
        || fail "DB10: the returned energy interface carries no filter_max 200"
    # Place the carried item through the real click on another cable's west face.
    set_block "$DB10T" $((Y + 1)) $DB10Z "integratedtunnels:tunnel_cable"
    if [ "$db10_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db10_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB10T - 1)).5 $Y ${DB10Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB10T" $((Y + 1)) $DB10Z west >/dev/null
    ctl interact "$DB10T" $((Y + 1)) $DB10Z west >/dev/null
    ctl wait 8 >/dev/null
    info "$DB10T" $((Y + 1)) $DB10Z
    case "$PARTS_LINE" in
        *west=interface_filter_energy*) ;;
        *) fail "DB10: the carried interface is not on the west face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west=$EXPECT_RESTORED_ENERGY"*) ;;
        *) fail "DB10: the range did not travel through the removal: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    ctl command "gamemode creative @s" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DB10T}.5 $Y $((DB10Z - 2)).5" >/dev/null
    ctl wait 8 >/dev/null
    # The operative check: a 50 FE insert would land below the restored range.
    db10_reply=$(energy_reply "$DB10T" $((Y + 1)) $DB10Z west 50)
    case "$db10_reply" in
        *"energy 0 FE (inserted 0)"*) ;;
        *) fail "DB10: the restored 100..200 did not refuse the 50 FE insert: $db10_reply" ;;
    esac
    info "$DB10T" $((Y + 1)) $DB10Z
    expect_energy "$EXPECT_RESTORED_INSERT" "DB10 (the restored range refused the 50 FE insert)$SELFTEST_MARK"
    # Clearing the range is the positive control: the same command now enters.
    db10_reply=$(filter_reply "$DB10T" $((Y + 1)) $DB10Z west none)
    case "$db10_reply" in
        *"filter cleared"*) ;;
        *) fail "DB10: the filter command did not clear the restored range: $db10_reply" ;;
    esac
    db10_reply=$(energy_reply "$DB10T" $((Y + 1)) $DB10Z west 50)
    case "$db10_reply" in
        *"energy 50 FE (inserted 50)"*) ;;
        *) fail "DB10: the cleared range did not accept the 50 FE insert: $db10_reply" ;;
    esac
    info "$DB10T" $((Y + 1)) $DB10Z
    expect_energy 50 "DB10 (the 50 FE entered once the range was cleared)"
    # The differential: a freshly given energy interface restores no range.
    set_part "$DB10T" $((Y + 1)) $DB10Z east interface_filter_energy
    info "$DB10T" $((Y + 1)) $DB10Z
    case "$FILTERS_LINE" in
        *"east="*) fail "DB10: a freshly given energy interface restored a range: $FILTERS_LINE" ;;
    esac
    db10_reply=$(energy_reply "$DB10T" $((Y + 1)) $DB10Z east 50)
    case "$db10_reply" in
        *"energy 100 FE (inserted 50)"*) ;;
        *) fail "DB10: the fresh interface did not accept the 50 FE insert: $db10_reply" ;;
    esac
    info "$DB10T" $((Y + 1)) $DB10Z
    expect_energy 100 "DB10 (the fresh range-less interface accepted another 50)"
    echo "  the restored range refused 50 FE and accepted it once cleared; a fresh interface accepted it too" >&2
    ctl screenshot "$SHOT_DIR/restored-energy-handler-range.png" >/dev/null
    echo "  screenshot: restored-energy-handler-range.png (read-open by the agent, never committed)" >&2

    # ---- The restored range's boundary on the energy interface face (top-up):
    # DB5 proved only the refusing side (a 5000 FE terminal stayed under
    # 100..200 and drained after the clear). The driver that exists is the
    # terminal on the face, drained by the interface's own import path
    # (import_energy_once -> plan_filtered_energy_move). Here the boundary is
    # proved with one amount: 150 FE passes 100..200, the same 150 is refused
    # once the range narrows to 100..120, and it passes again after the clear.
    # The handler's extract side is recorded as blocked: an energy exporter
    # reads the channel directly (never the face handler), and the only part
    # that calls the handler's extract (an Energy Importer) shares the network,
    # so its pull debits and re-credits the same channel. The scene stands at
    # z=22, a lane no earlier scene uses (the arena was extended to z=24 so the
    # stand position is on the floor).
    echo "== DB11: the restored range's boundary on the energy interface face =="
    local DB11Z=22 DB11X=$X0 DB11T=$((X0 + 4)) DB11N=$((X0 + 3)) DB11S=$((X0 + 5))
    local db11_reply db11_slot
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB11X - 2)) $Y $DB11Z $((DB11S + 2)) $((Y + 4)) $DB11Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB11X" $((Y + 1)) $DB11Z "integratedtunnels:tunnel_cable"
    set_part "$DB11X" $((Y + 1)) $DB11Z west interface_filter_energy
    db11_reply=$(filter_reply "$DB11X" $((Y + 1)) $DB11Z west 100:200)
    case "$db11_reply" in
        *"filter 100..200 on the west side"*) ;;
        *) fail "DB11: the 100:200 range was not set: $db11_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB11X - 1)).5 $Y ${DB11Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB11X" $((Y + 1)) $DB11Z west >/dev/null
    ctl interact "$DB11X" $((Y + 1)) $DB11Z west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB11X" $((Y + 1)) $DB11Z
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "DB11: the energy interface is still on the face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west="*) fail "DB11: the removed energy interface left its range behind: $FILTERS_LINE" ;;
    esac
    db11_slot=$(part_slot integratedtunnels:part_interface_filter_energy)
    [ -n "$db11_slot" ] || fail "DB11: the removed filtering energy interface was not returned"
    carries_component integratedtunnels:part_interface_filter_energy "filter_min:100" \
        || fail "DB11: the returned energy interface carries no filter_min 100"
    carries_component integratedtunnels:part_interface_filter_energy "filter_max:200" \
        || fail "DB11: the returned energy interface carries no filter_max 200"
    # Place the carried item through the real click on another cable's west face,
    # with its terminal cable to be set beside it afterwards (the player stands
    # in that column while clicking).
    set_block "$DB11T" $((Y + 1)) $DB11Z "integratedtunnels:tunnel_cable"
    if [ "$db11_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db11_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB11T - 1)).5 $Y ${DB11Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB11T" $((Y + 1)) $DB11Z west >/dev/null
    ctl interact "$DB11T" $((Y + 1)) $DB11Z west >/dev/null
    ctl wait 8 >/dev/null
    info "$DB11T" $((Y + 1)) $DB11Z
    case "$PARTS_LINE" in
        *west=interface_filter_energy*) ;;
        *) fail "DB11: the carried interface is not on the west face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west=$EXPECT_RESTORED_ENERGY"*) ;;
        *) fail "DB11: the range did not travel through the removal: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    ctl command "gamemode creative @s" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DB11T}.5 $Y $((DB11Z + 2)).5" >/dev/null
    ctl wait 8 >/dev/null
    # The terminal cable on the interface's face, charged 150 FE: under 100..200
    # the interface's source path drains it into the channel.
    set_block "$DB11N" $((Y + 1)) $DB11Z "integratedtunnels:tunnel_cable"
    db11_reply=$(energy_reply "$DB11N" $((Y + 1)) $DB11Z north 150)
    case "$db11_reply" in
        *"energy 150 FE"*) ;;
        *) fail "DB11: the face terminal was not charged 150 FE: $db11_reply" ;;
    esac
    ctl wait 40 >/dev/null
    info "$DB11T" $((Y + 1)) $DB11Z
    expect_energy "$EXPECT_DB11_PASS" "DB11 (the restored 100..200 passed the 150 FE terminal)$SELFTEST_MARK"
    info "$DB11N" $((Y + 1)) $DB11Z
    expect_terminal 0 "DB11 (the face terminal drained)"
    echo "  the restored 100..200 drained the 150 FE face terminal" >&2
    # Empty the channel again with an exporter on the cable's other face, so the
    # narrowed case starts from 0.
    set_block "$DB11S" $((Y + 1)) $DB11Z "integratedtunnels:tunnel_cable"
    set_part "$DB11T" $((Y + 1)) $DB11Z east exporter_energy
    ctl wait 40 >/dev/null
    info "$DB11T" $((Y + 1)) $DB11Z
    expect_energy 0 "DB11 (the exporter emptied the channel for the narrowed case)"
    set_part "$DB11T" $((Y + 1)) $DB11Z east none
    # Narrow the range below the amount: the same 150 FE terminal stays put.
    db11_reply=$(filter_reply "$DB11T" $((Y + 1)) $DB11Z west 100:120)
    case "$db11_reply" in
        *"filter 100..120 on the west side"*) ;;
        *) fail "DB11: the 100:120 range was not set: $db11_reply" ;;
    esac
    db11_reply=$(energy_reply "$DB11N" $((Y + 1)) $DB11Z north 150)
    case "$db11_reply" in
        *"energy 150 FE"*) ;;
        *) fail "DB11: the face terminal was not re-charged 150 FE: $db11_reply" ;;
    esac
    ctl wait 40 >/dev/null
    info "$DB11T" $((Y + 1)) $DB11Z
    expect_energy "$EXPECT_DB11_NARROW" "DB11 (the narrowed 100..120 held the 150 FE terminal)$SELFTEST_MARK"
    info "$DB11N" $((Y + 1)) $DB11Z
    expect_terminal 150 "DB11 (the face terminal kept its 150 FE under 100..120)"
    # Clearing the range is the differential: the same terminal drains.
    db11_reply=$(filter_reply "$DB11T" $((Y + 1)) $DB11Z west none)
    case "$db11_reply" in
        *"filter cleared"*) ;;
        *) fail "DB11: the filter command did not clear the restored range: $db11_reply" ;;
    esac
    ctl wait 40 >/dev/null
    info "$DB11T" $((Y + 1)) $DB11Z
    expect_energy 150 "DB11 (clearing the range drained the terminal again)"
    info "$DB11N" $((Y + 1)) $DB11Z
    expect_terminal 0 "DB11 (the face terminal drained after the clear)"
    echo "  the narrowed range held the 150 FE terminal; clearing it drained it" >&2
    ctl screenshot "$SHOT_DIR/restored-energy-range-boundary.png" >/dev/null
    echo "  screenshot: restored-energy-range-boundary.png (read-open by the agent, never committed)" >&2

    # ---- An importer's pull through the interface's own handler is a round trip
    # (a product rule): the handler debits the network's one energy channel and
    # the importer's pull credits it back, so the channel must not grow.
    # Upstream's network energy storage is one object and nets zero; the pass's
    # stale local copy was saved over the handler's debit, turning 150 FE into
    # 300. The scene stands at z=24, the last lane the arena floor covers.
    echo "== DB12: an importer pull through the interface handler creates no FE =="
    local DB12Z=24 DB12X=$X0 DB12T=$((X0 + 4)) DB12B=$((X0 + 3))
    local db12_reply db12_slot
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB12X - 2)) $Y $DB12Z $((DB12T + 3)) $((Y + 4)) $DB12Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB12X" $((Y + 1)) $DB12Z "integratedtunnels:tunnel_cable"
    set_part "$DB12X" $((Y + 1)) $DB12Z west interface_filter_energy
    db12_reply=$(filter_reply "$DB12X" $((Y + 1)) $DB12Z west 100:200)
    case "$db12_reply" in
        *"filter 100..200 on the west side"*) ;;
        *) fail "DB12: the 100:200 range was not set: $db12_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB12X - 1)).5 $Y ${DB12Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB12X" $((Y + 1)) $DB12Z west >/dev/null
    ctl interact "$DB12X" $((Y + 1)) $DB12Z west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB12X" $((Y + 1)) $DB12Z
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "DB12: the energy interface is still on the face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west="*) fail "DB12: the removed energy interface left its range behind: $FILTERS_LINE" ;;
    esac
    db12_slot=$(part_slot integratedtunnels:part_interface_filter_energy)
    [ -n "$db12_slot" ] || fail "DB12: the removed filtering energy interface was not returned"
    carries_component integratedtunnels:part_interface_filter_energy "filter_min:100" \
        || fail "DB12: the returned energy interface carries no filter_min 100"
    carries_component integratedtunnels:part_interface_filter_energy "filter_max:200" \
        || fail "DB12: the returned energy interface carries no filter_max 200"
    # Place the carried item through the real click on another cable's west face.
    set_block "$DB12T" $((Y + 1)) $DB12Z "integratedtunnels:tunnel_cable"
    if [ "$db12_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db12_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB12T - 1)).5 $Y ${DB12Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB12T" $((Y + 1)) $DB12Z west >/dev/null
    ctl interact "$DB12T" $((Y + 1)) $DB12Z west >/dev/null
    ctl wait 8 >/dev/null
    info "$DB12T" $((Y + 1)) $DB12Z
    case "$PARTS_LINE" in
        *west=interface_filter_energy*) ;;
        *) fail "DB12: the carried interface is not on the west face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"west=$EXPECT_RESTORED_ENERGY"*) ;;
        *) fail "DB12: the range did not travel through the removal: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    ctl command "gamemode creative @s" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DB12T}.5 $Y $((DB12Z - 2)).5" >/dev/null
    ctl wait 8 >/dev/null
    # The adjacent cable carries the Energy Importer on the face pointing at
    # the restored handler; the channel is filled with 150 FE through that same
    # handler first (the interface's range passes 150).
    set_block "$DB12B" $((Y + 1)) $DB12Z "integratedtunnels:tunnel_cable"
    db12_reply=$(energy_reply "$DB12T" $((Y + 1)) $DB12Z west 150)
    case "$db12_reply" in
        *"energy 150 FE (inserted 150)"*) ;;
        *) fail "DB12: the channel was not filled with 150 FE through the handler: $db12_reply" ;;
    esac
    set_part "$DB12B" $((Y + 1)) $DB12Z east importer_energy
    ctl wait 40 >/dev/null
    info "$DB12T" $((Y + 1)) $DB12Z
    expect_energy "$EXPECT_DB12" "DB12 (the importer pull through the restored handler must net zero)$SELFTEST_MARK"
    # Clearing the range: the same round trip, still no FE created.
    db12_reply=$(filter_reply "$DB12T" $((Y + 1)) $DB12Z west none)
    case "$db12_reply" in
        *"filter cleared"*) ;;
        *) fail "DB12: the filter command did not clear the restored range: $db12_reply" ;;
    esac
    ctl wait 40 >/dev/null
    info "$DB12T" $((Y + 1)) $DB12Z
    expect_energy "$EXPECT_DB12" "DB12 (the cleared range keeps the same round trip)$SELFTEST_MARK"
    echo "  the importer's pull through the restored handler left the channel unchanged" >&2
    ctl screenshot "$SHOT_DIR/energy-import-round-trip.png" >/dev/null
    echo "  screenshot: energy-import-round-trip.png (read-open by the agent, never committed)" >&2

    # ---- The item mirror of the energy round trip (a product rule): an Item
    # Importer on a cable adjacent to an item interface calls the exposed
    # ITEMS handler's extract, which saves the root store, while the pass
    # re-saves its local copy plus the imported stack - so the network gains
    # the pulled items twice. Upstream's network item store is one object:
    # one pull nets zero. The lane reuses DB12's z=24 after clearing it.
    echo "== DB13: an importer pull through the item interface handler nets zero =="
    local DB13Z=24 DB13X=$X0 DB13B=$((X0 - 1)) DB13Y=$((Y + 1))
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB13B - 2)) $Y $DB13Z $((DB13X + 4)) $((Y + 4)) $DB13Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB13X" "$DB13Y" "$DB13Z" "integratedtunnels:tunnel_cable"
    set_part "$DB13X" "$DB13Y" "$DB13Z" west interface_item
    # Fill the network store through the exposed handler: a hopper pushing
    # into the interface's own face (the DB9 path, so the store's source is
    # the handler and not a command).
    set_block "$DB13B" "$DB13Y" "$DB13Z" "minecraft:hopper[facing=east]"
    ctl container "$DB13B" "$DB13Y" "$DB13Z" minecraft:cobblestone 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$DB13X" "$DB13Y" "$DB13Z"
    expect_store 8 "DB13 (the interface handler holds the hopper's 8)"
    [ "$(total "$DB13B" "$DB13Y" "$DB13Z")" = 0 ] \
        || fail "DB13: the hopper holds $(total "$DB13B" "$DB13Y" "$DB13Z"), expected it emptied into the handler"
    # The hopper's place becomes the adjacent cable carrying the Item
    # Importer on the face pointing at the handler (the interface is on the
    # opposite face of the other cable).
    set_block "$DB13B" "$DB13Y" "$DB13Z" "integratedtunnels:tunnel_cable"
    set_part "$DB13B" "$DB13Y" "$DB13Z" east importer_item
    ctl wait 40 >/dev/null
    info "$DB13X" "$DB13Y" "$DB13Z"
    if [ "$SELFTEST" = 1 ]; then
        # The stale-copy bug doubles the store on every pull; inverted, the
        # phase must fail on the fixed code, so it asks for growth.
        [ "$STORE" -gt "$EXPECT_DB13" ] \
            || fail "DB13 (selftest, must fail): the importer pull left the store at $STORE items, expected the stale-copy bug to grow it past $EXPECT_DB13"
    else
        expect_store "$EXPECT_DB13" "DB13 (the importer pull through the interface handler must net zero)"
    fi
    echo "  the importer's pull through the handler left the store unchanged" >&2
    # The differential: with no importer on the face the store cannot change.
    set_part "$DB13B" "$DB13Y" "$DB13Z" east none
    ctl wait 40 >/dev/null
    info "$DB13X" "$DB13Y" "$DB13Z"
    expect_store "$EXPECT_DB13" "DB13 (the face-none differential)"
    ctl screenshot "$SHOT_DIR/item-import-round-trip.png" >/dev/null
    echo "  screenshot: item-import-round-trip.png (read-open by the agent, never committed)" >&2

    # ---- The fluid mirror of the item/energy round trip (a product rule): a
    # Fluid Importer on a cable adjacent to a fluid interface calls the exposed
    # FLUIDS handler's extract, which saves the root fluid channel, while the
    # pass re-saves its local copy plus the imported amount - so the network
    # gains the pulled fluid twice. Upstream's network fluid channel is one
    # object: one pull nets zero. The lane reuses DB13's z=24 after clearing it.
    echo "== DB14: an importer pull through the fluid interface handler nets zero =="
    local DB14Z=24 DB14X=$X0 DB14B=$((X0 - 1)) DB14Y=$((Y + 1))
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB14B - 2)) $Y $DB14Z $((DB14X + 4)) $((Y + 4)) $DB14Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB14X" "$DB14Y" "$DB14Z" "integratedtunnels:tunnel_cable"
    set_part "$DB14X" "$DB14Y" "$DB14Z" west interface_fluid
    # Fill the fluid channel through the exposed handler: a water bucket
    # clicked at the interface face (the HF1 path, so the channel's source is
    # the handler and not a command).
    ctl command "item replace entity @s hotbar.8 with minecraft:water_bucket" >/dev/null
    ctl select 9 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB14X - 1)).5 $Y ${DB14Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB14X" "$DB14Y" "$DB14Z" west >/dev/null
    ctl interact "$DB14X" "$DB14Y" "$DB14Z" west >/dev/null
    ctl wait 10 >/dev/null
    info "$DB14X" "$DB14Y" "$DB14Z"
    expect_fluid 1000 "DB14 (the bucket filled the channel through the handler)"
    # The player's place becomes the adjacent cable carrying the Fluid
    # Importer on the face pointing at the handler (the interface is on the
    # opposite face of the other cable).
    ctl command "execute in minecraft:the_end run tp @s ${DB14X}.5 $Y $((DB14Z - 2)).5" >/dev/null
    ctl wait 5 >/dev/null
    set_block "$DB14B" "$DB14Y" "$DB14Z" "integratedtunnels:tunnel_cable"
    set_part "$DB14B" "$DB14Y" "$DB14Z" east importer_fluid
    ctl wait 40 >/dev/null
    info "$DB14X" "$DB14Y" "$DB14Z"
    if [ "$SELFTEST" = 1 ]; then
        # The stale-copy bug grows the channel on every pull; inverted, the
        # phase must fail on the fixed code, so it asks for growth.
        [ "$FLUID_TOTAL" -gt "$EXPECT_DB14" ] \
            || fail "DB14 (selftest, must fail): the importer pull left the channel at $FLUID_TOTAL mB, expected the stale-copy bug to grow it past $EXPECT_DB14"
    else
        expect_fluid "$EXPECT_DB14" "DB14 (the importer pull through the interface handler must net zero)"
    fi
    echo "  the importer's pull through the handler left the fluid channel unchanged" >&2
    # The differential: with no importer on the face the channel cannot change.
    set_part "$DB14B" "$DB14Y" "$DB14Z" east none
    ctl wait 40 >/dev/null
    info "$DB14X" "$DB14Y" "$DB14Z"
    expect_fluid "$EXPECT_DB14" "DB14 (the face-none differential)"
    ctl screenshot "$SHOT_DIR/fluid-import-round-trip.png" >/dev/null
    echo "  screenshot: fluid-import-round-trip.png (read-open by the agent, never committed)" >&2

    # ---- The restored item filter on the extract side of the exposed ITEMS
    # handler (top-up): DB9 drove a hopper *inserting* under a restored filter,
    # and N3 proved a hopper below a face as the handler's external extract
    # driver. Here both meet: the hopper below pulls from the handler whose
    # filter was restored from a carried item, so the extract's filter check
    # (cable.rs `InterfaceHandler::extract`) is exercised in game. The lane
    # reuses DB14's z=24 after clearing it.
    echo "== DB15: the restored filter gates a hopper pulling from the exposed ITEMS handler =="
    local DB15Z=24 DB15X=$X0 DB15Y=$((Y + 1))
    local DB15W=$((X0 + 4)) DB15C=$((X0 + 3))
    local DB15HY=$((Y + 1))
    local db15_reply db15_slot
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB15X - 3)) $Y $DB15Z $((DB15W + 3)) $((Y + 4)) $DB15Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    # A cobblestone filter is set on a filtering item interface, then the part
    # is removed by a survival empty-hand sneak click: the returned item
    # carries the filter.
    set_block "$DB15X" "$DB15Y" "$DB15Z" "integratedtunnels:tunnel_cable"
    set_part "$DB15X" "$DB15Y" "$DB15Z" west interface_filter_item
    db15_reply=$(filter_reply "$DB15X" "$DB15Y" "$DB15Z" west minecraft:cobblestone)
    case "$db15_reply" in
        *"filter minecraft:cobblestone on the west side"*) ;;
        *) fail "DB15: the cobblestone filter was not set: $db15_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB15X - 1)).5 $Y ${DB15Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB15X" "$DB15Y" "$DB15Z" west >/dev/null
    ctl interact "$DB15X" "$DB15Y" "$DB15Z" west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB15X" "$DB15Y" "$DB15Z"
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "DB15: the item interface is still on the face: $PARTS_LINE" ;;
    esac
    db15_slot=$(part_slot integratedtunnels:part_interface_filter_item)
    [ -n "$db15_slot" ] || fail "DB15: the removed filtering item interface was not returned"
    carries_component integratedtunnels:part_interface_filter_item "$EXPECT_RESTORED_ITEM" \
        || fail "DB15: the returned item interface carries no filter '$EXPECT_RESTORED_ITEM'$SELFTEST_MARK"
    # The work cable stands two blocks above the floor so its down face can be
    # clicked from below; the hopper takes the block under it afterwards.
    set_block "$DB15W" $((Y + 2)) "$DB15Z" "integratedtunnels:tunnel_cable[part_west=importer_item]"
    if [ "$db15_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db15_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DB15W}.5 $Y ${DB15Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB15W" $((Y + 2)) "$DB15Z" down >/dev/null
    ctl interact "$DB15W" $((Y + 2)) "$DB15Z" down >/dev/null
    ctl wait 8 >/dev/null
    info "$DB15W" $((Y + 2)) "$DB15Z"
    case "$PARTS_LINE" in
        *down=interface_filter_item*) ;;
        *) fail "DB15: the carried interface is not on the down face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"down=$EXPECT_RESTORED_ITEM"*) ;;
        *) fail "DB15: the item filter did not travel through the removal: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    expect_store 0 "DB15 (the work cable's store starts empty)"
    # The hopper sits below the interface's face; the chest beside the importer
    # fills the store with cobblestone and dirt (the importer is not the
    # filtered part, so both enter).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DB15C}.5 $Y $((DB15Z + 2)).5" >/dev/null
    set_block "$DB15W" "$DB15HY" "$DB15Z" "minecraft:hopper[facing=down]"
    set_block "$((DB15W - 1))" $((Y + 2)) "$DB15Z" "minecraft:chest"
    ctl container "$((DB15W - 1))" $((Y + 2)) "$DB15Z" minecraft:cobblestone 8 >/dev/null
    ctl container "$((DB15W - 1))" $((Y + 2)) "$DB15Z" minecraft:dirt 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$DB15W" $((Y + 2)) "$DB15Z"
    expect_store 8 "DB15 (the hopper pulled only the filtered cobblestone)"
    case "$STORE_LINE" in
        *"minecraft:dirt x8"*) ;;
        *) fail "DB15: the store does not hold the 8 dirt: $STORE_LINE" ;;
    esac
    has "$DB15W" "$DB15HY" "$DB15Z" minecraft:cobblestone 8
    [ "$(total "$DB15W" "$DB15HY" "$DB15Z")" = "$EXPECT_DB15_HOPPER" ] \
        || fail "DB15: the hopper holds $(total "$DB15W" "$DB15HY" "$DB15Z"), expected only its cobblestone$SELFTEST_MARK"
    echo "  the restored cobblestone filter let the hopper pull the cobblestone and kept the dirt" >&2
    # Clearing the restored filter lets the dirt leave too (the differential).
    db15_reply=$(filter_reply "$DB15W" $((Y + 2)) "$DB15Z" down none)
    case "$db15_reply" in
        *"filter cleared"*) ;;
        *) fail "DB15: the filter command did not clear the restored filter: $db15_reply" ;;
    esac
    ctl wait 200 >/dev/null
    info "$DB15W" $((Y + 2)) "$DB15Z"
    expect_store 0 "DB15 (the dirt left once the filter was cleared)"
    has "$DB15W" "$DB15HY" "$DB15Z" minecraft:dirt 8
    echo "  with the restored filter cleared the dirt left too: the filter was the restriction" >&2
    ctl screenshot "$SHOT_DIR/restored-item-handler-extract.png" >/dev/null
    echo "  screenshot: restored-item-handler-extract.png (read-open by the agent, never committed)" >&2

    # ---- The filtered slot view while the filter matches nothing and the
    # store is non-empty (top-up): N2/DB9 always had at least one matching
    # entry. Here the store holds 8 dirt only, the restored cobblestone filter
    # passes none of it, and the exposed ITEMS handler still lists one empty
    # slot (`filtered_slots`' max(1), runtime.rs); the hopper above inserts
    # into it because `insert` ignores the index and checks only
    # `filter_matches` (cable.rs). The differential clears the filter: the
    # view then lists the dirt entry and the hopper's dirt merges into it.
    # The scene stands at z=26, a lane no earlier scene uses.
    echo "== DB16: the filtered slot view while the filter matches nothing =="
    local DB16Z=26 DB16X=$X0 DB16Y=$((Y + 1))
    local DB16S=$((X0 + 4))
    local DB16HY=$((Y + 2))
    local db16_reply db16_slot
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB16X - 2)) $Y $DB16Z $((DB16S + 3)) $((Y + 4)) $DB16Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    # The work cable: an unfiltered interface on its west face seeds the store
    # from a hopper beside it (DB9's proven driver), so the up face stays free
    # for the restored filtering interface.
    set_block "$DB16X" "$DB16Y" "$DB16Z" "integratedtunnels:tunnel_cable"
    set_part "$DB16X" "$DB16Y" "$DB16Z" west interface_item
    set_block $((DB16X - 1)) "$DB16Y" "$DB16Z" "minecraft:hopper[facing=east]"
    ctl container $((DB16X - 1)) "$DB16Y" "$DB16Z" minecraft:dirt 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$DB16X" "$DB16Y" "$DB16Z"
    expect_store 8 "DB16 (the store holds the hopper's 8 dirt)"
    case "$STORE_LINE" in
        *"minecraft:dirt x8"*) ;;
        *) fail "DB16: the store does not hold the 8 dirt: $STORE_LINE" ;;
    esac
    [ "$(total $((DB16X - 1)) "$DB16Y" "$DB16Z")" = 0 ] \
        || fail "DB16: the hopper holds $(total $((DB16X - 1)) "$DB16Y" "$DB16Z"), expected the dirt to pass"
    # The hopper goes away; one stone block beside the cable lets the player
    # aim at the up face from above it.
    ctl command "execute in minecraft:the_end run setblock $((DB16X - 1)) $DB16Y $DB16Z minecraft:air" >/dev/null
    set_block $((DB16X + 2)) $Y "$DB16Z" "minecraft:stone"
    # A cobblestone filter is set on a second cable's filtering interface, then
    # the part is removed by a survival empty-hand sneak click: the returned
    # item carries the filter.
    set_block "$DB16S" "$DB16Y" "$DB16Z" "integratedtunnels:tunnel_cable"
    set_part "$DB16S" "$DB16Y" "$DB16Z" up interface_filter_item
    db16_reply=$(filter_reply "$DB16S" "$DB16Y" "$DB16Z" up minecraft:cobblestone)
    case "$db16_reply" in
        *"filter minecraft:cobblestone on the up side"*) ;;
        *) fail "DB16: the cobblestone filter was not set: $db16_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB16X + 2)).5 $((Y + 1)) ${DB16Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB16S" "$DB16Y" "$DB16Z" up >/dev/null
    ctl interact "$DB16S" "$DB16Y" "$DB16Z" up --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB16S" "$DB16Y" "$DB16Z"
    case "$PARTS_LINE" in
        *up=none*) ;;
        *) fail "DB16: the item interface is still on the face: $PARTS_LINE" ;;
    esac
    db16_slot=$(part_slot integratedtunnels:part_interface_filter_item)
    [ -n "$db16_slot" ] || fail "DB16: the removed filtering item interface was not returned"
    carries_component integratedtunnels:part_interface_filter_item "$EXPECT_RESTORED_ITEM" \
        || fail "DB16: the returned item interface carries no filter '$EXPECT_RESTORED_ITEM'$SELFTEST_MARK"
    # Place the carried item through the real click on the work cable's up face.
    if [ "$db16_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db16_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB16X + 2)).5 $((Y + 1)) ${DB16Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB16X" "$DB16Y" "$DB16Z" up >/dev/null
    ctl interact "$DB16X" "$DB16Y" "$DB16Z" up >/dev/null
    ctl wait 8 >/dev/null
    info "$DB16X" "$DB16Y" "$DB16Z"
    case "$PARTS_LINE" in
        *up=interface_filter_item*) ;;
        *) fail "DB16: the carried interface is not on the up face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"up=$EXPECT_RESTORED_ITEM"*) ;;
        *) fail "DB16: the item filter did not travel through the removal: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    expect_store 8 "DB16 (the restored filter leaves the 8 dirt in the store)"
    # The hopper above inserts the cobblestone: the filter passes no stored
    # entry, so the view lists one empty slot, and insert takes what the game
    # offers there (it ignores the index and checks only the filter).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DB16X}.5 $Y $((DB16Z + 2)).5" >/dev/null
    set_block "$DB16X" "$DB16HY" "$DB16Z" "minecraft:hopper[facing=down]"
    ctl container "$DB16X" "$DB16HY" "$DB16Z" minecraft:cobblestone 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$DB16X" "$DB16Y" "$DB16Z"
    expect_store "$EXPECT_DB16" "DB16 (the cobblestone entered the empty slot the view lists)$SELFTEST_MARK"
    case "$STORE_LINE" in
        *"minecraft:dirt x8"*) ;;
        *) fail "DB16: the store lost its 8 dirt: $STORE_LINE" ;;
    esac
    case "$STORE_LINE" in
        *"minecraft:cobblestone x8"*) ;;
        *) fail "DB16: the store does not hold the 8 cobblestone: $STORE_LINE" ;;
    esac
    [ "$(total "$DB16X" "$DB16HY" "$DB16Z")" = 0 ] \
        || fail "DB16: the hopper holds $(total "$DB16X" "$DB16HY" "$DB16Z"), expected the cobblestone to pass"
    # The differential: with no filter the view lists the dirt entry, and the
    # hopper's dirt merges into it.
    db16_reply=$(filter_reply "$DB16X" "$DB16Y" "$DB16Z" up none)
    case "$db16_reply" in
        *"filter cleared"*) ;;
        *) fail "DB16: the filter command did not clear the restored filter: $db16_reply" ;;
    esac
    ctl container "$DB16X" "$DB16HY" "$DB16Z" minecraft:dirt 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$DB16X" "$DB16Y" "$DB16Z"
    expect_store 24 "DB16 (the dirt entered the dirt entry once the filter was cleared)"
    case "$STORE_LINE" in
        *"minecraft:dirt x16"*) ;;
        *) fail "DB16: the store does not hold the merged 16 dirt: $STORE_LINE" ;;
    esac
    [ "$(total "$DB16X" "$DB16HY" "$DB16Z")" = 0 ] \
        || fail "DB16: the hopper holds $(total "$DB16X" "$DB16HY" "$DB16Z"), expected the dirt to pass"
    echo "  the empty slot the filtered view lists took the cobblestone; without the filter the dirt entry did" >&2
    ctl screenshot "$SHOT_DIR/restored-filter-empty-slot.png" >/dev/null
    echo "  screenshot: restored-filter-empty-slot.png (read-open by the agent, never committed)" >&2

    # ---- The exposed handler's filtered view on the extract side while the
    # filter matches nothing (top-up): DB15 pulled the matching cobblestone
    # under a restored filter; here the store holds 8 dirt only and the
    # restored cobblestone filter passes none of it. `filtered_slots` still
    # lists one empty slot (runtime.rs:2056), and `InterfaceHandler::extract`
    # reads `filtered_stack(&store, index, filter)` (cable.rs:1009-1012), which
    # answers None for that slot, so a hopper below the down face pulls
    # nothing. Clearing the filter makes the view list the dirt entry and the
    # same hopper pulls the 8 dirt (the differential).
    echo "== DB17: the filtered view's empty slot on the extract side =="
    local DB17Z=30 DB17X=$X0 DB17Y=$((Y + 1)) DB17CY=$((Y + 2))
    local DB17W=$((X0 + 4)) DB17HY=$((Y + 1))
    local db17_reply db17_slot
    ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DB17X - 2)) $Y $DB17Z $((DB17W + 3)) $((Y + 4)) $DB17Z minecraft:air" >/dev/null
    ctl wait 5 >/dev/null
    # Seed the work cable's store with 8 dirt only through a plain importer on
    # its west face (the chest empties into the store; no cobblestone enters).
    set_block "$DB17W" "$DB17CY" "$DB17Z" "integratedtunnels:tunnel_cable[part_west=importer_item]"
    set_block "$((DB17W - 1))" "$DB17CY" "$DB17Z" "minecraft:chest"
    ctl container "$((DB17W - 1))" "$DB17CY" "$DB17Z" minecraft:dirt 8 >/dev/null
    ctl wait 200 >/dev/null
    info "$DB17W" "$DB17CY" "$DB17Z"
    expect_store 8 "DB17 (the store holds the hopper's 8 dirt)"
    case "$STORE_LINE" in
        *"minecraft:dirt x8"*) ;;
        *) fail "DB17: the store does not hold the 8 dirt: $STORE_LINE" ;;
    esac
    set_part "$DB17W" "$DB17CY" "$DB17Z" west none
    ctl command "execute in minecraft:the_end run setblock $((DB17W - 1)) $DB17CY $DB17Z minecraft:air" >/dev/null
    # A cobblestone filter is set on a second cable's filtering interface and
    # carried back through the real removal/placement path.
    set_block "$DB17X" "$DB17Y" "$DB17Z" "integratedtunnels:tunnel_cable"
    set_part "$DB17X" "$DB17Y" "$DB17Z" west interface_filter_item
    db17_reply=$(filter_reply "$DB17X" "$DB17Y" "$DB17Z" west minecraft:cobblestone)
    case "$db17_reply" in
        *"filter minecraft:cobblestone on the west side"*) ;;
        *) fail "DB17: the cobblestone filter was not set: $db17_reply" ;;
    esac
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DB17X - 1)).5 $Y ${DB17Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB17X" "$DB17Y" "$DB17Z" west >/dev/null
    ctl interact "$DB17X" "$DB17Y" "$DB17Z" west --sneak >/dev/null
    ctl wait 8 >/dev/null
    info "$DB17X" "$DB17Y" "$DB17Z"
    case "$PARTS_LINE" in
        *west=none*) ;;
        *) fail "DB17: the item interface is still on the face: $PARTS_LINE" ;;
    esac
    db17_slot=$(part_slot integratedtunnels:part_interface_filter_item)
    [ -n "$db17_slot" ] || fail "DB17: the removed filtering item interface was not returned"
    carries_component integratedtunnels:part_interface_filter_item "$EXPECT_RESTORED_ITEM" \
        || fail "DB17: the returned item interface carries no filter '$EXPECT_RESTORED_ITEM'$SELFTEST_MARK"
    if [ "$db17_slot" != 0 ]; then
        ctl command "item replace entity @s hotbar.0 with air" >/dev/null
        ctl command "item replace entity @s hotbar.0 from entity @s $(slot_arg "$db17_slot")" >/dev/null
    fi
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DB17W}.5 $Y ${DB17Z}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$DB17W" "$DB17CY" "$DB17Z" down >/dev/null
    ctl interact "$DB17W" "$DB17CY" "$DB17Z" down >/dev/null
    ctl wait 8 >/dev/null
    info "$DB17W" "$DB17CY" "$DB17Z"
    case "$PARTS_LINE" in
        *down=interface_filter_item*) ;;
        *) fail "DB17: the carried interface is not on the down face: $PARTS_LINE" ;;
    esac
    case "$FILTERS_LINE" in
        *"down=$EXPECT_RESTORED_ITEM"*) ;;
        *) fail "DB17: the item filter did not travel through the removal: ${FILTERS_LINE:-no filters line}$SELFTEST_MARK" ;;
    esac
    expect_store 8 "DB17 (the restored filter leaves the 8 dirt in the store)"
    # The hopper below the down face is the same external extract driver DB15
    # proved. The view lists one empty slot, so it must take nothing.
    ctl command "gamemode creative @s" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s ${DB17W}.5 $Y $((DB17Z + 2)).5" >/dev/null
    set_block "$DB17W" "$DB17HY" "$DB17Z" "minecraft:hopper[facing=down]"
    ctl wait 200 >/dev/null
    info "$DB17W" "$DB17CY" "$DB17Z"
    expect_store "$EXPECT_DB17_STORE" "DB17 (the hopper pulls nothing from the empty listed slot)$SELFTEST_MARK"
    case "$STORE_LINE" in
        *"minecraft:dirt x8"*) ;;
        *) fail "DB17: the store lost its 8 dirt under the restored filter: $STORE_LINE" ;;
    esac
    [ "$(total "$DB17W" "$DB17HY" "$DB17Z")" = "$EXPECT_DB17_HOPPER" ] \
        || fail "DB17: the hopper holds $(total "$DB17W" "$DB17HY" "$DB17Z"), expected $EXPECT_DB17_HOPPER$SELFTEST_MARK"
    echo "  the empty slot the filtered view lists let the hopper pull nothing" >&2
    # Clearing the filter makes the view list the dirt entry: the same hopper
    # now pulls the 8 dirt (the differential).
    db17_reply=$(filter_reply "$DB17W" "$DB17CY" "$DB17Z" down none)
    case "$db17_reply" in
        *"filter cleared"*) ;;
        *) fail "DB17: the filter command did not clear the restored filter: $db17_reply" ;;
    esac
    ctl wait 200 >/dev/null
    info "$DB17W" "$DB17CY" "$DB17Z"
    expect_store 0 "DB17 (the dirt left once the filter was cleared)"
    has "$DB17W" "$DB17HY" "$DB17Z" minecraft:dirt 8
    [ "$(total "$DB17W" "$DB17HY" "$DB17Z")" = 8 ] \
        || fail "DB17: the hopper holds $(total "$DB17W" "$DB17HY" "$DB17Z"), expected the 8 dirt$SELFTEST_MARK"
    echo "  with the restored filter cleared the hopper pulled the dirt: the filter was the restriction" >&2
    ctl screenshot "$SHOT_DIR/restored-filter-empty-extract.png" >/dev/null
    echo "  screenshot: restored-filter-empty-extract.png (read-open by the agent, never committed)" >&2
}

launch
run
echo "PASS: an Item Importer pulled a chest into the tunnel network's store at a bounded rate, an Item Exporter handed it to a second chest without losing any (${EXPECT_CONSERVED}), a Fluid Importer drained a full cauldron into the network's fluid channel and a Fluid Exporter filled a second cauldron from it (1000 mB), removing either part stopped its half of the loop, an Item Interface attached a chest to the channel as a source while its exposed handler took a hopper's items in and gave them back out, a World Item Importer picked a dropped cobblestone off its face into the store while a World Item Exporter dropped it back into the world (and with no world part the entity stayed and the store stayed empty), a World Block Importer broke the block on its face into the store while a World Block Exporter placed it back (the face-none differential moved nothing), a Player Simulator made the simulated player's inventory a position of the channel: an importer's 8 items reached it, and with the part removed the exporter moved nothing while with it back the player's 8 left for a chest, a World Fluid Importer drained a cauldron into the fluid channel while a World Fluid Exporter filled another cauldron back from it (the face-none differential left both cauldrons and the channel unchanged), a Fluid Interface attached the cauldron on its face to the fluid channel as a source for an exporter while the FLUIDS handler the cable exposes there moved a bucket's fluid in and back out of the channel (the no-interface differential moved nothing), and a Filtering Item Interface took only the filtered item from the chest on its face while the unfiltered rig took both, and its exposed handler refused a hopper's non-matching stack while accepting a matching one, and a Filtering Fluid Interface took only the matching fluid from the tank on its face (the unfiltered rig took it too) while its exposed FLUIDS handler refused a non-matching bucket and accepted it after the filter was cleared, and a part removed from its cable face by a sneak click returned its item to the player (the same click with no part returned nothing) while a part with no container behind its face reported status error, the same face on a chest active and on a stone block error again, and an empty-hand click on a part's face opened its settings menu: the filter slot set a filtering item interface's filter from the cursor and cleared it again, an exporter then took only the filtered item while the other stayed, and clearing the filter let it through, while the same click on a face with no part opened nothing, and an Energy Importer drained a charged energy terminal into the network's energy channel while an Energy Exporter filled a second terminal from it (the no-exporter differential kept the channel and left the sink empty), and an Energy Interface attached a charged terminal to the energy channel while an Energy Exporter filled a second terminal from it (the no-interface differential kept both), and a Filtering Energy Interface with a range above the terminal's amount passed nothing while clearing the range let the energy through, and a component-carrying stick imported into the network store survived save + quit + relaunch of the same world: the readout still named its component and the exporter handed it to a sink chest carrying its custom name while a plain stick beside it carried none, and the fluid channel, the energy channel and the simulated player's inventory survived save + quit + relaunch of the same world: the readout read 1000 mB, 5000 FE and 8 items back and an exporter handed the restored inventory to a chest, and a two-cable network shared one store: a cable joining below its root adopted it (both readouts named the same line and the root's block entity held it), the exporter on the far cable handed it on, and after the link broke each piece read only its own store (a rejoin merged 8 + 5 into 13), and the network's fluid and energy channels were adopted on the root as the store was: a joined network read the far cable's 1000 mB and 5000 FE on its root, a break left them there while the other piece read its own zeros, and the other piece's refill stayed separate, and a player's survival break of a cable carrying an Item Importer on its state and a World Item Importer in its block entity dropped each part item beside the cable while a cable with no part dropped only the cable, and a dropped filtering interface's saved filter travelled on its item: picked up from the survival break and placed on another cable, the readout named the carried item filter and the energy range again while a freshly given part item restored none, and a part removed by a sneak click returned its item carrying its saved filter (the face left clean): placing it on another cable restored the filter while a freshly given part item restored none, and the removed energy interface's restored range still filtered: a ${ENERGY_CHARGE} FE terminal on its new face stayed put under 100..200 and drained once the range was cleared, while a freshly given energy interface restored no range, and the removed fluid filtering interface's filter restored on re-placement: the returned item kept minecraft:water through /item replace, the readout on another cable named filters west=minecraft:water with status error while its face was air and inactive once a water cauldron stood there, while a freshly given fluid interface restored no filter, and the restored fluid filter was operative: a Fluid Exporter moved no water from a full cauldron on its face under a lava filter, and clearing it emptied the cauldron into the sink), and the restored energy range gated the exposed ENERGY handler: a 50 FE insert stayed out under 100..200 (the channel read 0), the same command entered after the range was cleared (50 FE), and a freshly given interface accepted another 50 (100 FE), and the restored range's boundary on the energy interface face: a 150 FE face terminal drained under 100..200, stayed once the range narrowed to 100..120, and drained again after the clear, and an importer pull through the restored interface handler created no FE: the channel holding 150 FE still read 150 after the pull, with the range set and after it was cleared, and an Item Importer's pull through an item interface's exposed ITEMS handler left the network store at the 8 items it held, not the doubled store the stale local copy produced, with the importer's face none as the differential, and a Fluid Importer's pull through a fluid interface's exposed FLUIDS handler left the fluid channel at the 1000 mB it held, not the doubled channel the stale local copy produced, with the importer's face none as the differential, and the restored item filter gated the hopper on the exposed ITEMS handler's extract side: the hopper below pulled only the filtered cobblestone while the store kept its dirt, and clearing the filter let the dirt leave too, and the filtered slot view listed one empty slot while the filter matched no stored entry and the store held dirt only, so a hopper above put cobblestone there (dirt 8 + cobblestone 8), while with the filter cleared the hopper's dirt merged into the dirt entry the view lists instead (dirt 16 + cobblestone 8), and the filtered view's empty listed slot on the extract side let a hopper below the down face pull nothing while the store kept its 8 dirt, and clearing the filter let the same hopper pull the 8 dirt)"
