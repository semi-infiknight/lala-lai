#!/usr/bin/env bash
# relocate_homebrew_prefix.sh <prefix> — rewrite @@HOMEBREW_PREFIX@@ placeholders
# in every dylib under <prefix>/Cellar to the real prefix, exactly like
# `brew install` does when it pours a relocatable bottle. Needed because
# scripts/fetch_homebrew_bottles.py downloads bottles without running brew.
#
# Run on macOS after fetch_homebrew_bottles.py and before bundle_macos_libs.sh:
#   sudo bash scripts/relocate_homebrew_prefix.sh /usr/local
set -euo pipefail

PREFIX="${1:?usage: relocate_homebrew_prefix.sh <prefix>}"
PLACEHOLDER="@@HOMEBREW_PREFIX@@"

count=0
find "$PREFIX/Cellar" -type f \( -name '*.dylib' -o -name '*.so' \) -print0 |
while IFS= read -r -d '' f; do
  # Own install name (LC_ID_DYLIB)
  id="$(otool -D "$f" 2>/dev/null || true)"
  case "$id" in
    *"$PLACEHOLDER"*)
      install_name_tool -id "${id//$PLACEHOLDER/$PREFIX}" "$f"
      ;;
  esac
  # Dependency references (LC_LOAD_DYLIB*)
  while IFS= read -r dep; do
    dep="${dep%%(*}"; dep="${dep#$'\t'}"; dep="${dep% }"
    case "$dep" in
      *"$PLACEHOLDER"*)
        install_name_tool -change "$dep" "${dep//$PLACEHOLDER/$PREFIX}" "$f" 2>/dev/null || true
        ;;
    esac
  done < <(otool -L "$f" 2>/dev/null | tail -n +2)
done

# Sanity: no placeholder may survive in any dylib.
if grep -rqF "$PLACEHOLDER" "$PREFIX/Cellar" --include='*.dylib' --include='*.so' 2>/dev/null; then
  echo "error: @@HOMEBREW_PREFIX@@ still present in some dylibs" >&2
  exit 1
fi
echo "relocated all dylibs under $PREFIX"
