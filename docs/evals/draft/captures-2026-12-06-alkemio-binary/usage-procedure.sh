#!/bin/bash
# usage-procedure.sh OUT BIN LOADER: ask a pinned executable for its usage text, in an empty working directory.
set -u
OUT=$1; BIN=$2; LOADER=$3
mkdir -p "$OUT/empty"; cd "$OUT/empty"
"$LOADER" "$BIN" -h > ../usage-stdout.txt 2> ../usage-stderr.txt; echo "exit=$?" > ../usage-exit.txt
ls -A . > ../working-directory-after.txt
