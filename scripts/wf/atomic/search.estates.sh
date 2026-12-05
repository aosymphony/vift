#!/usr/bin/env bash
# search estates.sh — standalone shell form of ../../../specs/run/wf/atomic/search.estates.yaml.
# Find VMs and containers in several estates at once, each row with
# its estate
# 1 step(s).
# Required (export as environment variables): TEXT
# Optional (--flag, or environment variable): --workflow, --workload,
# --estate, --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${TEXT:?required — set the TEXT environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
ESTATE="${ESTATE:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --estate) ESTATE="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: estates"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift search estates --text "${TEXT}" --estate "${ESTATE}" --output "${OUTPUT}"

log "search estates complete."
