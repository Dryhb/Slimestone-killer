#!/bin/sh
# feas.sh drop candidate...: can any colouring give every due stroke the right power? (hsearch FEAS)
cd "$(dirname "$0")"; D=../../source_understood/V1_5_18gtEngineStartTimings; O=../out; drop=$1; shift
for c; do echo "== $c"; FEAS=1 $O/hsearch $D/start.txt $D/push.txt $O/model.txt $drop 1 0 /dev/null $c; done
