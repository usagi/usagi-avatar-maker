// The native writer uses stored gzip blocks for portability. Stream the
// original tar through the browser codec without materialising a second tar.
export async function compressUnity(bytes) {
  const stream = new ReadableStream({
    start(controller) {
      controller.enqueue(bytes);
      controller.close();
    }
  }).pipeThrough(new DecompressionStream("gzip")).pipeThrough(new CompressionStream("gzip"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}
