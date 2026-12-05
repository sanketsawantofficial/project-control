#!/bin/bash
# Gets a Claude Code cloud session ready: installs the Python packages into .venv
# and puts .venv first on PATH. Run by the SessionStart hook in .claude/settings.json.
# Does nothing on your own computer.

if [ "$CLAUDE_CODE_REMOTE" != "true" ]; then
  exit 0
fi

cd "$CLAUDE_PROJECT_DIR" || exit 0

if [ ! -x .venv/bin/python ]; then
  python3 -m venv .venv || { echo "cloud-setup: couldn't create .venv" >&2; exit 0; }
fi

# pip skips packages that are already installed, so resumed sessions start fast
if ! .venv/bin/python -m pip install --quiet --disable-pip-version-check -r requirements-dev.txt; then
  echo "cloud-setup: pip install failed; run '.venv/bin/python -m pip install -r requirements-dev.txt' to see why" >&2
fi

# The phone app needs the Gradle that CLAUDE.md names; the image's default is older
GRADLE_BIN=/opt/gradle-9.9.1/bin

# Every command Claude runs in this session uses .venv (and that Gradle, when present)
if [ -n "$CLAUDE_ENV_FILE" ]; then
  {
    echo "export VIRTUAL_ENV=\"$CLAUDE_PROJECT_DIR/.venv\""
    if [ -x "$GRADLE_BIN/gradle" ]; then
      echo "export PATH=\"$CLAUDE_PROJECT_DIR/.venv/bin:$GRADLE_BIN:\$PATH\""
    else
      echo "export PATH=\"$CLAUDE_PROJECT_DIR/.venv/bin:\$PATH\""
    fi
  } >> "$CLAUDE_ENV_FILE"
fi

exit 0
