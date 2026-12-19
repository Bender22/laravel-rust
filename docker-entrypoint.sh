#!/bin/sh
set -eu

if [ -z "${APP_KEY:-}" ]; then
    echo "APP_KEY is required. Set it in the Render service environment." >&2
    exit 1
fi

if [ -z "${APP_URL:-}" ] && [ -n "${RENDER_EXTERNAL_URL:-}" ]; then
    export APP_URL="$RENDER_EXTERNAL_URL"
fi

node bootstrap/ssr/app.js &
ssr_pid=$!
app_pid=""

cleanup() {
    trap - EXIT INT TERM
    if [ -n "$app_pid" ]; then
        kill "$app_pid" 2>/dev/null || true
    fi
    kill "$ssr_pid" 2>/dev/null || true
    if [ -n "$app_pid" ]; then
        wait "$app_pid" 2>/dev/null || true
    fi
    wait "$ssr_pid" 2>/dev/null || true
}

trap cleanup EXIT INT TERM

if ! node --input-type=module -e '
const deadline = Date.now() + 30000;
while (Date.now() < deadline) {
    try {
        const response = await fetch("http://127.0.0.1:13714/health");
        if (response.ok) process.exit(0);
    } catch {}
    await new Promise((resolve) => setTimeout(resolve, 250));
}
process.exit(1);
'; then
    echo "Inertia SSR server did not become ready." >&2
    exit 1
fi

./app migrate --force
./app serve --host 0.0.0.0 --port "${PORT:-10000}" &
app_pid=$!
wait "$app_pid"
