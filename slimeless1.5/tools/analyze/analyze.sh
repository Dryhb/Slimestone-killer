#!/bin/sh
# Regenerate every number in ../ENGINE_18GT.md (needs gcc, gdb, python3).  Output: tools/out/
set -e
cd "$(dirname "$0")/.."
OUT=out; mkdir -p $OUT
D=../source_understood/V1_5_18gtEngineStartTimings
sh build.sh
gcc -O0 -g -ffp-contract=off -Wno-unused-function -DBX=96 -DBY=96 -DBZ=192 -o $OUT/run_g run.c -lm
TRACE_OUT=$OUT/events.jsonl TRACE_ARGS="$D/start.txt 420 $D/push.txt" gdb -q -batch -x analyze/trace_gdb.py $OUT/run_g > /dev/null 2>&1
./run $D/start.txt 420 $D/push.txt > $OUT/frames.txt
python3 -I analyze/deps.py $OUT/events.jsonl $OUT/deps.json
python3 -I analyze/lanes.py $OUT > $OUT/lanes.txt
python3 -I analyze/loops.py $OUT > $OUT/loops.txt
python3 -I analyze/strokes.py $OUT > ../ENGINE_18GT_strokes.txt
python3 -I analyze/cut_check.py $OUT > $OUT/cut_check.txt
echo "wrote ../ENGINE_18GT_strokes.txt $OUT/lanes.txt $OUT/loops.txt $OUT/cut_check.txt"
