#!/usr/bin/env bash
# verify badge.sh — standalone shell form of ../../../specs/run/wf/atomic/verify.badge.yaml.
# Verify an Open Badges 3.0 credential: signature, dates, register
# 1 step(s).
# Required (export as environment variables): BADGE
# Optional (--flag, or environment variable): --workflow, --workload,
# --public-key, --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${BADGE:?required — set the BADGE environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
PUBLIC_KEY="${PUBLIC_KEY:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --public-key) PUBLIC_KEY="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: badge"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc verify badge "${BADGE}" --public-key "${PUBLIC_KEY}" --output "${OUTPUT}"

log "verify badge complete."
