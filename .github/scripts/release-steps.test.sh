#!/usr/bin/env bash
# Takes steps out of .github/workflows/release.yml and runs them against repositories, releases and
# answers made for the test. They run for real only with a tag, when a mistake is late. Nothing here
# reaches GitHub. Needs git, jq and python3.
set -uo pipefail

here=$(cd "$(dirname "$0")/../.." && pwd)
tmp=$(mktemp -d)
trap 'kill "${server:-}" 2> /dev/null; rm -rf "$tmp"' EXIT
failures=0

# say <what came> <what should come> <what it is about>
say() {
  if [ "$1" = "$2" ]; then
    echo "ok    $3"
  else
    echo "FAIL  $3 -> $1: $(tail -n 2 "$tmp/out")"
    failures=$((failures + 1))
  fi
}

# Writes the `run` of a step into a file.
take() {
  awk -v name="      - name: $1" '
    $0 == name { found = 1; next }
    found && $0 == "        run: |" { inside = 1; next }
    found && /^      - / { exit }
    inside && $0 != "" && substr($0, 1, 10) != "          " { exit }
    inside { print substr($0, 11) }
  ' "$here/.github/workflows/release.yml" > "$tmp/$2"
  if [ ! -s "$tmp/$2" ]; then
    echo "FAIL  release.yml has no step \"$1\" with a run: |"
    exit 1
  fi
}
take 'The tag and Cargo.toml agree' version
take 'No document has a gap' gaps
take 'The text of the release' notes
take 'The commit of the tag is on main' main
take 'Whether this version can update itself' keys
take 'What kind of release it is' kind
take 'Publish, or keep a draft for the maintainer to sign' publish

# Runs a step as GitHub does, and says how it ended.
export GITHUB_OUTPUT="$tmp/output"
step() {
  : > "$GITHUB_OUTPUT"
  if bash -e "$tmp/$1" > "$tmp/out" 2>&1; then echo goes on; else echo stops; fi
}

echo '== The commit of the tag is on main'
g() { git -c user.name=t -c user.email=t@example.invalid -c init.defaultBranch=main "$@"; }
commit() { g commit -q --allow-empty -m "$1"; }
g init -q "$tmp/hub"
cd "$tmp/hub" || exit 1
commit 1 && g tag -a -m x v1
commit 2 && g tag v2
g checkout -q -b side && commit 3 && g tag -a -m x v3
g checkout -q --orphan other && commit 4 && g tag v4
g checkout -q main
for expected in 'v1 goes on' 'v2 goes on' 'v3 stops' 'v4 stops'; do
  tag=${expected%% *}
  g clone -q "$tmp/hub" "$tmp/clone-$tag"
  cd "$tmp/clone-$tag" || exit 1
  g checkout -q "$tag" 2> /dev/null
  say "$(step main)" "${expected#* }" "$expected"
done

echo '== No document has a gap'
g init -q "$tmp/papers"
cd "$tmp/papers" || exit 1
mkdir docs
echo 'Memory: 90 MB' > README.md
# shellcheck disable=SC2016
echo 'run: ${{ github.ref }} {{version}}' > docs/a.md
g add . && say "$(step gaps)" 'goes on' 'none, and braces of other kinds'
echo 'Memory: {{MEMORY}}' > docs/b.md
g add . && say "$(step gaps)" stops 'a mark in a folder'
echo 'After {{WINDOW-MINUTES}} minutes' > docs/b.md
g add . && say "$(step gaps)" stops 'a mark of two words'
mkdir "$tmp/no-repository"
cd "$tmp/no-repository" || exit 1
say "$(GIT_CEILING_DIRECTORIES=$tmp step gaps)" stops 'git cannot look'

# From here on, a source with only the files that the steps read.
mkdir -p "$tmp/source"
cd "$tmp/source" || exit 1
mkdir -p crates/update/src tools/release .github/scripts release notes
cp "$here"/.github/scripts/release-{notes,order}.sh .github/scripts/
cp "$here"/tools/release/{download.md,order.toml} tools/release/
touch release/file notes/notes.md

echo '== Whether there are keys'
echo 'pub(crate) const PUBLIC: Option<&str> = None;' > crates/update/src/keys.rs
step keys > /dev/null
say "$(cat "$GITHUB_OUTPUT")" has-keys=false 'no keys'
echo 'pub(crate) const PUBLIC: Option<&str> = Some("a b");' > crates/update/src/keys.rs
step keys > /dev/null
say "$(cat "$GITHUB_OUTPUT")" has-keys=true 'keys'
grep -q 'pub(crate) const PUBLIC: Option<&str> = ' "$here/crates/update/src/keys.rs"
say $? 0 'keys.rs still has this line'

echo '== Which event does what'
printf '[workspace.package]\nversion = "1.0.0"\n[x]\nversion = "9"\n' > Cargo.toml
event() {
  local end
  end=$(EVENT=$1 REF=$2 TAG=${2#refs/*/} step version)
  if [ "$end" = stops ]; then echo stops; else paste -sd ' ' "$GITHUB_OUTPUT"; fi
}
say "$(event push refs/tags/v1.0.0)" 'version=1.0.0 release=true full=true' 'its tag: a release'
say "$(event push refs/tags/v1.0.1)" stops 'the tag of another version'
say "$(event workflow_dispatch refs/heads/main)" 'version=1.0.0 release=false full=true' 'by hand on main: a trial'
only_packages='version=1.0.0 release=false full=false'
say "$(event workflow_dispatch refs/heads/agent/x)" "$only_packages" 'by hand on another branch: only packages'
say "$(event workflow_dispatch refs/tags/main)" "$only_packages" 'by hand on a tag named main: only packages'
say "$(event pull_request refs/pull/9/merge)" "$only_packages" 'a pull request: only packages'

echo '== The text'
text() {
  local end
  rm -rf "$tmp/runner"
  mkdir "$tmp/runner"
  end=$(VERSION=$1 RELEASE=$2 RUNNER_TEMP="$tmp/runner" step notes)
  if [ "$end" = stops ]; then echo stops; else sed '/^$/d;q' "$tmp/runner/notes/notes.md"; fi
}
printf '## [Unreleased]\n\n- so far\n\n## [1.0.0]\n\n- one\n' > CHANGELOG.md
say "$(text 1.0.0 true)" '- one' 'a release has the section of its version'
say "$(tail -n 1 "$tmp/runner/notes/notes.md")" "$(tail -n 1 tools/release/download.md)" 'and the text about the download'
say "$(text 1.0.1 true)" stops 'a release without a section'
say "$(text 1.0.0 false)" '- one' 'a trial has the section of its version'
say "$(text 1.0.1 false)" '- so far' 'or what is there so far'

echo '== The number of the release'
mkdir -p "$tmp/web/stable" "$tmp/web/beta"
port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
python3 -m http.server "$port" --bind 127.0.0.1 --directory "$tmp/web" > /dev/null 2>&1 &
server=$!
order() {
  if [ -n "$1" ]; then printf 'epoch = %s\nseq = %s\n' "${1%.*}" "${1#*.}" > tools/release/order.toml; fi
  if .github/scripts/release-order.sh "http://127.0.0.1:$port" > "$tmp/out" 2>&1; then echo goes on; else echo stops; fi
}
for _ in 1 2 3 4 5 6 7 8 9 10; do
  curl --silent --output /dev/null "http://127.0.0.1:$port" && break
  sleep 1
done
say "$(order '')" 'goes on' 'order.toml as it is, and nothing published'
for number in 0.1 1.0 1.x; do say "$(order $number)" stops "$number"; done
echo '{"epoch":1,"seq":7}' > "$tmp/web/stable/release.json"
echo '{"epoch":1,"seq":9}' > "$tmp/web/beta/release.json"
say "$(order 1.7)" stops '1.7 after stable 1.7'
say "$(order 1.9)" stops '1.9 after beta 1.9'
say "$(order 1.10)" 'goes on' '1.10 after 1.7 and 1.9'
say "$(order 2.1)" 'goes on' '2.1 after 1.7 and 1.9'
echo '{"epoch":2,"seq":1}' > "$tmp/web/beta/release.json"
say "$(order 1.99)" stops '1.99 after beta 2.1'
echo '{"version":"1.0.0"}' > "$tmp/web/beta/release.json"
say "$(order 3.1)" stops 'a release.json without the numbers'
echo nonsense > "$tmp/web/beta/release.json"
say "$(order 3.1)" stops 'a release.json that cannot be read'
rm "$tmp/web/beta/release.json"
kill "$server"
wait "$server" 2> /dev/null
say "$(order 3.1)" stops 'no answer'

echo '== The release, or its draft'
# Stands for gh. The tags that have a release and the commit of the tag are in two files; without them it
# fails. What it is asked to make goes into a third one.
mkdir "$tmp/bin"
cat > "$tmp/bin/gh" << EOF
#!/usr/bin/env bash
case "\$1 \$2" in
  'release list') cat "$tmp/tags" ;;
  'api repos/some/thing/commits/refs/tags/v'*) cat "$tmp/commit" ;;
  *) echo "\$*" > "$tmp/made" ;;
esac
EOF
chmod +x "$tmp/bin/gh"
export GITHUB_SHA=1111 GITHUB_REPOSITORY=some/thing
publish() {
  local options end
  rm -f "$tmp/made"
  VERSION=$1 HAS_KEYS=$2 step kind > /dev/null
  options=$(sed -n 's/^options=//p' "$GITHUB_OUTPUT")
  end=$(VERSION=$1 OPTIONS=$options PATH="$tmp/bin:$PATH" step publish)
  if [ -e "$tmp/made" ]; then cat "$tmp/made"; else echo "$end"; fi
}
as_usual() {
  printf 'stable\nv0.1.0-beta.8\nv11.0.0\nv1.0.0-beta.2\n' > "$tmp/tags"
  echo 1111 > "$tmp/commit"
}
made() { echo "release create v$1 release/file --verify-tag --title Tasklumen $1 --notes-file notes/notes.md$2"; }
as_usual
say "$(publish 1.0.0 false)" "$(made 1.0.0 '')" '1.0.0 without keys: an ordinary release'
say "$(publish 1.0.0 true)" "$(made 1.0.0 ' --draft')" '1.0.0 with keys: a draft'
say "$(publish 1.0.0 '')" "$(made 1.0.0 ' --draft')" 'not known whether there are keys: a draft'
say "$(publish 1.0.0-beta.1 false)" "$(made 1.0.0-beta.1 ' --prerelease')" 'a beta without keys: a pre-release'
say "$(publish 1.0.0-beta.1 true)" "$(made 1.0.0-beta.1 ' --prerelease --draft')" 'a beta with keys: a draft of one'
echo v1.0.0 >> "$tmp/tags"
say "$(publish 1.0.0 true)" stops 'a release or a draft with this tag is there'
rm "$tmp/tags"
say "$(publish 1.0.0 true)" stops 'no answer about the releases'
as_usual
echo 2222 > "$tmp/commit"
say "$(publish 1.0.0 true)" stops 'the tag was moved'
: > "$tmp/commit"
say "$(publish 1.0.0 true)" stops 'an empty answer about its commit'
rm "$tmp/commit"
say "$(publish 1.0.0 true)" stops 'no answer about its commit'

echo
echo "failures: $failures"
[ "$failures" -eq 0 ]
