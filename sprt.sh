#!/usr/bin/env bash
# Build the current source as builds/uci-<name> and SPRT it against a previous build.
#
# usage: ./sprt.sh <name> [opponent]
#   name      label for the new build; becomes builds/uci-<name> (must not exist yet —
#             old builds stay frozen so past SPRT results remain reproducible)
#   opponent  build to test against, with or without the uci- prefix
#             (default: newest binary in builds/)
#
# env overrides: TC (default 8+0.08), ROUNDS (10000), CONCURRENCY (4)
#   smoke run: TC=1+0.01 ROUNDS=2 ./sprt.sh <name>
#
# Each run writes its own artifacts: sprt-<name>.pgn and sprt-<name>.config.json
# (fastchess tournament state, usable with -config file=... to resume).

set -euo pipefail
cd "$(dirname "$0")"

FASTCHESS=../tools/fastchess-mac-arm64/fastchess
BOOK=../tools/8moves_v3.pgn
TC="${TC:-8+0.08}"
ROUNDS="${ROUNDS:-10000}"
CONCURRENCY="${CONCURRENCY:-4}"

if [[ $# -lt 1 || $# -gt 2 ]]; then
    echo "usage: [TC=8+0.08] [ROUNDS=10000] ./sprt.sh <name> [opponent]" >&2
    exit 1
fi

name="$1"
new="builds/uci-$name"
if [[ -e "$new" ]]; then
    echo "error: $new already exists; pick a new name (old builds are frozen)" >&2
    exit 1
fi

if [[ $# -eq 2 ]]; then
    opponent="builds/uci-${2#uci-}"
    if [[ ! -f "$opponent" ]]; then
        echo "error: opponent build not found: $opponent" >&2
        exit 1
    fi
else
    latest="$(ls -t builds/ | head -1)"
    if [[ -z "$latest" ]]; then
        echo "error: builds/ is empty, no opponent to compare against" >&2
        exit 1
    fi
    opponent="builds/$latest"
fi
opponent_name="$(basename "$opponent")"
opponent_name="${opponent_name#uci-}"

echo "== tests =="
cargo test --release --lib

echo "== build: $new =="
cargo build --release --bin uci
cp target/release/uci "$new"

echo "== sprt: $name vs $opponent_name (tc=$TC rounds=$ROUNDS) =="
"$FASTCHESS" \
    -engine cmd="$new" name="$name" \
    -engine cmd="$opponent" name="$opponent_name" \
    -each tc="$TC" \
    -openings file="$BOOK" format=pgn order=random \
    -rounds "$ROUNDS" -games 2 \
    -sprt elo0=0 elo1=10 alpha=0.05 beta=0.05 model=normalized \
    -concurrency "$CONCURRENCY" \
    -ratinginterval 10 \
    -report penta=true \
    -pgnout file="sprt-$name.pgn" \
    -config outname="sprt-$name.config.json"
