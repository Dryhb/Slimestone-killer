#!/bin/sh
# report.sh drop candidate...: the failing strokes of each candidate (hsearch REPORT)
cd "$(dirname "$0")"; D=../../source_understood/V1_5_18gtEngineStartTimings; O=../out; drop=$1; shift
for c; do echo "== $c"; REPORT=1 $O/hsearch $D/start.txt $D/push.txt $O/model.txt $drop 1 0 /dev/null $c; done
