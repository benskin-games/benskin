// Trunk calls these while it loads the game. The rest of the page's behaviour is in index.html.
export default function loader() {
  // Stops before the download, so an unsupported browser does not spend the player's data.
  if (!canRun()) throw new Error("This browser cannot run the game");

  letTheGameBeHeard();
  hideThePageBehindTheGame();

  const bar = document.getElementById("bar");
  const percent = document.getElementById("percent");
  return {
    // Trunk's own `total` is the size before wasm-opt, so the bar would stop at 75 %.
    onProgress({ current }) {
      bar.value = current;
      percent.textContent = `${Math.floor(100 * bar.position)} %`;
    },
    onSuccess() {
      started = true;
      // A crash during the start can come first. Its message must stay.
      const message = document.getElementById("loading").hidden;
      if (!message) document.getElementById("start").hidden = true;
    },
    onFailure: fail,
  };
}

// A canvas is see-through where the game draws with an opacity under 1, and the page behind it then turns
// windows and shop fronts white. A window of a computer has no such opacity, so nobody sees it there.
function hideThePageBehindTheGame() {
  const canvas = document.getElementById("game");
  const { getContext } = canvas;
  canvas.getContext = (kind, options) => getContext.call(canvas, kind, { ...options, alpha: false });
}

// A browser keeps a page silent until the player touches it or presses a key, and the game opens
// its sound before that. A page in the background goes silent too: only its picture stops by itself.
function letTheGameBeHeard() {
  const { prototype } = window.AudioContext ?? {};
  if (!prototype) return;
  // The game already holds the class when this runs, so only its methods can still be changed.
  const opened = new Set();
  const { resume } = prototype;
  prototype.resume = function () {
    opened.add(this);
    return resume.call(this);
  };
  const follow = () => {
    for (const context of opened) {
      if (context.state === "closed") {
        opened.delete(context);
        continue;
      }
      // Before the first touch the browser refuses, and the next touch asks again.
      (document.hidden ? context.suspend() : context.resume()).catch(() => {});
    }
  };
  for (const name of ["pointerdown", "pointerup", "touchend", "keydown", "visibilitychange"]) {
    document.addEventListener(name, follow, { capture: true, passive: true });
  }
}
