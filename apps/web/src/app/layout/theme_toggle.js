// Colour theme of the page, kept on <html data-theme> and in localStorage.
// The inline script of the document head applies the stored theme before the
// first paint; without one, the stylesheet follows the system preference.

const root = document.documentElement;
const STORAGE_KEY = "theme";

export function currentTheme() {
  const theme = root.dataset.theme;
  if (theme === "dark" || theme === "light") return theme;
  return matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
}

// Switches to the other theme and returns it. The new ink floods the page in
// a wave, from the top down, unless the visitor prefers less motion.
export function toggleTheme() {
  const next = currentTheme() === "dark" ? "light" : "dark";
  const apply = () => {
    root.dataset.theme = next;
    try {
      localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // Storage refused (private mode): the choice lasts until the page closes.
    }
  };
  if (!document.startViewTransition || matchMedia("(prefers-reduced-motion: reduce)").matches) {
    apply();
    return next;
  }
  document.startViewTransition(apply).ready.then(() => {
    root.animate(waveFrames(), {
      duration: 1050,
      easing: "cubic-bezier(.65, 0, .35, 1)",
      pseudoElement: "::view-transition-new(root)",
    });
  });
  return next;
}

// Clip paths of the new snapshot: a band whose lower edge is the sum of two
// sines, sweeping from above the viewport to below it.
function waveFrames() {
  const width = innerWidth;
  const height = innerHeight;
  const amplitude = Math.max(18, height * 0.035);
  const points = 36;
  const steps = 14;
  const frames = [];
  for (let step = 0; step <= steps; step += 1) {
    const progress = step / steps;
    const base = -amplitude * 2 + progress * (height + amplitude * 4);
    const phase = progress * Math.PI * 3;
    const edge = [];
    for (let point = points; point >= 0; point -= 1) {
      const across = point / points;
      const x = width * across;
      const y = base
        + amplitude * Math.sin(across * Math.PI * 3 + phase)
        + amplitude * 0.4 * Math.sin(across * Math.PI * 7 - phase * 1.4);
      edge.push(`${x.toFixed(1)}px ${y.toFixed(1)}px`);
    }
    frames.push({ clipPath: `polygon(0px -10px, ${width}px -10px, ${edge.join(", ")})` });
  }
  return frames;
}
