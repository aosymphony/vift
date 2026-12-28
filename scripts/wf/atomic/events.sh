#!/usr/bin/env bash
# events.sh — standalone shell form of ../../../specs/run/wf/atomic/events.yaml.
# The events of both members in one stream: what vvft and vcft did,
# refused and heard, in order of time
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --host, --source, --follow, --limit, --duration, --correlate,
# --rules, --window, --id, --notify, --output, --time-limit, --memory-
# limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
HOST="${HOST:-}"
SOURCE="${SOURCE:-}"
FOLLOW="${FOLLOW:-false}"
LIMIT="${LIMIT:-}"
DURATION="${DURATION:-}"
CORRELATE="${CORRELATE:-false}"
RULES="${RULES:-}"
WINDOW="${WINDOW:-}"
ID="${ID:-}"
NOTIFY="${NOTIFY:-false}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --host) HOST="$2"; shift 2 ;;
    --source) SOURCE="$2"; shift 2 ;;
    --follow) FOLLOW="$2"; shift 2 ;;
    --limit) LIMIT="$2"; shift 2 ;;
    --duration) DURATION="$2"; shift 2 ;;
    --correlate) CORRELATE="$2"; shift 2 ;;
    --rules) RULES="$2"; shift 2 ;;
    --window) WINDOW="$2"; shift 2 ;;
    --id) ID="$2"; shift 2 ;;
    --notify) NOTIFY="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: events"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift events --host "${HOST}" --source "${SOURCE}" --follow "${FOLLOW}" --limit "${LIMIT}" --duration "${DURATION}" --correlate "${CORRELATE}" --rules "${RULES}" --window "${WINDOW}" --id "${ID}" --notify "${NOTIFY}" --output "${OUTPUT}"

log "events complete."
