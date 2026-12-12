#!/usr/bin/env bash
# events.sh — standalone shell form of ../../../specs/run/wf/atomic/events.yaml.
# The events of both members in one stream: what vvft and vcft did,
# refused and heard, in order of time
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --host, --follow, --limit, --duration, --output, --time-limit,
# --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
HOST="${HOST:-}"
FOLLOW="${FOLLOW:-false}"
LIMIT="${LIMIT:-}"
DURATION="${DURATION:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --host) HOST="$2"; shift 2 ;;
    --follow) FOLLOW="$2"; shift 2 ;;
    --limit) LIMIT="$2"; shift 2 ;;
    --duration) DURATION="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: events"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift events --host "${HOST}" --follow "${FOLLOW}" --limit "${LIMIT}" --duration "${DURATION}" --output "${OUTPUT}"

log "events complete."
