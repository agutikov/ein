#!/usr/bin/env bash
#
# ci_image.sh — the image CI's Linux test jobs run in, built from
# `.github/ci-image/Dockerfile`: its name, its build, its push, and the
# workflows' pin of it.
#
#     utils/ci_image.sh tag        # its name, as every job's `container:` writes it
#     utils/ci_image.sh build      # build it here (`docker build --pull`)
#     utils/ci_image.sh push       # push it to ghcr.io, after `docker login ghcr.io`
#     utils/ci_image.sh pin        # write its name into every job of the three workflows
#     utils/ci_image.sh tag|build --image ubuntu:24.04 --variant none   # a local variant
#
# **The name is the content**: `ghcr.io/agutikov/ein-ci:BASE-VARIANT-rustPIN-HASH`,
# BASE and VARIANT the Dockerfile's `ARG` defaults, PIN the channel
# `ein.rs/rust-toolchain.toml` pins, HASH the first eight hex digits of the
# Dockerfile's SHA-256. An edit to the Dockerfile or a new pin is a new name:
# `utils/check_gate_steps.py`, a step of the gate, fails until every job of
# the workflows names it, and a job cannot start until it is pushed. A change
# is: edit, `build`, `utils/ci_container.sh` on it, `push`, `pin`, commit, and
# the user pushes the commit. **A pushed name is never pushed again**: the
# same Dockerfile built another day installs that day's packages, so `push`
# refuses a name the registry already has, and a rebuild that should reach CI
# is an edit (a comment will do) that gives it a new name.
#
# `--image` and `--variant` (`none`: the baseline build) name a local variant,
# `ein-ci-local:…`, which `utils/ci_container.sh` runs the gate in and which
# `push` and `pin` refuse. `slug` prints the name's BASE-VARIANT part, which
# `ci_container.sh` names its checkout by. It needs `docker`, or `$CONTAINER`,
# a docker-compatible CLI, for `build` and `push`.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONTAINER="${CONTAINER:-docker}"
DOCKERFILE="${ROOT}/.github/ci-image/Dockerfile"
REPO="ghcr.io/agutikov/ein-ci"
LOCAL_REPO="ein-ci-local"
WORKFLOWS=( per-commit nightly release )

if [[ $# -eq 0 || "$1" == "-h" || "$1" == "--help" ]]; then
    awk 'NR>2 && !/^#/ {exit} NR>2 {sub(/^# ?/, ""); print}' "${BASH_SOURCE[0]}"
    exit 0
fi
CMD="$1"; shift

DEFAULT_BASE="$(sed -n 's/^ARG BASE=//p' "${DOCKERFILE}")"
DEFAULT_VARIANT="$(sed -n 's/^ARG VARIANT=//p' "${DOCKERFILE}")"
BASE="${DEFAULT_BASE}"
VARIANT="${DEFAULT_VARIANT}"
while (( $# )); do
    case "$1" in
        --image)   BASE="$2"; shift 2 ;;
        --variant) VARIANT="$2"; [[ "${VARIANT}" == none ]] && VARIANT=""; shift 2 ;;
        *) echo "error: unknown argument '$1' (see --help)" >&2; exit 2 ;;
    esac
done
if [[ -z "${DEFAULT_BASE}" ]]; then
    echo "error: ${DOCKERFILE} has no 'ARG BASE=…' line" >&2
    exit 2
fi

TOOLCHAIN="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "${ROOT}/ein.rs/rust-toolchain.toml")"
HASH="$(sha256sum "${DOCKERFILE}" | cut -c1-8)"
SLUG="$(echo "${BASE}" | tr ':/' '--')${VARIANT:+-${VARIANT}}"
if [[ "${BASE}" == "${DEFAULT_BASE}" && "${VARIANT}" == "${DEFAULT_VARIANT}" ]]; then
    LOCAL=0; TAG="${REPO}:${SLUG}-rust${TOOLCHAIN}-${HASH}"
else
    LOCAL=1; TAG="${LOCAL_REPO}:${SLUG}-rust${TOOLCHAIN}-${HASH}"
fi

refuse_local() {
    if (( LOCAL )); then
        echo "error: ${TAG} is a local variant; only ${REPO}'s image is pushed and pinned" >&2
        exit 2
    fi
}

case "${CMD}" in
    tag)  echo "${TAG}" ;;
    slug) echo "${SLUG}" ;;
    build)
        echo "── building ${TAG}" >&2
        "${CONTAINER}" build --pull -t "${TAG}" \
            --build-arg BASE="${BASE}" --build-arg VARIANT="${VARIANT}" \
            --build-arg TOOLCHAIN="${TOOLCHAIN}" \
            -f "${DOCKERFILE}" "$(dirname "${DOCKERFILE}")"
        # What the gate needs of it, or the build fails here and not in CI.
        "${CONTAINER}" run --rm "${TAG}" bash -ec '
            . /etc/os-release; echo "── ${PRETTY_NAME}"
            dot -V 2>&1 | sed "s/^/── /"
            echo "graph { a }" | fdp -Tsvg >/dev/null; echo "── fdp lays a graph out"
            echo "── $(python3 --version), $(rustc --version)"' >&2
        echo "${TAG}"
        ;;
    push)
        refuse_local
        if ! "${CONTAINER}" image inspect "${TAG}" >/dev/null 2>&1; then
            echo "error: no image ${TAG} here: run 'utils/ci_image.sh build' first" >&2
            exit 1
        fi
        if "${CONTAINER}" manifest inspect "${TAG}" >/dev/null 2>&1; then
            echo "error: ${TAG} is in the registry already, and a pushed name keeps its content." >&2
            echo "       For a new image, edit ${DOCKERFILE#"${ROOT}/"} and build again." >&2
            exit 1
        fi
        "${CONTAINER}" push "${TAG}"
        ;;
    pin)
        refuse_local
        for w in "${WORKFLOWS[@]}"; do
            f="${ROOT}/.github/workflows/${w}.yml"
            sed -E -i "s#${REPO//./\\.}:[A-Za-z0-9._-]+#${TAG}#g" "${f}"
            echo "${f#"${ROOT}/"}: $(grep -c "${TAG}" "${f}") job(s) on ${TAG}" >&2
        done
        ;;
    *) echo "error: unknown command '${CMD}' (see --help)" >&2; exit 2 ;;
esac
