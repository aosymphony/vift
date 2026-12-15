#!/usr/bin/env bash
# drain host.sh — standalone shell form of ../../../specs/run/wf/atomic/drain.host.yaml.
# Empty a host: its VMs, containers and pods move to other hosts, what
# cannot move is listed with the reason, and it takes nothing new
# 1 step(s).
# Required (export as environment variables): NAME
# Optional (--flag, or environment variable): --workflow, --workload,
# --host, --copy-storage, --discard-changes, --stopped, --dry-run,
# --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${NAME:?required — set the NAME environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
HOST="${HOST:-}"
COPY_STORAGE="${COPY_STORAGE:-false}"
DISCARD_CHANGES="${DISCARD_CHANGES:-false}"
STOPPED="${STOPPED:-false}"
DRY_RUN="${DRY_RUN:-false}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --host) HOST="$2"; shift 2 ;;
    --copy-storage) COPY_STORAGE="$2"; shift 2 ;;
    --discard-changes) DISCARD_CHANGES="$2"; shift 2 ;;
    --stopped) STOPPED="$2"; shift 2 ;;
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
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift drain host --name "${NAME}" --to "${HOST}" --copy-storage "${COPY_STORAGE}" --discard-changes "${DISCARD_CHANGES}" --stopped "${STOPPED}" --dry-run "${DRY_RUN}" --output "${OUTPUT}"

log "drain host complete."
