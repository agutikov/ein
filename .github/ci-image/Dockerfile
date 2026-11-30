# The image every Linux test job of CI runs in (per-commit.yml, nightly.yml,
# and release.yml's gate, jobs-cross-diff and no-default-features), and
# `utils/ci_container.sh` here: so a job installs nothing before it runs, and
# the Graphviz that lays the views out moves only when this file does.
#
# `utils/ci_image.sh` names it, builds it and pushes it: its tag carries this
# file's hash and the toolchain `ein.rs/rust-toolchain.toml` pins, so an edit
# here, or a new pin, is a new image, and `utils/check_gate_steps.py` fails
# until every job of the workflows names it (`utils/ci_image.sh pin`).
#
# What it holds is what the jobs installed on the runner:
#
# - **Ubuntu 26.04's x86-64-v3 build of every package**, which is what the
#   `ubuntu-26.04` runner installs (its apt log unpacked `*_amd64v3.deb`). It
#   is not the baseline build's Graphviz: the amd64v3 `libpathplan`
#   contracts its orientation test into a fused multiply-add, and 14.1.2's
#   spline router fell back on views the baseline build routes. It needs an
#   x86-64-v3 CPU, which GitHub's runners have. `--variant none` to
#   `utils/ci_image.sh` builds the baseline, a local image never pushed.
# - **`graphviz` with `libgvplugin-neato-layout8`**, `fdp`'s layout: every KB
#   view suggests `fdp`, and 26.04's `graphviz` links `fdp` to `dot` with no
#   plugin behind it, so without it `fdp` refuses every graph and
#   `run_tests.sh` exits 127. 24.04's archive has no such package (its
#   `libgvc6` carries the plugin), so it is installed only where the archive
#   has it.
# - **`python3`**, 3.14 on 26.04, what `setup-python` gave the jobs.
# - **`cmake` and `g++`** for `snmalloc`, which the `ein` binary links.
# - **rustup's toolchain**, the pin's, with `rustfmt` and `clippy`, under
#   `/opt`, writable by every user: the jobs run as the runner's uid, not
#   root, and cargo writes its registry there.
# - `git` for `actions/checkout` and EinAf's build script, `zstd` for the
#   cache action's archives, and `LANG=C.UTF-8` as on the runner.

ARG BASE=ubuntu:26.04
FROM ${BASE}
ARG VARIANT=amd64v3
ARG TOOLCHAIN

LABEL org.opencontainers.image.source="https://github.com/agutikov/ein"
LABEL org.opencontainers.image.description="Ein's CI: Ubuntu 26.04 amd64v3, Graphviz with fdp, Python, cmake and g++, the pinned Rust toolchain"

ENV DEBIAN_FRONTEND=noninteractive LANG=C.UTF-8
RUN if [ -n "${VARIANT}" ]; then \
        echo "APT::Architecture-Variants \"${VARIANT}\";" > /etc/apt/apt.conf.d/99variant; fi \
    && apt-get update \
    && plugin="$(apt-cache show libgvplugin-neato-layout8 >/dev/null 2>&1 \
                 && echo libgvplugin-neato-layout8 || true)" \
    && apt-get install -y \
        graphviz ${plugin} python3 cmake g++ make curl ca-certificates git pkg-config zstd \
    && rm -rf /var/lib/apt/lists/*

ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:$PATH
RUN test -n "${TOOLCHAIN}" \
    && curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal \
        --default-toolchain "${TOOLCHAIN}" -c rustfmt -c clippy \
    && chmod -R a+rwX /opt/rustup /opt/cargo
