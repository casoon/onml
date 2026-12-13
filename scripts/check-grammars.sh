#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
base=site/public/schema/1.0
for mode in schema relaxng; do
  case "$mode" in
    schema) grammar="$base/onml.xsd" ;;
    relaxng) grammar="$base/onml.rng" ;;
  esac
  xmllint --nonet --noout "--$mode" "$grammar" "$base"/*.onml "$base"/parts/*.onml tests/fixtures/valid/*.onml "$@"
  for name in wrong_order missing_roles invalid_speak unknown_attribute nested_scene range_rate_high invalid_em_level; do
    if xmllint --nonet --noout "--$mode" "$grammar" "tests/fixtures/invalid/$name.onml" 2>/dev/null; then
      echo "unexpectedly accepted $name with $grammar" >&2
      exit 1
    fi
  done
done
