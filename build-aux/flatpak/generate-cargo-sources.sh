#!/usr/bin/env bash
#
# Generate the offline Cargo sources that the Flatpak build needs from Cargo.lock
#
# Used by both the README instructions and the CI workflow, so the generator is
# fetched from one place only: the upstream flatpak-builder-tools repository,
# pinned to a reviewed commit and verified against a SHA-256 checksum before it runs
#
# To update the generator: review the upstream changes, then change both values below
#
# Usage: build-aux/flatpak/generate-cargo-sources.sh [Cargo.lock] [output.json]

set -euo pipefail

TOOLS_REF="9d86d336a39b9af38b86f114b6ce5820fe260f91"
GENERATOR_SHA256="0a2db6be87d75910facef28ab46d4d6460802e8419ab850d0caa6a364d26b380"

lockfile="${1:-Cargo.lock}"
output="${2:-build-aux/flatpak/cargo-sources.json}"
url="https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/${TOOLS_REF}/cargo/flatpak-cargo-generator.py"

workdir="$(mktemp -d)"
trap 'rm -rf "${workdir}"' EXIT

curl --proto "=https" --tlsv1.2 -sSfLo "${workdir}/flatpak-cargo-generator.py" "${url}"
echo "${GENERATOR_SHA256}  ${workdir}/flatpak-cargo-generator.py" | sha256sum --check --quiet

pipx run "${workdir}/flatpak-cargo-generator.py" "${lockfile}" -o "${output}"
