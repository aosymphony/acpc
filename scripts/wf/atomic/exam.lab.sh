#!/usr/bin/env bash
# exam lab.sh — standalone shell form of ../../../specs/run/wf/atomic/exam.lab.yaml.
# Grade a practical exam task like a lab, by running its check command
# 1 step(s).
# Required (export as environment variables): EXAM, TASK
# Optional (--flag, or environment variable): --workflow, --workload,
# --lab-dir, --aoex, --dry-run, --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${EXAM:?required — set the EXAM environment variable}"
: "${TASK:?required — set the TASK environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
LAB_DIR="${LAB_DIR:-}"
AOEX="${AOEX:-}"
DRY_RUN="${DRY_RUN:-false}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --lab-dir) LAB_DIR="$2"; shift 2 ;;
    --aoex) AOEX="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: lab"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc exam lab "${EXAM}" "${TASK}" --lab-dir "${LAB_DIR}" --aoex "${AOEX}" --dry-run "${DRY_RUN}" --output "${OUTPUT}"

log "exam lab complete."
