#!/usr/bin/env bash
# list curriculums.sh — standalone shell form of ../../../specs/run/wf/atomic/list.curriculums.yaml.
# List the courses by level, or their lessons
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --audience, --lessons, --level, --output, --track, --time-limit,
# --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
AUDIENCE="${AUDIENCE:-}"
LESSONS="${LESSONS:-false}"
LEVEL="${LEVEL:-}"
OUTPUT="${OUTPUT:-text}"
TRACK="${TRACK:-}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --audience) AUDIENCE="$2"; shift 2 ;;
    --lessons) LESSONS="$2"; shift 2 ;;
    --level) LEVEL="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --track) TRACK="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: curriculums"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc list curriculums --audience "${AUDIENCE}" --lessons "${LESSONS}" --level "${LEVEL}" --output "${OUTPUT}" --track "${TRACK}"

log "list curriculums complete."
