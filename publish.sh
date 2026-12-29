#!/bin/sh
# Puts web/, as last committed, on GitHub Pages: only that folder is pushed, to the branch gh-pages of the remote "pages" (or the one given).
set -e
cd "$(dirname "$0")"
if [ -n "$(git status --porcelain web)" ]; then echo "web/ has changes that are not committed: commit them first." >&2; exit 1; fi
site=$(git subtree split --prefix web)
git push "${1:-pages}" "$site":refs/heads/gh-pages
