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
#
# SELFTEST=1 flips phase B's conservation total, phase N1's interface total,
# phase P1's player count, phase HF1's fluid total, phase FF1's filtered
# count, phase FFF5's filtered fluid total, phase R1's returned part
# count, phase S2's screened stick count, phase NB4's sink terminal
# count and phase EB3's sink terminal count (they must FAIL), proving the
# scenario can fail.
set -Eeuo pipefail
export LC_ALL=C
[ -z "${IT_DEBUG:-}" ] || set -x

SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
PIN_BIN=$CLONE/ports/_shared/bin/horizon-11cd443
CTL=${CTL:-$PIN_BIN/horizon-ctl}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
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
    # FFF3 and its bucket click hit a dead screen).
    ctl command "execute in minecraft:the_end run fill $((X0 - 8)) 100 -36 $((X0 + 12)) 100 14 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run fill $((X0 - 8)) $Y -36 $((X0 + 12)) 108 14 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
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
    # so a table 26.3 could not read would show as an empty result, not as green JSON.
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

    echo "== S0: an empty-hand click on a part's face opens its settings menu =="
    # No key from the removal phases may stay held: a held shift would make the
    # click a sneak click (which removes the part instead of opening its menu).
    ctl release >/dev/null
    ctl command "gamemode survival @s" >/dev/null
    ctl command "clear @s" >/dev/null
    set_block "$SX" $((Y + 1)) $SZ "integratedtunnels:tunnel_cable"
    set_part "$SX" $((Y + 1)) $SZ west interface_filter_item
    ctl command "execute in minecraft:the_end run tp @s ${SPART}.5 $Y ${SZ}.5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at-block "$SX" $((Y + 1)) $SZ west >/dev/null
    ctl interact "$SX" $((Y + 1)) $SZ west >/dev/null
    if ! wait_for_title; then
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

    echo "== S1: the filter slot sets the filter from the cursor, and an empty cursor clears it =="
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
    ctl close >/dev/null
    ctl wait 6 >/dev/null

    echo "== S2: the filter lets only the filtered item through the exporter =="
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
    filter_reply "$SX" $((Y + 1)) $SZ west none >/dev/null
    ctl wait 80 >/dev/null
    info "$SX" $((Y + 1)) $SZ
    has "$SSINK" $((Y + 1)) $SZ minecraft:cobblestone 16
    [ "$(total "$SPART" $((Y + 1)) $SZ)" = 0 ] \
        || fail "S3: the interface chest still holds $(total "$SPART" $((Y + 1)) $SZ) items after the filter was cleared"

    echo "== S4: an empty-hand click on a face with no part opens nothing =="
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
}

launch
run
echo "PASS: an Item Importer pulled a chest into the tunnel network's store at a bounded rate, an Item Exporter handed it to a second chest without losing any (${EXPECT_CONSERVED}), a Fluid Importer drained a full cauldron into the network's fluid channel and a Fluid Exporter filled a second cauldron from it (1000 mB), removing either part stopped its half of the loop, an Item Interface attached a chest to the channel as a source while its exposed handler took a hopper's items in and gave them back out, a World Item Importer picked a dropped cobblestone off its face into the store while a World Item Exporter dropped it back into the world (and with no world part the entity stayed and the store stayed empty), a World Block Importer broke the block on its face into the store while a World Block Exporter placed it back (the face-none differential moved nothing), a Player Simulator made the simulated player's inventory a position of the channel: an importer's 8 items reached it, and with the part removed the exporter moved nothing while with it back the player's 8 left for a chest, a World Fluid Importer drained a cauldron into the fluid channel while a World Fluid Exporter filled another cauldron back from it (the face-none differential left both cauldrons and the channel unchanged), a Fluid Interface attached the cauldron on its face to the fluid channel as a source for an exporter while the FLUIDS handler the cable exposes there moved a bucket's fluid in and back out of the channel (the no-interface differential moved nothing), and a Filtering Item Interface took only the filtered item from the chest on its face while the unfiltered rig took both, and its exposed handler refused a hopper's non-matching stack while accepting a matching one, and a Filtering Fluid Interface took only the matching fluid from the tank on its face (the unfiltered rig took it too) while its exposed FLUIDS handler refused a non-matching bucket and accepted it after the filter was cleared, and a part removed from its cable face by a sneak click returned its item to the player (the same click with no part returned nothing) while a part with no container behind its face reported status error, the same face on a chest active and on a stone block error again, and an empty-hand click on a part's face opened its settings menu: the filter slot set a filtering item interface's filter from the cursor and cleared it again, an exporter then took only the filtered item while the other stayed, and clearing the filter let it through, while the same click on a face with no part opened nothing, and an Energy Importer drained a charged energy terminal into the network's energy channel while an Energy Exporter filled a second terminal from it (the no-exporter differential kept the channel and left the sink empty), and an Energy Interface attached a charged terminal to the energy channel while an Energy Exporter filled a second terminal from it (the no-interface differential kept both), and a Filtering Energy Interface with a range above the terminal's amount passed nothing while clearing the range let the energy through)"
