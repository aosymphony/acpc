#!/usr/bin/env bash
# draw exam.sh — standalone shell form of ../../../specs/run/wf/atomic/draw.exam.yaml.
# Draw a paper: the questions the seed picks from every pool, with
# their choices, never the answers. The same exam and seed give the
# same paper, so a paper is named by the two and never stored
# 1 step(s).
# Required (export as environment variables): EXAM, SEED
# Optional (--flag, or environment variable): --workflow, --workload,
# --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${EXAM:?required — set the EXAM environment variable}"
: "${SEED:?required — set the SEED environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: exam"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc draw exam "${EXAM}" --seed "${SEED}" --output "${OUTPUT}"

log "draw exam complete."
