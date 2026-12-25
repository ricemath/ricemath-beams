# Gate image

This image holds the tools that `tools/gate.sh` needs. It has public tools only. It has no ricemath library source.

The image has Kotlin (`kotlinc`), Swift (`swift`) and PHP with the FFI extension (`php`, with `php-ffi`), besides the other tools.

## Build

From the repository root:

    docker build -t ricemath-gate docker/gate
    docker run --rm ricemath-gate check-tools.sh

## Versions

Change a tool version only in `versions.env`. The Dockerfile reads each version from that file. Do not write a version number in the Dockerfile.

## Build on GitHub

A push to `docker/gate/` on the base branch starts the workflow `gate-image`. You can also start it by hand. The workflow builds the image, checks the tools, and pushes it to ghcr.io.

## Use

A workflow that uses the image must name the digest (`ghcr.io/ricemath/ricemath-gate@sha256:...`), not a tag. The workflow prints the digest in its step summary.
