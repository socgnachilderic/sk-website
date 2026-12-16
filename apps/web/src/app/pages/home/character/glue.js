// The boundary between the page (Rust) and the character's scene, a separate
// bundle loaded on demand: three.js never weighs on the page's first load.

/**
 * The scene drawn on `canvas`, or null when the 3D must not run. On a page
 * rendered by the server, the script after the canvas (see `start_script` in
 * mod.rs) already started it while the page was read: adopt that one. After a
 * navigation in the browser, start it here, on the same conditions.
 */
export async function mountCharacter(url, canvas) {
  const early = window.skCharacter;
  if (early?.canvas === canvas) {
    delete window.skCharacter;
    return early.scene;
  }
  if (!canAnimate()) {
    return null;
  }
  const { mount } = await import(url);
  return mount(canvas);
}

// Keep in step with `start_script` in mod.rs.
function canAnimate() {
  const connection = navigator.connection;
  if (
    matchMedia("(prefers-reduced-motion: reduce)").matches ||
    (connection && (connection.saveData || /2g|3g/.test(connection.effectiveType ?? ""))) ||
    !("IntersectionObserver" in window && "ResizeObserver" in window)
  ) {
    return false;
  }
  // three.js needs WebGL 2: ask for it here, quietly, rather than let the
  // renderer fail with an error in the console.
  const probe = document.createElement("canvas").getContext("webgl2");
  probe?.getExtension("WEBGL_lose_context")?.loseContext();
  return probe !== null;
}
