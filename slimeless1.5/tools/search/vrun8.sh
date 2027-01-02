#!/bin/sh
# vrun8.sh seconds tag start...: 8 timetable searches (vsearch.c), cores 0-7, wait G dropped
cd "$(dirname "$0")" && python3 gen_vsearch.py && sh build.sh vsearch && mkdir -p ../out/search
D=../../source_understood/V1_5_18gtEngineStartTimings; O=../out; secs=$1; tag=$2; shift 2; n=0
for start; do
  taskset -c $n nice $O/vsearch $D/start.txt $D/push.txt $O/model.txt 1 $((n+41)) $secs $O/search/${tag}_$n.txt $start > $O/search/${tag}_$n.log &
  n=$((n+1))
done; wait
for n in 0 1 2 3 4 5 6 7; do echo "seed $n: $(head -1 $O/search/${tag}_$n.txt) | $(tail -1 $O/search/${tag}_$n.log)"; done
