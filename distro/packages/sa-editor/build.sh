TERMUX_PKG_HOMEPAGE="@REPO_URL@"
TERMUX_PKG_DESCRIPTION="SA Editor (sae): fast, customizable terminal code editor with line numbers, syntax highlighting, themes, palette and git gutter"
TERMUX_PKG_LICENSE="Apache-2.0"
TERMUX_PKG_MAINTAINER="SA4C"
TERMUX_PKG_VERSION="1.0.0"
TERMUX_PKG_SKIP_SRC_EXTRACT=true
TERMUX_PKG_BUILD_IN_SRC=true
TERMUX_PKG_SUGGESTS="git, ripgrep, termux-api"

termux_step_pre_configure() {
	termux_setup_rust
}

termux_step_make() {
	mkdir -p "$TERMUX_PKG_SRCDIR"
	cp -r "$TERMUX_PKG_BUILDER_DIR/sae/." "$TERMUX_PKG_SRCDIR/"
	cd "$TERMUX_PKG_SRCDIR"
	cargo build --jobs "$TERMUX_MAKE_PROCESSES" --target "$CARGO_TARGET_NAME" --release
}

termux_step_make_install() {
	install -Dm755 "$TERMUX_PKG_SRCDIR/target/${CARGO_TARGET_NAME}/release/sae" "$TERMUX_PREFIX/bin/sae"
}
