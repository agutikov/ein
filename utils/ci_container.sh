#!/usr/bin/env bash
#
# ci_container.sh — the gate, the nightly or the dev host in CI's own image,
# so that what CI runs can be run before a push. M1f S1f.5.17.
#
#     utils/ci_container.sh                          # ./run_tests.sh in CI's image
#     utils/ci_container.sh --nightly                # ./run_tests.sh --nightly there
#     utils/ci_container.sh --dev-host               # ./run_tests.sh --dev-host there (M1f S1f.5.27)
#     utils/ci_container.sh --image ubuntu:24.04 --variant none   # in a local variant
#     utils/ci_container.sh --tests-only -p ein-render --test dot_wellformed
#     utils/ci_container.sh --shell                  # a shell in the checkout instead
#
# Every argument but --image, --variant and --shell goes to ./run_tests.sh.
#
# **The image is CI's**, `utils/ci_image.sh tag`, built from
# `.github/ci-image/Dockerfile`, which says what it holds and why (Ubuntu
# 26.04's x86-64-v3 packages, Graphviz with `fdp`'s layout, the pinned
# toolchain). Missing here, it is pulled from ghcr.io, and built from the
# Dockerfile where the registry does not have it yet, which is how a changed
# Dockerfile is checked before `utils/ci_image.sh push`. `--image` and
# `--variant` (`none`: the baseline build) run a local variant of it,
# `utils/ci_image.sh build`'s, built when missing.
#
# **What it checks is HEAD as committed**, not the working tree: the checkout
# is a clone of this repository under `build/ci-container/<base>-<variant>/`,
# moved to HEAD's commit on every run, and its `ein.rs/target` stays there
# between runs (the gate's own `TMPDIR` is under its `build/`). Commit first.
# It runs as your user, so nothing it writes under `build/` is root's, as CI's
# jobs run as the runner's. It needs `docker` (or `$CONTAINER`, a
# docker-compatible CLI) and an x86-64-v3 CPU.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONTAINER="${CONTAINER:-docker}"
export CONTAINER
IMAGE_ARGS=()
SHELL_ONLY=0
ARGS=()

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
    awk 'NR>2 && !/^#/ {exit} NR>2 {sub(/^# ?/, ""); print}' "${BASH_SOURCE[0]}"
    exit 0
fi
while (( $# )); do
    case "$1" in
        --image|--variant) IMAGE_ARGS+=( "$1" "$2" ); shift 2 ;;
        --shell)           SHELL_ONLY=1; shift ;;
        *)                 ARGS+=( "$1" ); shift ;;
    esac
done

if ! command -v "${CONTAINER}" >/dev/null 2>&1; then
    echo "error: no ${CONTAINER} on PATH — set \$CONTAINER to a docker-compatible CLI." >&2
    exit 127
fi

IMAGE_TOOL="${ROOT}/utils/ci_image.sh"
TAG="$("${IMAGE_TOOL}" tag ${IMAGE_ARGS[@]+"${IMAGE_ARGS[@]}"})"
WORK="${ROOT}/build/ci-container/$("${IMAGE_TOOL}" slug ${IMAGE_ARGS[@]+"${IMAGE_ARGS[@]}"})"
mkdir -p "${WORK}"

# The image: CI's pulled, or built where the registry has no such name yet.
if ! "${CONTAINER}" image inspect "${TAG}" >/dev/null 2>&1; then
    if [[ "${TAG}" == ghcr.io/* ]] && "${CONTAINER}" pull "${TAG}"; then
        :
    else
        "${IMAGE_TOOL}" build ${IMAGE_ARGS[@]+"${IMAGE_ARGS[@]}"} >&2
    fi
fi

# The checkout: a clone of this repository, at HEAD's commit.
HEAD="$(git -C "${ROOT}" rev-parse HEAD)"
if [[ ! -d "${WORK}/src/.git" ]]; then
    git clone -q --no-hardlinks "${ROOT}" "${WORK}/src"
fi
git -C "${WORK}/src" fetch -q "${ROOT}" "+refs/heads/*:refs/remotes/host/*"
git -C "${WORK}/src" checkout -q --detach "${HEAD}"
git -C "${WORK}/src" clean -q -fdx -e ein.rs/target -e build

# Mounted at its own path, not a short one: the tests bake
# `CARGO_MANIFEST_DIR` into their binaries, and the golden's sweep makes a
# rendering portable by replacing the repo root's text with `<repo>`, so a
# root of `/w` rewrote every `/w…` in 1 446 renderings (2026-11-08).
SRC="${WORK}/src"
RUN=( "${CONTAINER}" run --rm --user "$(id -u):$(id -g)" -e HOME=/tmp
      -v "${SRC}:${SRC}" -w "${SRC}" )
"${RUN[@]}" "${TAG}" bash -c '
    . /etc/os-release; echo "── ${PRETTY_NAME}"
    dot -V 2>&1 | sed "s/^/── /"
    printf "── libpathplan4 %s %s\n" "$(dpkg-query -W -f "\${Version}" libpathplan4)" \
        "$(dpkg -s libpathplan4 | sed -n "s/^Architecture-Variant: //p")"
    echo "graph {}" | dot -K- -Tsvg 2>&1 | sed -n "s/^ *Use one of: */── layouts: /p"
    echo "── $(python3 --version), $(rustc --version)"
    echo "── checkout $(git log -1 --format="%h %s" | cut -c1-70)"' >&2
if (( SHELL_ONLY )); then
    exec "${CONTAINER}" run --rm -it --user "$(id -u):$(id -g)" -e HOME=/tmp \
        -v "${SRC}:${SRC}" -w "${SRC}" "${TAG}" bash
fi
exec "${RUN[@]}" "${TAG}" ./run_tests.sh "${ARGS[@]}"
