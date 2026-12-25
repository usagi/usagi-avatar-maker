// A build-time cache works on the first visit too. Use HTTP caching for the
// binary, never user's storage. Verify both generator and payload before use.
export async function hash(bytes) {
  const result = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(result), b => b.toString(16).padStart(2, "0")).join("");
}
// A fixed deadline throws away most of a download on an ordinary slow line. Judge by its speed:
// wait while the rest is near, and turn to making the skin here as soon as it clearly is not.
const LOOK = 3000, NEAR = 15000, STALLED = 8000;
export async function receive(response, abort, now = () => performance.now()) {
  const total = Number(response.headers.get("content-length")) || 0;
  const reader = response.body.getReader(), parts = [], start = now();
  let size = 0, stall;
  try {
    for (;;) {
      stall = setTimeout(() => abort(Error("Skin download stalled")), STALLED);
      const {done, value} = await reader.read();
      clearTimeout(stall);
      if (done) break;
      parts.push(value);
      size += value.length;
      const spent = now() - start;
      if (total > size && spent > LOOK && spent * (total - size) / size > NEAR) throw Error("Skin download too slow");
    }
  } catch (error) {
    reader.cancel().catch(() => {});
    throw error;
  } finally { clearTimeout(stall); }
  const bytes = new Uint8Array(size);
  let at = 0;
  for (const part of parts) { bytes.set(part, at); at += part.length; }
  return bytes;
}
export async function initialSkin(wasm, surface=false, cancel) {
  try {
    if (!globalThis.crypto?.subtle || !globalThis.DecompressionStream) return;
    // The optional surface only saves work, so it keeps a short deadline.
    const stop = new AbortController();
    const within = ms => AbortSignal.any([AbortSignal.timeout(ms), stop.signal, ...(cancel ? [cancel] : [])]);
    const settings = await fetch("./pkg/first.json", {cache:"no-cache", signal:within(surface?1200:10000)});
    if (!settings.ok) return;
    const manifest = await settings.json();
    const info = surface ? manifest.surface : manifest;
    if (!info || manifest.generator !== await hash(wasm) || !/^[0-9a-f]{64}$/.test(info.digest)
        || !Number.isSafeInteger(info.bytes) || info.bytes < 40 || info.bytes > 64000000) return;
    const signal = surface ? within(1200) : AbortSignal.any([stop.signal, ...(cancel ? [cancel] : [])]);
    const start = surface ? 0 : setTimeout(() => stop.abort(Error("No answer for the skin")), 10000);
    const file = await fetch((surface?"./pkg/surface.bin?v=":"./pkg/first.bin?v=")+info.digest,{signal}).finally(() => clearTimeout(start));
    if (!file.ok) return;
    const bytes = await receive(file, error => stop.abort(error));
    if (await hash(bytes) !== info.digest) throw Error("Skin cache checksum");
    const raw = await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
    if (raw.byteLength !== info.bytes) throw Error("Skin cache length");
    return new Uint8Array(raw);
  } catch (error) {
    if(!cancel?.aborted)console.warn("Generating the first rabbit locally", error);
  }
}
