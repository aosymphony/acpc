#!/usr/bin/env bash
# list curricula.sh — standalone shell form of ../../../specs/run/wf/atomic/list.curricula.yaml.
# List the courses by level, or their lessons
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --level, --track, --audience, --lessons, --output, --time-limit,
# --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
LEVEL="${LEVEL:-}"
TRACK="${TRACK:-}"
AUDIENCE="${AUDIENCE:-}"
LESSONS="${LESSONS:-false}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --level) LEVEL="$2"; shift 2 ;;
    --track) TRACK="$2"; shift 2 ;;
    --audience) AUDIENCE="$2"; shift 2 ;;
    --lessons) LESSONS="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: curricula"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc list curricula --level "${LEVEL}" --track "${TRACK}" --audience "${AUDIENCE}" --lessons "${LESSONS}" --output "${OUTPUT}"

log "list curricula complete."
