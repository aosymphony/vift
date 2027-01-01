#!/usr/bin/env bash
# create pool.sh — standalone shell form of ../../../specs/run/wf/atomic/create.pool.yaml.
# Make a resource pool: an organisation's share of the estate, with
# its limits
# 1 step(s).
# Required (export as environment variables): NAME, ORGANISATION
# Optional (--flag, or environment variable): --workflow, --workload,
# --pool, --cpus, --memory, --storage, --vms, --containers, --output,
# --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${NAME:?required — set the NAME environment variable}"
: "${ORGANISATION:?required — set the ORGANISATION environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
POOL="${POOL:-}"
CPUS="${CPUS:-}"
MEMORY="${MEMORY:-}"
STORAGE="${STORAGE:-}"
VMS="${VMS:-}"
CONTAINERS="${CONTAINERS:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --pool) POOL="$2"; shift 2 ;;
    --cpus) CPUS="$2"; shift 2 ;;
    --memory) MEMORY="$2"; shift 2 ;;
    --storage) STORAGE="$2"; shift 2 ;;
    --vms) VMS="$2"; shift 2 ;;
    --containers) CONTAINERS="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: pool"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift create pool --name "${NAME}" --organisation "${ORGANISATION}" --parent "${POOL}" --cpus "${CPUS}" --memory "${MEMORY}" --storage "${STORAGE}" --vms "${VMS}" --containers "${CONTAINERS}" --output "${OUTPUT}"

log "create pool complete."
