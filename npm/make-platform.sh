#!/bin/sh
# Build the npm package for one platform from a compiled binary.
# usage: npm/make-platform.sh <os> <cpu> <path-to-binary> <version>
set -eu
os=$1 cpu=$2 bin=$3 version=$4
dir="npm/dist/web-routes-$os-$cpu"
exe=web-routes; [ "$os" = windows ] && exe=web-routes.exe
# npm blocks the name web-routes-win32-x64, so the package says "windows"; the os field must stay "win32"
npmos=$os; [ "$os" = windows ] && npmos=win32
mkdir -p "$dir/bin"
cp "$bin" "$dir/bin/$exe"
chmod +x "$dir/bin/$exe"
cat > "$dir/package.json" <<JSON
{
  "name": "web-routes-$os-$cpu",
  "version": "$version",
  "description": "The $os-$cpu binary for web-routes.",
  "license": "MIT OR Apache-2.0",
  "os": ["$npmos"],
  "cpu": ["$cpu"],
  "files": ["bin"],
  "repository": { "type": "git", "url": "git+https://github.com/thakkarsagar12/web-routes.git" }
}
JSON
echo "$dir"
