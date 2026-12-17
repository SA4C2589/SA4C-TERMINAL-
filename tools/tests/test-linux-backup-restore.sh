#!/system/bin/sh
# Host/CI regression test for the SA4C Linux rootfs backup and restore scripts.
set -eu
SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")/../../app/src/main/assets/shell" && pwd)"
BACKUP_SCRIPT="$SCRIPT_DIR/sa4c-backup"
RESTORE_SCRIPT="$SCRIPT_DIR/sa4c-restore"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
export SA4C_PREFIX="$TMP/private/usr"
export HOME="$TMP/home"
mkdir -p "$SA4C_PREFIX" "$HOME" "$TMP/private/distro/debian/etc"
ROOT="$TMP/private/distro/debian"
printf 'installed\n' > "$ROOT/.sa4c-installed"
printf 'original-config\n' > "$ROOT/etc/sa4c.conf"

# Backup must create a complete gzip archive outside the rootfs.
sh "$BACKUP_SCRIPT" debian "$TMP/debian.tar.gz"
gzip -t "$TMP/debian.tar.gz"
tar -tzf "$TMP/debian.tar.gz" | grep -qx './.sa4c-installed'

# A symlinked destination parent must not bypass the rootfs exclusion.
ln -s "$ROOT" "$TMP/rootfs-alias"
if sh "$BACKUP_SCRIPT" debian "$TMP/rootfs-alias/should-not-exist.tar.gz" >/dev/null 2>&1; then
  echo "FAIL: symlinked rootfs destination was accepted" >&2
  exit 1
fi
[ ! -e "$ROOT/should-not-exist.tar.gz" ]

# A symlink used as the output file itself is rejected without touching its target.
ln -s "$ROOT/etc/sa4c.conf" "$TMP/output-link.tar.gz"
if sh "$BACKUP_SCRIPT" debian "$TMP/output-link.tar.gz" >/dev/null 2>&1; then
  echo "FAIL: symlink output file was accepted" >&2
  exit 1
fi
grep -qx 'original-config' "$ROOT/etc/sa4c.conf"

# Restore rejects a symlink archive input.
ln -s "$TMP/debian.tar.gz" "$TMP/backup-link.tar.gz"
if sh "$RESTORE_SCRIPT" debian "$TMP/backup-link.tar.gz" >/dev/null 2>&1; then
  echo "FAIL: symlink backup input was accepted" >&2
  exit 1
fi

# An interrupted prior staging directory must be preserved, not recursively deleted.
mkdir -p "$TMP/private/distro/debian.restore-staging"
printf 'keep-me\n' > "$TMP/private/distro/debian.restore-staging/recovery-note.txt"
if sh "$RESTORE_SCRIPT" debian "$TMP/debian.tar.gz" >/dev/null 2>&1; then
  echo "FAIL: pre-existing restore staging directory was accepted" >&2
  exit 1
fi
grep -qx 'keep-me' "$TMP/private/distro/debian.restore-staging/recovery-note.txt"
rm -rf "$TMP/private/distro/debian.restore-staging"

# Restore rejects a symlinked distro parent without touching its target.
mv "$TMP/private/distro" "$TMP/real-distro"
ln -s "$TMP/real-distro" "$TMP/private/distro"
if sh "$RESTORE_SCRIPT" debian "$TMP/debian.tar.gz" >/dev/null 2>&1; then
  echo "FAIL: symlinked distro parent was accepted" >&2
  exit 1
fi
grep -qx 'original-config' "$TMP/real-distro/debian/etc/sa4c.conf"
rm "$TMP/private/distro"
mv "$TMP/real-distro" "$TMP/private/distro"

# Restore rejects a symlinked active root without changing its target.
mv "$ROOT" "$TMP/root-target"
ln -s "$TMP/root-target" "$ROOT"
if sh "$RESTORE_SCRIPT" debian "$TMP/debian.tar.gz" >/dev/null 2>&1; then
  echo "FAIL: symlink rootfs path was accepted" >&2
  exit 1
fi
grep -qx 'original-config' "$TMP/root-target/etc/sa4c.conf"
rm "$ROOT"
mv "$TMP/root-target" "$ROOT"

# Restore rejects symlinked staging and recovery paths without touching targets.
ln -s "$TMP/private/distro/debian" "$TMP/private/distro/debian.restore-staging"
if sh "$RESTORE_SCRIPT" debian "$TMP/debian.tar.gz" >/dev/null 2>&1; then
  echo "FAIL: symlink staging path was accepted" >&2
  exit 1
fi
rm "$TMP/private/distro/debian.restore-staging"
ln -s "$TMP/private/distro/debian" "$TMP/private/distro/debian.pre-restore-backup"
if sh "$RESTORE_SCRIPT" debian "$TMP/debian.tar.gz" >/dev/null 2>&1; then
  echo "FAIL: symlink recovery path was accepted" >&2
  exit 1
fi
rm "$TMP/private/distro/debian.pre-restore-backup"

# Restore must replace the environment while preserving the previous rootfs.
printf 'modified-config\n' > "$ROOT/etc/sa4c.conf"
sh "$RESTORE_SCRIPT" debian "$TMP/debian.tar.gz"
grep -qx 'original-config' "$ROOT/etc/sa4c.conf"
grep -qx 'modified-config' "$TMP/private/distro/debian.pre-restore-backup/etc/sa4c.conf"

# A corrupt archive must be rejected without changing the active environment.
rm -rf "$TMP/private/distro/debian.pre-restore-backup"
printf 'not-a-gzip-archive\n' > "$TMP/corrupt.tar.gz"
if sh "$RESTORE_SCRIPT" debian "$TMP/corrupt.tar.gz" >/dev/null 2>&1; then
  echo "FAIL: corrupt archive was accepted" >&2
  exit 1
fi
grep -qx 'original-config' "$ROOT/etc/sa4c.conf"

echo "PASS: backup/restore round-trip, previous-rootfs preservation, and corrupt-archive rejection"
