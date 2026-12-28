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

find "$PREFIX/Cellar" -type f \( -name '*.dylib' -o -name '*.so' \) -print0 |
while IFS= read -r -d '' f; do
  # Own install name (LC_ID_DYLIB)
  id="$(otool -D "$f" 2>/dev/null || true)"
  case "$id" in
    *"$PLACEHOLDER"*)
      install_name_tool -id "${id//$PLACEHOLDER/$PREFIX}" "$f" || echo "warn: -id failed for $f"
      ;;
  esac
  # Dependency references (LC_LOAD_DYLIB*)
  while IFS= read -r dep; do
    dep="${dep%%(*}"; dep="${dep#$'\t'}"; dep="${dep% }"
    case "$dep" in
      *"$PLACEHOLDER"*)
        install_name_tool -change "$dep" "${dep//$PLACEHOLDER/$PREFIX}" "$f" || echo "warn: -change failed for $f: $dep"
        ;;
    esac
  done < <(otool -L "$f" 2>/dev/null | tail -n +2)
  # Rpaths (LC_RPATH) can also carry the placeholder — otool -L hides them.
  while IFS= read -r rpath; do
    case "$rpath" in
      *"$PLACEHOLDER"*)
        install_name_tool -delete_rpath "$rpath" "$f" 2>/dev/null || true
        install_name_tool -add_rpath "${rpath//$PLACEHOLDER/$PREFIX}" "$f" || echo "warn: -add_rpath failed for $f"
        ;;
    esac
  done < <(otool -l "$f" 2>/dev/null | awk '/LC_RPATH/{getline; getline; sub(/^ +path /,""); sub(/ \(offset.*/,""); print}')
done

# Sanity: no LC_LOAD_DYLIB may still reference the placeholder.
leftover=0
while IFS= read -r -d '' f; do
  if otool -L "$f" 2>/dev/null | grep -qF "$PLACEHOLDER"; then
    echo "error: placeholder still in load commands of $f" >&2
    leftover=1
  fi
done < <(find "$PREFIX/Cellar" -type f -name '*.dylib' -print0)
[ "$leftover" -eq 0 ] || exit 1
echo "relocated all dylibs under $PREFIX"
