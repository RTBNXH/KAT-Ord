#!/usr/bin/env sh

set -eu

if [ -n "${GITHUB_ACTIONS-}" ]; then
  set -x
fi

# Check pipefail support in a subshell, ignore if unsupported
# shellcheck disable=SC3040
(set -o pipefail 2> /dev/null) && set -o pipefail

help() {
  cat <<'EOF'
Install a binary release of ord hosted on GitHub

USAGE:
    install.sh [options]

FLAGS:
    -h, --help      Display this message
    -f, --force     Force overwriting an existing binary

OPTIONS:
    --tag TAG       Tag (version) to install [required, e.g. --tag 0.29.1]
    --sha256 HASH   Expected SHA-256 of the release archive. Required
                    unless the tag/target has a pinned hash below.
    --to LOCATION   Where to install the binary [default: ~/bin]
    --target TARGET

VERIFICATION (ORD-03):
    The archive is downloaded to a temp file and its SHA-256 is verified
    BEFORE anything is extracted. Upstream ord releases publish no
    checksum/signature file (checked 2026-11-30: no .sha256, SHA256SUMS,
    .sig or attestation is published with the 0.29.1 release, and the
    release workflow publishes only the archive), so there is no
    publisher-supplied hash to check against. Instead this script pins
    hashes measured from the GitHub release asset over HTTPS and recorded
    in SBOM.md; a pinned hash detects any later substitution of the
    artifact. For a tag/target with no pinned hash, pass --sha256 with a
    hash obtained out of band (e.g. from SBOM.md or the release notes).
    Installing without any hash to check against is refused.
EOF
}

crate=ord
url=https://github.com/ordinals/ord
releases=$url/releases

say() {
  echo "install: $*" >&2
}

err() {
  if [ -n "${td-}" ]; then
    rm -rf "$td"
  fi

  say "error: $*"
  exit 1
}

need() {
  if ! command -v "$1" > /dev/null 2>&1; then
    err "need $1 (command not found)"
  fi
}

download() {
  url="$1"
  output="$2"

  if command -v curl > /dev/null; then
    curl --proto =https --tlsv1.2 -sSfL "$url" "-o$output"
  else
    wget --https-only --secure-protocol=TLSv1_2 --quiet "$url" "-O$output"
  fi
}

sha256_file() {
  # Print the SHA-256 of a file, using sha256sum (Linux) or shasum (macOS).
  if command -v sha256sum > /dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  elif command -v shasum > /dev/null 2>&1; then
    shasum -a 256 "$1" | cut -d' ' -f1
  else
    err "need sha256sum or shasum (command not found)"
  fi
}

# Pinned SHA-256 hashes of release archives, measured from the GitHub
# release asset over HTTPS and recorded in SBOM.md. A pinned hash guards
# against later substitution of the artifact; it is not a substitute for a
# publisher signature (upstream publishes none — see the help text).
# Add a new entry here (and in SBOM.md) when a new release is verified.
pinned_sha256() {
  case "$1/$2" in
    # Measured 2026-11-30 from
    # https://github.com/ordinals/ord/releases/download/0.29.1/ord-0.29.1-x86_64-unknown-linux-gnu.tar.gz
    0.29.1/x86_64-unknown-linux-gnu)
      echo "9c25c1cf4ab508c0b80648611827448737a09b5b39c39413b097136b22ba31ce"
      ;;
    *)
      echo ""
      ;;
  esac
}

force=false
while test $# -gt 0; do
  case $1 in
    --force | -f)
      force=true
      ;;
    --help | -h)
      help
      exit 0
      ;;
    --tag)
      tag=$2
      shift
      ;;
    --sha256)
      sha256=$2
      shift
      ;;
    --target)
      target=$2
      shift
      ;;
    --to)
      dest=$2
      shift
      ;;
    *)
      say "error: unrecognized argument '$1'. Usage:"
      help
      exit 1
      ;;
  esac
  shift
done

command -v curl > /dev/null 2>&1 ||
  command -v wget > /dev/null 2>&1 ||
  err "need wget or curl (command not found)"

need mkdir
need mktemp

# ORD-03: --tag is required. Installing an unpinned "latest" release is
# refused: the installed version must be an explicit, reviewable choice.
if [ -z "${tag-}" ]; then
  err "--tag is required (e.g. --tag 0.29.1). install.sh never installs an unpinned 'latest' release."
fi

if [ -z "${target-}" ]; then
  need cut
fi

if [ -z "${dest-}" ]; then
  dest="$HOME/bin"
fi

if [ -z "${target-}" ]; then
  # bash compiled with MINGW (e.g. git-bash, used in github windows runners),
  # unhelpfully includes a version suffix in `uname -s` output, so handle that.
  # e.g. MINGW64_NT-10-0.19044
  kernel=$(uname -s | cut -d- -f1)
  uname_target="$(uname -m)-$kernel"

  case $uname_target in
    arm64-Darwin) target=aarch64-apple-darwin;;
    x86_64-Darwin) target=x86_64-apple-darwin;;
    x86_64-Linux) target=x86_64-unknown-linux-gnu;;
    x86_64-MINGW64_NT) target=x86_64-pc-windows-msvc;;
    x86_64-Windows_NT) target=x86_64-pc-windows-msvc;;
    *)
      # shellcheck disable=SC2016
      err 'Could not determine target from output of `uname -m`-`uname -s`, please use `--target`:' "$uname_target"
    ;;
  esac
fi

case $target in
  x86_64-pc-windows-msvc)
    extension=zip
    need unzip
    ;;
  *)
    extension=tar.gz
    need tar
    ;;
esac

archive="$releases/download/$tag/$crate-$tag-$target.$extension"

say "Repository:  $url"
say "Crate:       $crate"
say "Tag:         $tag"
say "Target:      $target"
say "Destination: $dest"
say "Archive:     $archive"

td=$(mktemp -d || mktemp -d -t tmp)

# ORD-03: download to a file first, verify its SHA-256, and only then
# extract. An explicitly supplied --sha256 wins; otherwise the pinned hash
# for this tag/target is used. With neither, refuse to install.
expected_sha256="${sha256:-$(pinned_sha256 "$tag" "$target")}"

if [ -z "$expected_sha256" ]; then
  err "no pinned SHA-256 for $tag/$target. Re-run with --sha256 <hash> (see SBOM.md), or add the verified hash to pinned_sha256() in install.sh."
fi

download "$archive" "$td/ord.$extension"

actual_sha256=$(sha256_file "$td/ord.$extension")

if [ "$actual_sha256" != "$expected_sha256" ]; then
  err "SHA-256 mismatch for $archive: got $actual_sha256, expected $expected_sha256. Refusing to install."
fi

say "SHA-256 verified: $actual_sha256"

if [ "$extension" = "zip" ]; then
  unzip -jd "$td" "$td/ord.zip"
else
  tar --directory "$td" --strip-components 1 -xzf "$td/ord.tar.gz"
fi

if [ -e "$dest/ord" ] && [ "$force" = false ]; then
  err "\`$dest/ord\` already exists"
else
  mkdir -p "$dest"
  cp "$td/ord" "$dest/ord"
  chmod 755 "$dest/ord"
fi

rm -rf "$td"
