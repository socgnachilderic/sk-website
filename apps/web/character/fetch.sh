#!/usr/bin/env bash
# Fetch the third-party tools of the character build into tools/ (git-ignored), pinned and
# checked against their published hashes. No Node: npm packages are plain
# tarballs read straight from the registry. Linux x86-64.
#   three.js  the renderer, bundled into the page by esbuild
#   esbuild   bundles, tree-shakes and minifies the page (standalone binary)
#   gltfpack  quantizes and compresses the character (built from source)
set -euo pipefail

THREE_VERSION=0.187.0
THREE_INTEGRITY=sha512-Qiu7R+Cmh8CstZsY1uJOSWnVlfo7ZtNLV7mF8Jltk3LB3AtDu9cRZlcnRKkAk8Y4z6KKw35z7Y7Urd7jWY8etA==
ESBUILD_VERSION=0.28.2
ESBUILD_INTEGRITY=sha512-4xTZr1FUmSoQW4XIWmit3tzQrUTZM+N3P0XV8xROKYF50XfI7xeO90+1bZvNwxIufQ9hDQVRJH5YhgPVF8A/HQ==
MESHOPTIMIZER_VERSION=1.3
MESHOPTIMIZER_SHA256=ca4f47d451201593904b9e3067fa54b65db94bc34ab5173864950862b748a145

tools="$(cd "$(dirname "$0")" && pwd)/tools"
work="$tools/.download"
rm -rf "$work"
mkdir -p "$tools/bin" "$work"

download() {
    curl --fail --silent --show-error --location --output "$2" "$1"
}

# npm_package URL INTEGRITY DEST: unpack a registry tarball into DEST.
npm_package() {
    local archive
    archive="$work/$(basename "$1")"
    download "$1" "$archive"
    if [[ "sha512-$(openssl dgst -sha512 -binary "$archive" | base64 -w0)" != "$2" ]]; then
        echo "integrity mismatch: $1" >&2
        exit 1
    fi
    rm -rf "$3"
    mkdir -p "$3"
    tar -xzf "$archive" -C "$3" --strip-components=1
}

npm_package "https://registry.npmjs.org/three/-/three-$THREE_VERSION.tgz" "$THREE_INTEGRITY" "$tools/node_modules/three"
npm_package "https://registry.npmjs.org/@esbuild/linux-x64/-/linux-x64-$ESBUILD_VERSION.tgz" "$ESBUILD_INTEGRITY" "$work/esbuild"
install -m 755 "$work/esbuild/bin/esbuild" "$tools/bin/esbuild"

archive="$work/meshoptimizer-$MESHOPTIMIZER_VERSION.tar.gz"
download "https://github.com/zeux/meshoptimizer/archive/refs/tags/v$MESHOPTIMIZER_VERSION.tar.gz" "$archive"
echo "$MESHOPTIMIZER_SHA256  $archive" | sha256sum --check --quiet
tar -xzf "$archive" -C "$work"
cmake -S "$work/meshoptimizer-$MESHOPTIMIZER_VERSION" -B "$work/build" -DMESHOPT_BUILD_GLTFPACK=ON -DCMAKE_BUILD_TYPE=Release > /dev/null
cmake --build "$work/build" --target gltfpack --parallel > /dev/null
install -m 755 "$work/build/gltfpack" "$tools/bin/gltfpack"

rm -rf "$work"
echo "three.js $THREE_VERSION, esbuild $("$tools/bin/esbuild" --version), $("$tools/bin/gltfpack" -v 2>&1 | head -n 1) in $tools"
