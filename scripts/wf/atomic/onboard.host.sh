#!/usr/bin/env bash
# onboard host.sh — standalone shell form of ../../../specs/run/wf/atomic/onboard.host.yaml.
# Take a host under management in one run: register, check, discover,
# ingest, probe, monitor
# 1 step(s).
# Required (export as environment variables): NAME
# Optional (--flag, or environment variable): --workflow, --workload,
# --address, --connection, --asset, --label, --platform, --engine,
# --steps, --dry-run, --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${NAME:?required — set the NAME environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
ADDRESS="${ADDRESS:-}"
CONNECTION="${CONNECTION:-}"
ASSET="${ASSET:-}"
LABEL="${LABEL:-}"
PLATFORM="${PLATFORM:-}"
ENGINE="${ENGINE:-}"
STEPS="${STEPS:-}"
DRY_RUN="${DRY_RUN:-false}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --address) ADDRESS="$2"; shift 2 ;;
    --connection) CONNECTION="$2"; shift 2 ;;
    --asset) ASSET="$2"; shift 2 ;;
    --label) LABEL="$2"; shift 2 ;;
    --platform) PLATFORM="$2"; shift 2 ;;
    --engine) ENGINE="$2"; shift 2 ;;
    --steps) STEPS="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: host"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift onboard host --name "${NAME}" --address "${ADDRESS}" --connection "${CONNECTION}" --asset "${ASSET}" --label "${LABEL}" --platform "${PLATFORM}" --engine "${ENGINE}" --steps "${STEPS}" --dry-run "${DRY_RUN}" --output "${OUTPUT}"

log "onboard host complete."
