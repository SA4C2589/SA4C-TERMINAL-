#!/usr/bin/env bash
# Builds a signed apt repository.
# usage: scripts/make-repo.sh <out-dir> <deb-dir>...
# env: GPG_KEY_ID (required for signing), GPG_PASSPHRASE (optional)
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck disable=SC1091
source "$ROOT/config/sa4c.conf"
OUT="$(realpath -m "${1:?out dir}")"; shift
POOL="$OUT/pool/$REPO_COMPONENT"
mkdir -p "$POOL"
for d in "$@"; do
  [[ -d $d ]] || continue
  while IFS= read -r -d '' f; do [[ -e "$POOL/$(basename "$f")" ]] || cp "$f" "$POOL/"; done < <(find "$d" -name '*.deb' -print0)
done

# keep only the newest $KEEP_VERSIONS of each package/arch in the *index* (history = rollback)
(
  cd "$POOL"
  for f in *.deb; do
    [[ -e $f ]] || continue
    echo "$(dpkg-deb -f "$f" Package)|$(dpkg-deb -f "$f" Architecture)|$(dpkg-deb -f "$f" Version)|$f"
  done | sort -t'|' -k1,1 -k2,2 -k3,3V \
    | awk -F'|' -v keep="$KEEP_VERSIONS" '
        {key=$1"|"$2; n[key]++; line[NR]=$0; k[NR]=key}
        END {for(i=1;i<=NR;i++){seen[k[i]]++; if (seen[k[i]] <= n[k[i]]-keep) {split(line[i],a,"|"); print a[4]}}}' \
    | xargs -r rm -f
)

cd "$OUT"
for arch in $ARCHS; do
  dir="dists/$REPO_SUITE/$REPO_COMPONENT/binary-$arch"
  mkdir -p "$dir"
  apt-ftparchive --arch "$arch" packages "pool/$REPO_COMPONENT" > "$dir/Packages"
  gzip -9kf "$dir/Packages"; xz -9kf "$dir/Packages"
  echo "  $arch: $(grep -c '^Package:' "$dir/Packages") packages"
done

cat > "$ROOT/.apt-release.conf" <<CONF
APT::FTPArchive::Release::Origin "SA4C";
APT::FTPArchive::Release::Label "SA4C";
APT::FTPArchive::Release::Suite "$REPO_SUITE";
APT::FTPArchive::Release::Codename "$REPO_SUITE";
APT::FTPArchive::Release::Architectures "$ARCHS";
APT::FTPArchive::Release::Components "$REPO_COMPONENT";
CONF
apt-ftparchive -c "$ROOT/.apt-release.conf" release "dists/$REPO_SUITE" > "dists/$REPO_SUITE/Release"
rm -f "$ROOT/.apt-release.conf"

if [[ -n ${GPG_KEY_ID:-} ]]; then
  gpgargs=(--batch --yes --pinentry-mode loopback --default-key "$GPG_KEY_ID")
  [[ -n ${GPG_PASSPHRASE:-} ]] && gpgargs+=(--passphrase "$GPG_PASSPHRASE")
  gpg "${gpgargs[@]}" -abs -o "dists/$REPO_SUITE/Release.gpg" "dists/$REPO_SUITE/Release"
  gpg "${gpgargs[@]}" --clearsign -o "dists/$REPO_SUITE/InRelease" "dists/$REPO_SUITE/Release"
  echo "signed with $GPG_KEY_ID"
else
  echo "WARNING: GPG_KEY_ID not set — repo is UNSIGNED and apt will refuse it" >&2
fi
