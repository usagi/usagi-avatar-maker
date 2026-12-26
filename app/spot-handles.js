// The movable patches, handled on the rabbit itself. A tap on the coat puts one down, a ring
// around each moves it, and the knob on the chosen ring sizes it. Dragging anywhere else still
// turns the rabbit. The engine says where the coat was touched and where each ring belongs; this
// file holds only the gestures. The sliders on the sheet do the same by keyboard.
const TAP = 6, HELD = 600, LEAST = 20;

/** The ring's radius on screen: a little outside the patch, and never too small for a finger. */
export const ringRadius = (radius, height) => Math.max(LEAST, radius * height * 1.12 + 5);
/** The size after the knob moved outward by `by` pixels, for a patch now `radius` pixels wide: the
    ring keeps up with the finger, also from the least ring, which is drawn wider than its patch. */
export const resized = (size, radius, by) =>
  Math.sign(size) * Math.round(Math.min(100, Math.max(4, Math.abs(size) * (1 + by / (1.12 * Math.max(1, radius))))));
/** The answer of the engine as stored percentages, or null where no patch goes. */
export const placeOf = touch => touch?.length === 2 ? Array.from(touch, v => Math.round(v * 100)) : null;

/**
 * touch(x, y): the coat under a point of the picture, 0..1 (or a promise of it).
 * size(i): a patch's signed size, 0 when unused. place, move, resize: edits, `first` once a drag.
 */
export function mountSpotHandles({ canvas, touch, size, wanted, place, move, resize, select, refuse }) {
  const layer = document.createElement("div");
  layer.className = "spot-layer";
  layer.hidden = true;
  layer.setAttribute("aria-hidden", "true");
  let centres = [], radii = [], chosen = 0, drag = null, tap = null;

  const point = event => {
    const box = canvas.getBoundingClientRect();
    return [event.clientX - box.left, event.clientY - box.top];
  };
  const ask = ([x, y]) => touch(x / canvas.clientWidth, y / canvas.clientHeight);

  // The engine may be a frame behind the finger. Only the latest place is worth asking about.
  async function follow(now) {
    if (now.asking) return;
    now.asking = true;
    try {
      while (now.aim) {
        const aim = now.aim;
        now.aim = null;
        const to = placeOf(await ask(aim));
        if (now.stopped) return;
        if (!to) continue;
        move(now.i, to, now.first);
        now.first = false;
      }
    } finally { now.asking = false; }
  }
  const rings = [0, 1, 2, 3].map(i => {
    const ring = document.createElement("div"), knob = document.createElement("i");
    ring.className = "spot-ring";
    ring.append(knob);
    ring.onpointerdown = event => {
      if (event.button !== 0 || drag || !centres[i]) return;
      event.preventDefault();
      event.stopPropagation();
      ring.setPointerCapture(event.pointerId);
      select(i);
      const at = point(event), centre = centres[i];
      const away = Math.hypot(at[0] - centre[0], at[1] - centre[1]);
      drag = { i, id: event.pointerId, at, centre, away, radius: radii[i], size: size(i), 
        // The knob's target reaches into a small ring. Its middle always moves the patch.
        knob: event.target === knob && away > ring.offsetWidth * 0.3, first: true, moved: false };
    };
    ring.onpointermove = event => {
      if (drag?.id !== event.pointerId) return;
      const at = point(event);
      drag.moved ||= Math.hypot(at[0] - drag.at[0], at[1] - drag.at[1]) > 3;
      if (!drag.moved) return;
      if (drag.knob) {
        const next = resized(drag.size, drag.radius, Math.hypot(at[0] - drag.centre[0], at[1] - drag.centre[1]) - drag.away);
        if (next === size(i)) return;
        resize(i, next, drag.first);
        drag.first = false;
      } else {
        // Hold the patch where it was taken, not by its centre.
        drag.aim = at.map((v, k) => v - drag.at[k] + drag.centre[k]);
        void follow(drag);
      }
    };
    ring.onlostpointercapture = event => { if (drag?.id === event.pointerId) drag = null; };
    ring.onpointercancel = event => { if (drag?.id === event.pointerId) { drag.stopped = true; drag = null; } };
    return ring;
  });
  layer.append(...rings);
  canvas.after(layer);

  canvas.addEventListener("pointerdown", event => {
    tap = tap || event.button !== 0 || !wanted() ? null : { id: event.pointerId, at: point(event), time: event.timeStamp };
  });
  canvas.addEventListener("pointercancel", () => { tap = null; });
  canvas.addEventListener("pointerup", async event => {
    const began = tap;
    tap = null;
    if (began?.id !== event.pointerId || event.timeStamp - began.time > HELD) return;
    const at = point(event);
    if (Math.hypot(at[0] - began.at[0], at[1] - began.at[1]) > TAP) return;
    const answer = await ask(at);
    // The background is only a missed tap.
    if (!answer?.length || !wanted()) return;
    const to = placeOf(answer);
    const free = [0, 1, 2, 3].find(i => !size(i));
    if (!to || free === undefined) refuse(to ? "full" : "part");
    else place(free, to);
  });

  return {
    wanted,
    choose(i) {
      chosen = i;
      rings.forEach((ring, k) => ring.classList.toggle("on", k === i));
    },
    /** Four numbers a patch, as `spot_rings` gives them, or null to put the rings away. */
    update(values) {
      layer.hidden = !values;
      if (!values) return;
      const w = canvas.clientWidth, h = canvas.clientHeight;
      Object.assign(layer.style, { left: canvas.offsetLeft + "px", top: canvas.offsetTop + "px", width: w + "px", height: h + "px" });
      rings.forEach((ring, i) => {
        const [x, y, radius, facing] = values.slice(4 * i, 4 * i + 4);
        // A ring that turns away under the finger stays until it is let go.
        const shown = radius > 0 && (facing > 0 || drag?.i === i);
        ring.hidden = !shown;
        centres[i] = shown ? [x * w, y * h] : null;
        radii[i] = radius * h;
        if (!shown) return;
        const r = ringRadius(radius, h);
        ring.classList.toggle("on", i === chosen);
        Object.assign(ring.style, { width: 2 * r + "px", height: 2 * r + "px", transform: `translate(${x * w - r}px,${y * h - r}px)` });
      });
    },
  };
}
