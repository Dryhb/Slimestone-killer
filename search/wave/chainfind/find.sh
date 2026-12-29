#!/bin/bash
# find.sh BIN MOVES SHIFT DY DZ LIMIT GENERATE_SECONDS WALK_SECONDS SEED OUT
# First layers that are right in one slot (OUT.paper), then a walk from those, judged by the engine (OUT.run). At most 6 cores.
# SHIFT, DY, DZ: where the next (later) layer sits at rest. Pingu's backward4: 4 -1 -1 1 12. Forward: 4 2 0 1 16.
bin=$1; shift; export EARLY=0 BOX=62; out=$9
GATE=-1 LONG=${LONG:-20} HOT=${HOT:-14} COLD=${COLD:-3} taskset -c 0-5 nice -n 10 "$bin" $1 $2 $3 $4 $5 $6 $8 "$out" | tail -1
[ -f "$out.paper" ] && CLIMB="$out.paper" taskset -c 0-5 nice -n 10 "$bin" $1 $2 $3 $4 $5 $7 $8 "$out.run" | tail -2
