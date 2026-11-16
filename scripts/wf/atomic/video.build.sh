#!/usr/bin/env bash
# video build.sh — standalone shell form of ../../../specs/run/wf/atomic/video.build.yaml.
# Build a video lesson: the video, its subtitles and its poster
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --all-pilot, --output, --scenes, --lesson, --time-limit, --memory-
# limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
ALL_PILOT="${ALL_PILOT:-false}"
OUTPUT="${OUTPUT:-text}"
SCENES="${SCENES:-}"
LESSON="${LESSON:-}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --all-pilot) ALL_PILOT="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --scenes) SCENES="$2"; shift 2 ;;
    --lesson) LESSON="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: build"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex actr video build "${LESSON}" --all-pilot "${ALL_PILOT}" --output "${OUTPUT}" --scenes "${SCENES}"

log "video build complete."
