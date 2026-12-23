#!/usr/bin/env bash
# export badge.sh — standalone shell form of ../../../specs/run/wf/atomic/export.badge.yaml.
# Export a certificate as an Open Badges 3.0 credential
# 1 step(s).
# Required (export as environment variables): CERTIFICATE
# Optional (--flag, or environment variable): --workflow, --workload,
# --key, --issuer-id, --issuer-name, --output-file, --time-limit,
# --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${CERTIFICATE:?required — set the CERTIFICATE environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
KEY="${KEY:-}"
ISSUER_ID="${ISSUER_ID:-https://aomation.net/academy}"
ISSUER_NAME="${ISSUER_NAME:-aomation GmbH — AO Academy}"
OUTPUT_FILE="${OUTPUT_FILE:-}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --key) KEY="$2"; shift 2 ;;
    --issuer-id) ISSUER_ID="$2"; shift 2 ;;
    --issuer-name) ISSUER_NAME="$2"; shift 2 ;;
    --output-file) OUTPUT_FILE="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: badge"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex acpc export badge "${CERTIFICATE}" --key "${KEY}" --issuer-id "${ISSUER_ID}" --issuer-name "${ISSUER_NAME}" --out "${OUTPUT_FILE}"

log "export badge complete."
