#!/usr/bin/env bash
set -euo pipefail

PORT="${1:-8080}"

if ! command -v lsof >/dev/null 2>&1; then
  echo "Error: lsof is required but not installed." >&2
  exit 1
fi

pids="$(lsof -tiTCP:"${PORT}" -sTCP:LISTEN || true)"

if [[ -z "${pids}" ]]; then
  echo "No process is listening on port ${PORT}."
  exit 0
fi

echo "Found process(es) on port ${PORT}: ${pids//$'\n'/, }"

echo "Sending SIGTERM..."
while IFS= read -r pid; do
  [[ -n "${pid}" ]] || continue
  kill -TERM "${pid}" 2>/dev/null || true
done <<< "${pids}"

sleep 0.4
remaining="$(lsof -tiTCP:"${PORT}" -sTCP:LISTEN || true)"
if [[ -n "${remaining}" ]]; then
  echo "Some process(es) still alive. Sending SIGKILL..."
  while IFS= read -r pid; do
    [[ -n "${pid}" ]] || continue
    kill -KILL "${pid}" 2>/dev/null || true
  done <<< "${remaining}"
fi

sleep 0.2
if lsof -tiTCP:"${PORT}" -sTCP:LISTEN >/dev/null 2>&1; then
  echo "Failed to free port ${PORT}." >&2
  exit 1
fi

echo "Port ${PORT} is now free."
