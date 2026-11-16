#!/usr/bin/env bash
# exam draw.sh — standalone shell form of ../../../specs/run/wf/atomic/exam.draw.yaml.
# Draw a paper: the questions the seed picks from every pool, with
# their choices, never the answers. The same exam and seed give the
# same paper, so a paper is named by the two and never stored
# 1 step(s).
# Required (export as environment variables): SEED, EXAM
# Optional (--flag, or environment variable): --workflow, --workload,
# --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${SEED:?required — set the SEED environment variable}"
: "${EXAM:?required — set the EXAM environment variable}"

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

log "Step 1/1: draw"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc exam draw "${EXAM}" --output "${OUTPUT}" --seed "${SEED}"

log "exam draw complete."
