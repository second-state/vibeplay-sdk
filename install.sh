#!/bin/sh
# Install the vibeplay command line from a GitHub release.
#
#   curl -fsSL https://github.com/second-state/vibeplay-sdk/releases/latest/download/install.sh | sh
#
# VIBEPLAY_VERSION      the version to install, such as 0.4.4. Default: the latest release.
# VIBEPLAY_INSTALL_DIR  the directory to install to. Default: the bin directory of cargo, so this replaces a copy from `cargo install`.
#
# Exit code 3: the release has no program that works on this computer. `vibeplay update` then uses `cargo install`.
set -eu

REPO=https://github.com/second-state/vibeplay-sdk

fail() {
    echo "vibeplay: $1" >&2
    exit "${2:-1}"
}

get() {
    curl --proto '=https' -fsSL --retry 2 "$@"
}

# All the code is in functions. If the download of this script stops early, nothing runs.
main() {
    command -v curl >/dev/null || fail "curl is necessary"

    version=${VIBEPLAY_VERSION:-}
    if [ -z "$version" ]; then
        # This address redirects to .../releases/tag/v<version>.
        url=$(get -o /dev/null -w '%{url_effective}' "$REPO/releases/latest") || fail "cannot get the latest version"
        case $url in
            */releases/tag/v*) version=${url##*/v} ;;
            *) fail "cannot find the latest version in $url" ;;
        esac
    fi
    build="cargo install --locked --git $REPO --tag v$version vibeplay-cli --force"

    case $(uname -s)-$(uname -m) in
        Darwin-arm64) target=aarch64-apple-darwin ;;
        Darwin-x86_64) target=x86_64-apple-darwin ;;
        Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
        Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-gnu ;;
        *) fail "there is no program for $(uname -sm). Build it with: $build" 3 ;;
    esac

    tmp=$(mktemp -d)
    new=
    trap 'rm -rf "$tmp" ${new:+"$new"}' EXIT
    file=vibeplay-$target.tar.gz
    echo "Downloading vibeplay $version for $target"
    get -o "$tmp/$file" "$REPO/releases/download/v$version/$file" || fail "cannot download $file of v$version"
    get -o "$tmp/SHA256SUMS" "$REPO/releases/download/v$version/SHA256SUMS" || fail "cannot download SHA256SUMS of v$version"

    want=$(awk -v f="$file" '$2 == f { print $1 }' "$tmp/SHA256SUMS")
    if command -v sha256sum >/dev/null; then
        got=$(sha256sum "$tmp/$file")
    else
        got=$(shasum -a 256 "$tmp/$file")
    fi
    [ -n "$want" ] && [ "${got%% *}" = "$want" ] || fail "the sha256 of $file is wrong. Nothing was installed."

    tar -xzf "$tmp/$file" -C "$tmp"
    # An old glibc or no ALSA library: the program does not start. Find this before it replaces a copy that works.
    "$tmp/vibeplay" --version >/dev/null ||
        fail "the program does not start on this computer. On Linux, install the ALSA library (Debian and Ubuntu: libasound2 or libasound2t64) and try again, or build it with: $build" 3

    dir=${VIBEPLAY_INSTALL_DIR:-${CARGO_HOME:-$HOME/.cargo}/bin}
    mkdir -p "$dir"
    # Copy, then rename in the same directory: a vibeplay that runs now is not damaged.
    new=$dir/.vibeplay-new-$$
    cp "$tmp/vibeplay" "$new"
    chmod 755 "$new"
    mv -f "$new" "$dir/vibeplay"
    echo "Installed vibeplay $version: $dir/vibeplay"

    found=$(command -v vibeplay || true)
    if [ -z "$found" ]; then
        echo "Add $dir to your PATH to run vibeplay."
    elif ! [ "$found" -ef "$dir/vibeplay" ]; then
        echo "Your PATH finds a different copy first: $found"
    fi
}

main
