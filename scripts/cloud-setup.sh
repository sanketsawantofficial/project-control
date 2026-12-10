#!/bin/bash
# Gets a Claude Code cloud session ready: puts Gradle 9.9.1 first on PATH (the image's
# default Gradle is older, and the Android plugin refuses it). The repo's own checks
# need only Node, which the image has. Run by the SessionStart hook in
# .claude/settings.json. Does nothing on your own computer.

if [ "$CLAUDE_CODE_REMOTE" != "true" ]; then
  exit 0
fi

GRADLE_BIN=/opt/gradle-9.9.1/bin

if [ -n "$CLAUDE_ENV_FILE" ] && [ -x "$GRADLE_BIN/gradle" ]; then
  echo "export PATH=\"$GRADLE_BIN:\$PATH\"" >> "$CLAUDE_ENV_FILE"
fi

exit 0
