#!/usr/bin/env bash
# create placement-rule.sh — standalone shell form of ../../../specs/run/wf/atomic/create.placement-rule.yaml.
# Say which workloads stay apart or together, or which hosts they run
# on or keep off
# 1 step(s).
# Required (export as environment variables): NAME, RULE
# Optional (--flag, or environment variable): --workflow, --workload,
# --host, --strength, --dry-run, --output, --time-limit, --memory-
# limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${NAME:?required — set the NAME environment variable}"
: "${RULE:?required — set the RULE environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-}"
HOST="${HOST:-}"
STRENGTH="${STRENGTH:-}"
DRY_RUN="${DRY_RUN:-false}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --host) HOST="$2"; shift 2 ;;
    --strength) STRENGTH="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: placement-rule"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift create placement-rule --name "${NAME}" --rule "${RULE}" --workload "${WORKLOAD}" --host "${HOST}" --strength "${STRENGTH}" --dry-run "${DRY_RUN}" --output "${OUTPUT}"

log "create placement-rule complete."
