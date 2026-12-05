#!/bin/sh
# shot.sh URL OUT [HEIGHT]
B=$(find ~/Library/Caches/ms-playwright/chromium_headless_shell-1248 -name chrome-headless-shell -type f | head -1)
"$B" --headless --hide-scrollbars --window-size=1440,${3:-9000} --virtual-time-budget=6000 --screenshot=$2 "$1" 2>/dev/null
