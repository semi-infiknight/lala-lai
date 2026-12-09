#!/usr/bin/env bash
# Load the Apple Developer ID signing + notarization secrets into this repo's
# GitHub Actions secrets. Run once, on a Mac, with `gh` authenticated
# (`gh auth login`) for semi-infiknight/lala-lai.
#
# Usage:
#   scripts/apple_secrets.sh <cert.p12> <p12-password> \
#       "Developer ID Application: Your Name (TEAMID)" \
#       <apple-id-email> <app-specific-password> <team-id>
#
# Where to get each value — see docs/APPLE_SIGNING.md.
set -euo pipefail

if [ "$#" -ne 6 ]; then
  echo "usage: $0 <cert.p12> <p12-password> <signing-identity> <apple-id> <app-specific-password> <team-id>" >&2
  exit 2
fi

P12=$1
P12_PASS=$2
IDENTITY=$3
APPLE_ID=$4
APP_SPECIFIC_PASS=$5
TEAM_ID=$6

if [ ! -f "$P12" ]; then
  echo "cert file not found: $P12" >&2
  exit 2
fi

# macOS base64 has no line wrapping with -i; strip any newlines just in case.
B64=$(base64 -i "$P12" | tr -d '\n')

gh secret set APPLE_CERTIFICATE          --body "$B64"
gh secret set APPLE_CERTIFICATE_PASSWORD --body "$P12_PASS"
gh secret set APPLE_SIGNING_IDENTITY     --body "$IDENTITY"
gh secret set APPLE_ID                   --body "$APPLE_ID"
gh secret set APPLE_PASSWORD             --body "$APP_SPECIFIC_PASS"
gh secret set APPLE_TEAM_ID              --body "$TEAM_ID"

echo "Apple signing secrets set. The next v-tag release build will sign and"
echo "notarize the macOS app/dmg automatically (see .github/workflows/release.yml)."
