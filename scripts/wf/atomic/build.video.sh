#!/usr/bin/env bash
# build video.sh — standalone shell form of ../../../specs/run/wf/atomic/build.video.yaml.
# Build a video lesson: the video, its subtitles and its poster
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --lesson, --all-pilot, --scenes, --output, --time-limit, --memory-
# limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
LESSON="${LESSON:-}"
ALL_PILOT="${ALL_PILOT:-false}"
SCENES="${SCENES:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --lesson) LESSON="$2"; shift 2 ;;
    --all-pilot) ALL_PILOT="$2"; shift 2 ;;
    --scenes) SCENES="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: video"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex actr build video "${LESSON}" --all-pilot "${ALL_PILOT}" --scenes "${SCENES}" --output "${OUTPUT}"

log "build video complete."
