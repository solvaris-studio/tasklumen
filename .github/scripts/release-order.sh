#!/usr/bin/env bash
# Checks that the numbers in tools/release/order.toml are above those of every release that copies can
# find. A version with a lower one would refuse to update to the next release, or be refused itself.
#
# The argument is the address of the releases. Below it, each channel has its release.json. As long as
# there is no channel, every number is right.
set -euo pipefail

address="${1:?usage: release-order.sh <address of the releases>}"

value() {
  sed -n "s/^$1 = \([0-9][0-9]*\)\$/\1/p" tools/release/order.toml
}
epoch=$(value epoch)
seq=$(value seq)
if [ -z "$epoch" ] || [ -z "$seq" ]; then
  echo "::error::tools/release/order.toml needs one line \"epoch = <number>\" and one \"seq = <number>\"." >&2
  exit 1
fi
if [ "$epoch" -eq 0 ] || [ "$seq" -eq 0 ]; then
  echo "::error::$epoch.$seq is no place for a release: epoch and seq begin with 1." >&2
  exit 1
fi
echo "This release: $epoch.$seq"

published=$(mktemp)
trap 'rm -f "$published"' EXIT
for channel in stable beta; do
  status=$(curl --silent --show-error --location --retry 3 --output "$published" --write-out '%{http_code}' \
    "$address/$channel/release.json")
  case "$status" in
    200) ;;
    404)
      echo "$channel: nothing is published yet"
      continue
      ;;
    *)
      echo "::error::$address/$channel/release.json answered with $status." >&2
      exit 1
      ;;
  esac
  theirs=$(jq --raw-output '"\(.epoch) \(.seq)"' "$published")
  if ! [[ $theirs =~ ^([0-9]+)\ ([0-9]+)$ ]]; then
    echo "::error::$address/$channel/release.json has no epoch and seq: $theirs" >&2
    exit 1
  fi
  their_epoch=${BASH_REMATCH[1]}
  their_seq=${BASH_REMATCH[2]}
  echo "$channel: $their_epoch.$their_seq"
  if [ "$epoch" -lt "$their_epoch" ] || { [ "$epoch" -eq "$their_epoch" ] && [ "$seq" -le "$their_seq" ]; }; then
    echo "::error::$epoch.$seq is not above $their_epoch.$their_seq of $channel. Raise seq in tools/release/order.toml." >&2
    exit 1
  fi
done
