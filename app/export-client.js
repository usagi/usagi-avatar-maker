// The screen's side of export-worker.js.

/** Thrown into every pending request when the export is stopped. */
export class Stopped extends Error {
  constructor() { super("stopped"); }
}

/** `makeWorker` is replaceable for tests. */
export function exporter(makeWorker = () => new Worker(new URL("./export-worker.js", import.meta.url), { type: "module" })) {
  let worker = null, last = 0;
  const waiting = new Map();
  function fail(error) {
    const all = [...waiting.values()];
    waiting.clear();
    worker?.terminate();
    worker = null;
    for (const request of all) request.reject(error);
  }
  function ask(message, onPhase) {
    if (!worker) {
      worker = makeWorker();
      worker.onmessage = ({ data }) => {
        const request = waiting.get(data.id);
        if (!request) return;
        if (data.phase) { request.onPhase?.(data.phase); return; }
        waiting.delete(data.id);
        if (data.error !== undefined) request.reject(new Error(data.error)); else request.resolve(data.done);
      };
      worker.onerror = event => fail(new Error(event.message || "worker failed"));
    }
    const id = ++last;
    return new Promise((resolve, reject) => {
      waiting.set(id, { resolve, reject, onPhase, standing: message.standing });
      worker.postMessage({ ...message, id });
    });
  }
  return {
    /** The baked maps and the mesh under the fur, of either stance. */
    coat(state, onPhase, standing = false) {
      if ([...waiting.values()].some(request => request.standing !== standing)) fail(new Stopped());
      return ask({ task: "coat", state: [...state], standing }, onPhase);
    },
    /** The shaped surface: `{vertices, triangles}`, nine numbers a vertex (position, normal, colour). */
    preview: (state, standing) => ask({ task: "preview", state: [...state], standing }),
    /** The file's bytes. kind: 0 rabbit rig .unitypackage, 1 Humanoid rig .unitypackage, 2 .vrm, 3 .unavatar.
        `onPhase` hears "shape", "paint" and "pack" as each step begins. */
    write(state, kind, { name, author, code, terms, fleece, originalTones, thumbnail }, onPhase) {
      // A file does not wait behind the preview of the other stance: that work is dropped.
      if ([...waiting.values()].some(request => request.standing !== (kind !== 0))) fail(new Stopped());
      return ask({ task: "write", state: [...state], standing: kind !== 0, kind, name, author, code, terms, ...(originalTones && kind === 2 ? { originalTones:true } : {}), ...(fleece && kind < 2 ? { fleece:true } : {}), ...(thumbnail && kind === 2 ? { thumbnail } : {}) }, onPhase);
    },
    /** Stop whatever is running; pending requests reject with `Stopped`. The next request starts afresh. */
    stop: () => fail(new Stopped()),
  };
}
