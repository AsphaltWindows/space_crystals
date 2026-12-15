#!/usr/bin/env bash
# Launch the Art Director session with its notification hooks.
cd "$(dirname "$0")/.."
exec claude --agent art-director --settings .claude/art_director.settings.json "$@"
