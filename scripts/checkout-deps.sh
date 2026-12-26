#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later

set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

fail() {
    printf '%s\n' "$*" >&2
    exit 1
}

for repo in libs kernel input platform session render; do
    rev=$(awk -v name="$repo" '$1 == name && NF == 3 {print $2}' "$root/deps.lock")

    case "$rev" in
        ''|*[!0-9a-f]*)
            fail "Invalid revision for $repo"
            ;;
    esac

    [ "${#rev}" -eq 40 ] || fail "Invalid SHA for $repo"

    owner=$(awk -v name="$repo" '$1 == name && NF == 3 {print $3}' "$root/deps.lock")
    case "$owner" in
        ''|*[!A-Za-z0-9-]*) fail "Invalid owner for $repo";;
    esac

    dir="$root/../$repo"

    if [ ! -e "$dir" ]; then
        git clone --no-checkout "https://github.com/$owner/$repo.git" "$dir"
        git -C "$dir" checkout --detach "$rev"
    fi

    actual=$(git -C "$dir" rev-parse HEAD)

    [ "$actual" = "$rev" ] || fail "Revision mismatch: $repo"

    [ -z "$(git -C "$dir" status --porcelain --untracked-files=no)" ] \
        || fail "Local changes detected: $repo"

    printf 'OK: %s %s\n' "$repo" "$rev"
done
