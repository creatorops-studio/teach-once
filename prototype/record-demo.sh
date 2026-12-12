#!/usr/bin/env bash
# record-demo.sh — one-take demo runner for the ContextCon video (<5 min).
# Runs the exact commands from VIDEO-SCRIPT.md against a FRESH datapack,
# with on-screen banners and short pauses so a screen recording reads cleanly.
# Usage: ./record-demo.sh   (from prototype/)
# Requires: cargo-built ./target/release/teach-once (or ./teach-once).
set -u
BIN="${BIN:-./target/release/teach-once}"
[ -x "$BIN" ] || BIN="./teach-once"
export TEACH_ONCE_DATAPACK="${TEACH_ONCE_DATAPACK:-$PWD/datapack-video}"
rm -rf "$TEACH_ONCE_DATAPACK"
mkdir -p "$TEACH_ONCE_DATAPACK"

banner() { echo; echo "===== $1 ====="; sleep 1; }

banner "Teach Once — ContextCon theme 01 (One Memory, Every Coding Agent)"
"$BIN" --help 2>/dev/null | head -3 || true
sleep 1

banner "1/4  LIFECYCLE — design -> code -> review -> merge (one feature, three agents)"
"$BIN" lifecycle
sleep 2

banner "2/4  LEARN ONCE — coder learns, reviewer + codex-cli reuse (three sessions)"
"$BIN" demo
sleep 2

banner "3/4  NUMBERS — baseline vs shared memory (bench, 5 tasks)"
"$BIN" bench
sleep 2

banner "4/4  AUDITABILITY — why did the agent do that?"
ID=$(grep -o '"id":"design-[0-9]*"' "$TEACH_ONCE_DATAPACK/memory.jsonl" | head -1 | cut -d'"' -f4)
"$BIN" explain "$ID"
sleep 1

banner "DONE — artifact: $TEACH_ONCE_DATAPACK/artifacts/FEATURE-atomic-config-save.md"
ls "$TEACH_ONCE_DATAPACK" "$TEACH_ONCE_DATAPACK/artifacts"
