#!/usr/bin/env bash
# Build the character and its test page into web/dist/ (run ./fetch.sh once first).
#   ./build.sh character PATH/TO/Base_nude_mesh.fbx   textures, Blender export, gltfpack (a few minutes)
#   ./build.sh page                                   textures and the page's bundle (instant)
set -euo pipefail

root="$(cd "$(dirname "$0")" && pwd)"
bin="$root/tools/bin"
dist="$root/web/dist"
mkdir -p "$dist"

textures() {
    python3 "$root/blender/make_textures.py" "$root/assets/textures"
    cp "$root"/assets/textures/matcap-*.webp "$root/assets/textures/shadow.png" "$dist/"
}

character() {
    local source raw="$root/build/character.glb"
    source="$(realpath "$1")"
    mkdir -p "$root/build"
    (cd "$root/blender" && blender --background --factory-startup --python figurine.py -- \
        --source "$source" --textures ../assets/textures --export "$raw")
    # -cc: meshopt compression tuned for gzip or brotli on top. -km, -kn: keep the
    # material and node names, which the page uses to set matcaps and turn the head.
    "$bin/gltfpack" -i "$raw" -o "$dist/character.glb" -cc -km -kn
}

page() {
    NODE_PATH="$root/tools/node_modules" "$bin/esbuild" "$root/web/main.js" \
        --bundle --minify --format=esm --target=es2022 --legal-comments=linked --outfile="$dist/main.js"
}

case "${1:-}" in
    character)
        textures
        character "${2:?path to Base_nude_mesh.fbx}"
        ;;
    page)
        textures
        page
        ;;
    *)
        echo "usage: $0 character PATH/TO/Base_nude_mesh.fbx | page" >&2
        exit 2
        ;;
esac
