#!/usr/bin/env bash
set -euo pipefail

PORT="${1:-8080}"
WEB_DIR="${2:-web}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

if [[ ! -d "${ROOT_DIR}/${WEB_DIR}" ]]; then
  echo "Error: directory '${WEB_DIR}' does not exist under ${ROOT_DIR}." >&2
  exit 1
fi

"${SCRIPT_DIR}/kill_port.sh" "${PORT}"

echo "Starting web server at http://localhost:${PORT} (serving ${WEB_DIR}/)..."
exec python3 -m http.server "${PORT}" --directory "${ROOT_DIR}/${WEB_DIR}"
