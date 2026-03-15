#!/usr/bin/env sh
# codescan installer
# Usage: curl -fsSL https://codescan.siiway.org/install.sh | sh
# Or with a specific version: CODESCAN_VERSION=v0.2.0 curl -fsSL ... | sh
set -eu

REPO="siiway/codescan"
BIN="codescan"
INSTALL_DIR="${CODESCAN_INSTALL_DIR:-/usr/local/bin}"

# ── Detect OS and architecture ────────────────────────────────────────────────
detect_target() {
    OS=$(uname -s)
    ARCH=$(uname -m)

    case "$OS" in
        Linux)
            case "$ARCH" in
                x86_64)  echo "x86_64-unknown-linux-musl" ;;
                aarch64) echo "aarch64-unknown-linux-musl" ;;
                arm64)   echo "aarch64-unknown-linux-musl" ;;
                *)       die "Unsupported Linux architecture: $ARCH" ;;
            esac
            ;;
        Darwin)
            case "$ARCH" in
                x86_64) echo "x86_64-apple-darwin" ;;
                arm64)  echo "aarch64-apple-darwin" ;;
                *)      die "Unsupported macOS architecture: $ARCH" ;;
            esac
            ;;
        *)
            die "Unsupported OS: $OS. On Windows, use install.ps1 instead."
            ;;
    esac
}

die() {
    printf '\033[31merror\033[0m: %s\n' "$1" >&2
    exit 1
}

info() {
    printf '\033[36minfo\033[0m:  %s\n' "$1"
}

ok() {
    printf '\033[32m ok\033[0m:   %s\n' "$1"
}

# ── Resolve version ───────────────────────────────────────────────────────────
if [ -z "${CODESCAN_VERSION:-}" ]; then
    info "Fetching latest release tag..."
    if command -v curl > /dev/null 2>&1; then
        VERSION=$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
            | grep '"tag_name"' | sed 's/.*"tag_name": *"\(.*\)".*/\1/')
    elif command -v wget > /dev/null 2>&1; then
        VERSION=$(wget -qO- "https://api.github.com/repos/${REPO}/releases/latest" \
            | grep '"tag_name"' | sed 's/.*"tag_name": *"\(.*\)".*/\1/')
    else
        die "curl or wget is required"
    fi
else
    VERSION="$CODESCAN_VERSION"
fi

[ -z "$VERSION" ] && die "Could not determine latest release version"
info "Installing codescan ${VERSION}"

# ── Download ──────────────────────────────────────────────────────────────────
TARGET=$(detect_target)
info "Detected target: ${TARGET}"

FILENAME="${BIN}-${VERSION}-${TARGET}.tar.gz"
URL="https://github.com/${REPO}/releases/download/${VERSION}/${FILENAME}"

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

info "Downloading ${URL}"
if command -v curl > /dev/null 2>&1; then
    curl -fsSL "$URL" -o "${TMP}/${FILENAME}"
else
    wget -qO "${TMP}/${FILENAME}" "$URL"
fi

# ── Extract ───────────────────────────────────────────────────────────────────
tar -xzf "${TMP}/${FILENAME}" -C "$TMP"

# ── Install ───────────────────────────────────────────────────────────────────
if [ -w "$INSTALL_DIR" ]; then
    mv "${TMP}/${BIN}" "${INSTALL_DIR}/${BIN}"
    chmod +x "${INSTALL_DIR}/${BIN}"
else
    info "Requesting sudo to install to ${INSTALL_DIR}"
    sudo mv "${TMP}/${BIN}" "${INSTALL_DIR}/${BIN}"
    sudo chmod +x "${INSTALL_DIR}/${BIN}"
fi

ok "codescan ${VERSION} installed to ${INSTALL_DIR}/${BIN}"
printf '\n'
"${INSTALL_DIR}/${BIN}" --version
