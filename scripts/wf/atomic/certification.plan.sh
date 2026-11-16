#!/usr/bin/env bash
# certification plan.sh — standalone shell form of ../../../specs/run/wf/atomic/certification.plan.yaml.
# Write the certification plan of a certification or a partner tier as
# a document
# 1 step(s).
# Required (export as environment variables): CERTIFICATION
# Optional (--flag, or environment variable): --workflow, --workload,
# --fleet-root, --output-file, --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${CERTIFICATION:?required — set the CERTIFICATION environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
FLEET_ROOT="${FLEET_ROOT:-}"
OUTPUT_FILE="${OUTPUT_FILE:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --fleet-root) FLEET_ROOT="$2"; shift 2 ;;
    --output-file) OUTPUT_FILE="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: plan"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc certification plan "${CERTIFICATION}" --fleet-root "${FLEET_ROOT}" --out "${OUTPUT_FILE}" --output "${OUTPUT}"

log "certification plan complete."
