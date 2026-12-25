#!/usr/bin/env bash
# list certificates.sh — standalone shell form of ../../../specs/run/wf/atomic/list.certificates.yaml.
# List the certificates of the register
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --holder, --partner, --certification, --state, --output, --time-
# limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
HOLDER="${HOLDER:-}"
PARTNER="${PARTNER:-}"
CERTIFICATION="${CERTIFICATION:-}"
STATE="${STATE:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --holder) HOLDER="$2"; shift 2 ;;
    --partner) PARTNER="$2"; shift 2 ;;
    --certification) CERTIFICATION="$2"; shift 2 ;;
    --state) STATE="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: certificates"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc list certificates --holder "${HOLDER}" --partner "${PARTNER}" --certification "${CERTIFICATION}" --state "${STATE}" --output "${OUTPUT}"

log "list certificates complete."
