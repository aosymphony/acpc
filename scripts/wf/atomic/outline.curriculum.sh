#!/usr/bin/env bash
# outline curriculum.sh — standalone shell form of ../../../specs/run/wf/atomic/outline.curriculum.yaml.
# Write a course as a document: its modules and lessons with their
# objectives, families and sources, every lab's setup, tasks and
# check, every quiz's questions — never an answer
# 1 step(s).
# Required (export as environment variables): COURSE
# Optional (--flag, or environment variable): --workflow, --workload,
# --output-file, --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${COURSE:?required — set the COURSE environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
OUTPUT_FILE="${OUTPUT_FILE:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --output-file) OUTPUT_FILE="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: curriculum"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc outline curriculum "${COURSE}" --out "${OUTPUT_FILE}" --output "${OUTPUT}"

log "outline curriculum complete."
