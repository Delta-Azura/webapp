// Toutes les 0,2 s, un point rouge apparaît sur une case encore vide
// de l'écran, jusqu'à ce que tout soit recouvert.
(function () {
  const COLS = 20;
  const ROWS = 12;
  const DELAY = 200;

  const layer = document.createElement("div");
  layer.style.cssText =
    "position:fixed;inset:0;z-index:2147483647;pointer-events:none;overflow:hidden";
  document.body.appendChild(layer);

  // Diamètre = diagonale d'une case : chaque rond recouvre toute sa case.
  function resize() {
    const size = Math.hypot(innerWidth / COLS, innerHeight / ROWS) + 2;
    layer.style.setProperty("--d", size + "px");
  }
  resize();
  addEventListener("resize", resize);

  // Toutes les cases, dans un ordre aléatoire.
  const cells = [];
  for (let row = 0; row < ROWS; row++) {
    for (let col = 0; col < COLS; col++) cells.push([col, row]);
  }
  for (let i = cells.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [cells[i], cells[j]] = [cells[j], cells[i]];
  }

  const timer = setInterval(function () {
    const cell = cells.pop();
    if (!cell) return clearInterval(timer);
    const dot = document.createElement("div");
    dot.style.cssText =
      "position:absolute;border-radius:50%;background:#e00000;" +
      "width:var(--d);height:var(--d);transform:translate(-50%,-50%) scale(0);" +
      "transition:transform .25s ease-out;" +
      "left:" + ((cell[0] + 0.5) / COLS) * 100 + "%;" +
      "top:" + ((cell[1] + 0.5) / ROWS) * 100 + "%";
    layer.appendChild(dot);
    requestAnimationFrame(function () {
      dot.style.transform = "translate(-50%,-50%) scale(1)";
    });
  }, DELAY);
})();
