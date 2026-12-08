# The sling node's runtime image. Nothing is compiled here: the release
# workflow builds the node once per architecture, on a native runner, and this
# image holds that binary, the same file as in the release's
# cartesi-sling-node-* tarball. The build context is a directory that holds
# <arch>/cartesi-sling-node for each platform built.
#
# The base is the distribution of those runners, so the binary runs on the C
# and C++ libraries it was linked against.
ARG UBUNTU_VERSION=24.04
FROM ubuntu:${UBUNTU_VERSION}

ARG TARGETARCH
ARG RELEASE_TAG
ARG GIT_COMMIT
ARG CARTESI_MACHINE_VERSION

LABEL org.opencontainers.image.title="sling-node" \
      org.opencontainers.image.description="Cartesi sling node (validator)" \
      org.opencontainers.image.source="https://github.com/cartesi/sequencer" \
      org.opencontainers.image.version="${RELEASE_TAG}" \
      org.opencontainers.image.revision="${GIT_COMMIT}" \
      org.cartesi.sequencer.release-tag="${RELEASE_TAG}" \
      org.cartesi.cartesi-machine.version="${CARTESI_MACHINE_VERSION}"

# The emulator is linked into the binary. What the binary still loads when it
# starts: libslirp, GNU OpenMP and the C++ runtime. The certificates are for
# the node's HTTP client, which needs the system's on Linux even for a
# plain-http endpoint, and for AWS KMS.
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libgomp1 \
    libslirp0 \
    libstdc++6 \
    && rm -rf /var/lib/apt/lists/*

COPY --chmod=755 ${TARGETARCH}/cartesi-sling-node /usr/local/bin/cartesi-sling-node

ENTRYPOINT ["/usr/local/bin/cartesi-sling-node"]
CMD []
