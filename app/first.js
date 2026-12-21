// A build-time cache works on the first visit too. Use HTTP caching for the
// binary, never user's storage. Verify both generator and payload before use.
export async function hash(bytes) {
  const result = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(result), b => b.toString(16).padStart(2, "0")).join("");
}
export async function initialSkin(wasm, surface=false, cancel) {
  try {
    if (!globalThis.crypto?.subtle || !globalThis.DecompressionStream) return;
    const timeout = AbortSignal.timeout(surface?1200:10000);
    const signal = cancel ? AbortSignal.any([timeout,cancel]) : timeout;
    const settings = await fetch("./pkg/first.json", {cache:"no-cache", signal});
    if (!settings.ok) return;
    const manifest = await settings.json();
    const info = surface ? manifest.surface : manifest;
    if (!info || manifest.generator !== await hash(wasm) || !/^[0-9a-f]{64}$/.test(info.digest)
        || !Number.isSafeInteger(info.bytes) || info.bytes < 40 || info.bytes > 64000000) return;
    const file = await fetch((surface?"./pkg/surface.bin?v=":"./pkg/first.bin?v=")+info.digest,{signal});
    if (!file.ok) return;
    const bytes = await file.arrayBuffer();
    if (await hash(bytes) !== info.digest) throw Error("Skin cache checksum");
    const raw = await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
    if (raw.byteLength !== info.bytes) throw Error("Skin cache length");
    return new Uint8Array(raw);
  } catch (error) {
    if(!cancel?.aborted)console.warn("Generating the first rabbit locally", error);
  }
}
