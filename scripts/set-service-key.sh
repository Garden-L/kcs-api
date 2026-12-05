#!/usr/bin/env bash
set -euo pipefail

if (( $# > 1 )); then
  printf 'Usage: %s [path/to/.env]\n' "$0" >&2
  exit 2
fi

destination="${1:-.env}"
if [[ -e "$destination" || -L "$destination" ]]; then
  printf '%s already exists; edit it directly to preserve its contents.\n' "$destination" >&2
  exit 1
fi

key=""
if [[ -t 0 ]]; then
  IFS= read -r -s -p 'Decoded public data service key: ' key
  printf '\n' >&2
else
  if ! IFS= read -r key && [[ -z "$key" ]]; then
    printf 'No key was provided on standard input.\n' >&2
    exit 1
  fi
fi

if [[ -z "$key" || "$key" =~ [[:space:]] || "$key" == *"'"* || "$key" == *'\'* ]]; then
  printf 'Key must be nonempty and contain no whitespace, quotes, or backslashes.\n' >&2
  exit 1
fi

umask 077
(set -o noclobber; printf "PUBLIC_DATA_SERVICE_KEY='%s'\n" "$key" > "$destination")
printf 'Created %s.\n' "$destination"
