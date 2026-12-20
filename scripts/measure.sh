#!/bin/bash
# Consumo de HEAD vs working tree, corriendo a la vez (AGENTS.md → Verificar un cambio, paso 3).
#   ./scripts/measure.sh [segundos]   # default 60
# Filas: head = último commit · tree = working tree · tree+menu = working tree con
# BARSTAT_TRACE=1 (menú abierto 5 s al arrancar y ya cerrado al empezar a medir).
set -euo pipefail
secs=${1:-60}
root=$(git rev-parse --show-toplevel)
tmp=$(mktemp -d)
pids=()
cleanup() {
    kill "${pids[@]}" 2>/dev/null || true
    git -C "$root" worktree remove --force "$tmp/head" 2>/dev/null || true
    rm -rf "$tmp"
}
trap cleanup EXIT

git -C "$root" worktree add -q --detach "$tmp/head" HEAD
CARGO_TARGET_DIR="$root/target/measure-head" cargo build -q --release --manifest-path "$tmp/head/Cargo.toml"
cargo build -q --release --manifest-path "$root/Cargo.toml"

names=(head tree tree+menu)
# Distinct copies: footprint/ps go by pid, but distinct names keep Activity Monitor readable.
cp "$root/target/measure-head/release/barstat" "$tmp/barstat-head"
cp "$root/target/release/barstat" "$tmp/barstat-tree"
"$tmp/barstat-head" & pids+=($!); disown
"$tmp/barstat-tree" & pids+=($!); disown
BARSTAT_TRACE=1 "$tmp/barstat-tree" 2>/dev/null & pids+=($!); disown

cpu() { ps -o time= -p "$1" | awk -F: '{print $1 * 60 + $2}'; }
mem() { footprint -p "$1" | awk '/phys_footprint:/ {print $2, $3}'; }

sleep 7 # spinner done, traced menu already closed
start=()
for p in "${pids[@]}"; do start+=("$(cpu "$p")"); done
echo "midiendo ${secs} s (no correr builds en paralelo: ensucian la CPU)…"
sleep "$secs"

printf '%-10s %10s %10s %8s\n' "" footprint "cpu ${secs}s" "cpu %"
for i in "${!pids[@]}"; do
    end=$(cpu "${pids[$i]}")
    awk -v n="${names[$i]}" -v m="$(mem "${pids[$i]}")" -v a="${start[$i]}" -v b="$end" -v s="$secs" \
        'BEGIN { printf "%-10s %10s %9.2fs %7.2f%%\n", n, m, b - a, (b - a) * 100 / s }'
done
