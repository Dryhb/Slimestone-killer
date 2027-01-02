#!/bin/sh
# build.sh name: name.c -> ../out/name (a small box, so that states are quick to copy)
cd "$(dirname "$0")" && mkdir -p ../out && gcc -O3 -march=native -ffp-contract=off -Wno-unused-function \
  -DBX=24 -DBY=24 -DBZ=96 -DMAXTE=32768 -DMAXLIST=1024 -o "../out/$1" "$1.c" -lm
