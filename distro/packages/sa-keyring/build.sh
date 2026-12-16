TERMUX_PKG_HOMEPAGE="@REPO_URL@"
TERMUX_PKG_DESCRIPTION="GPG public key used to verify the SA4C package repository"
TERMUX_PKG_LICENSE="Apache-2.0"
TERMUX_PKG_MAINTAINER="SA4C"
TERMUX_PKG_VERSION="1.0"
TERMUX_PKG_SKIP_SRC_EXTRACT=true
TERMUX_PKG_PLATFORM_INDEPENDENT=true

termux_step_make_install() {
	if [ ! -f "$TERMUX_PKG_BUILDER_DIR/sa4c.gpg" ]; then
		termux_error_exit "sa4c.gpg is missing. Run scripts/gen-keys.sh first (see README)."
	fi
	install -Dm644 "$TERMUX_PKG_BUILDER_DIR/sa4c.gpg" "$TERMUX_PREFIX/etc/apt/trusted.gpg.d/sa4c.gpg"
}
