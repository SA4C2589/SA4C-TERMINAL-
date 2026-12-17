TERMUX_PKG_HOMEPAGE="@REPO_URL@"
TERMUX_PKG_DESCRIPTION="SA4C core: the sa package manager, doctor, profiles and AI helper"
TERMUX_PKG_LICENSE="Apache-2.0"
TERMUX_PKG_MAINTAINER="SA4C"
TERMUX_PKG_VERSION="1.0.0"
TERMUX_PKG_SKIP_SRC_EXTRACT=true
TERMUX_PKG_PLATFORM_INDEPENDENT=true
TERMUX_PKG_DEPENDS="apt, bash, coreutils, curl, dpkg, findutils, gawk, grep, jq, sed"
TERMUX_PKG_CONFFILES="etc/sa/sa.conf, etc/sa/mirrors.list"

termux_step_make_install() {
	local d="$TERMUX_PKG_BUILDER_DIR"
	local fix=(-e "1s|.*|#!${TERMUX_PREFIX}/bin/bash|" -e "s|@PREFIX@|${TERMUX_PREFIX}|g")

	install -Dm755 "$d/sa"    "$TERMUX_PREFIX/bin/sa"
	install -Dm755 "$d/sa-ai" "$TERMUX_PREFIX/libexec/sa/sa-ai"
	sed -i "${fix[@]}" "$TERMUX_PREFIX/bin/sa" "$TERMUX_PREFIX/libexec/sa/sa-ai"

	install -Dm644 "$d/sa.conf"      "$TERMUX_PREFIX/etc/sa/sa.conf"
	install -Dm644 "$d/mirrors.list" "$TERMUX_PREFIX/etc/sa/mirrors.list"
	install -Dm644 "$d/sa4c.sh"      "$TERMUX_PREFIX/etc/profile.d/sa4c.sh"
	sed -i "s|@PREFIX@|${TERMUX_PREFIX}|g" "$TERMUX_PREFIX/etc/profile.d/sa4c.sh"
	install -Dm644 "$d/completion.bash" "$TERMUX_PREFIX/share/bash-completion/completions/sa"

	mkdir -p "$TERMUX_PREFIX/share/sa/profiles" "$TERMUX_PREFIX/var/lib/sa/snapshots"
	install -m644 "$d"/profiles/*.list "$TERMUX_PREFIX/share/sa/profiles/"
}
