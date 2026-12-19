#!/usr/bin/env bash
# Warm-up. Tries each program with rustc, then with Rattle: does it compile, print the same, and prove as it is?
set -uo pipefail
cd "$(dirname "$0")"; mkdir -p out
run=$RATTLE_HOME/bin/rattle-run
try() { local log=$1; shift; timeout 300 "$@" > "$log" 2>&1; }
echo "| Program | Compiles | Same output | Proved as it is | Proved with Rattle's auto tactic | Time |" | tee out/table.md
echo "|---|---|---|---|---|---|" | tee -a out/table.md
for f in programs/*.rs; do
  b=$(basename "$f" .rs); start=$SECONDS
  rustc --edition 2024 -o "out/$b.rust" "$f" 2> /dev/null; timeout 20 "out/$b.rust" > "out/$b.want"
  compiles=no; same=-; plain=no; auto=-
  if try "out/$b.build.log" "$run" --unproved --build-only -o "out/$b.rattle" "$f"; then
    compiles=yes; timeout 20 "out/$b.rattle" > "out/$b.got" 2>&1; cmp -s "out/$b.want" "out/$b.got" && same=yes || same=no
    try "out/$b.plain.log" "$run" --proved --build-only "$f" && plain=yes
    if [ $plain = no ]; then
      mkdir -p "out/$b/src" "out/$b/proofs"; cp "$f" "out/$b/src/main.rs"
      cp "$RATTLE_HOME/examples/width/proofs/Lib.antt" "out/$b/proofs/"
      auto=no; try "out/$b.auto.log" "$run" --proved --build-only "out/$b" && auto=yes
    fi
  fi
  echo "| $b | $compiles | $same | $plain | $auto | $((SECONDS - start))s |" | tee -a out/table.md
done
cat out/table.md >> "${GITHUB_STEP_SUMMARY:-/dev/null}"
for l in out/*.log; do b=$(basename "$l"); [ "$(grep -c '^error' "$l")" = 0 ] || { echo "=== $b"; head -c 2500 "$l"; echo; }; done
