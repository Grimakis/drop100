#!/bin/zsh
set -e
cd "${0:A:h}"
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
exec make play
