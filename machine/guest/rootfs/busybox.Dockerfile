# Takes the static busybox out of the image toolchain-pins.env names by
# digest. Nothing runs at build time, so the build needs no emulation.
ARG BUSYBOX_IMAGE
FROM ${BUSYBOX_IMAGE} AS busybox

FROM scratch
COPY --from=busybox /bin/busybox /busybox
