#!/usr/bin/env bash
# create certificate.sh — standalone shell form of ../../../specs/run/wf/atomic/create.certificate.yaml.
# Issue a certificate on a passed exam
# 1 step(s).
# Required (export as environment variables): HOLDER, CERTIFICATION,
# SHEET
# Optional (--flag, or environment variable): --workflow, --workload,
# --task, --partner, --issued, --dry-run, --output, --time-limit,
# --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${HOLDER:?required — set the HOLDER environment variable}"
: "${CERTIFICATION:?required — set the CERTIFICATION environment variable}"
: "${SHEET:?required — set the SHEET environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
TASK="${TASK:-}"
PARTNER="${PARTNER:-}"
ISSUED="${ISSUED:-}"
DRY_RUN="${DRY_RUN:-false}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --task) TASK="$2"; shift 2 ;;
    --partner) PARTNER="$2"; shift 2 ;;
    --issued) ISSUED="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: certificate"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc create certificate --holder "${HOLDER}" --certification "${CERTIFICATION}" --sheet "${SHEET}" --task-passed "${TASK}" --partner "${PARTNER}" --issued "${ISSUED}" --dry-run "${DRY_RUN}" --output "${OUTPUT}"

log "create certificate complete."
