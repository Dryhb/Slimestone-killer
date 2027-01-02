#!/bin/sh
set -e
cd "$(dirname "$0")"
gcc -O2 -ffp-contract=off -Wall -Wno-unused-function -DBX=96 -DBY=96 -DBZ=192 -o run run.c -lm
