// A gesture as an MP4 file, drawn one frame at a time: a slow machine takes longer but drops
// nothing. The browser encodes H.264; the container is written here, so no library is needed.
// Works in the rendering worker and on the page alike.
export const FPS = 30;

const text = s => Uint8Array.from(s, c => c.charCodeAt(0));
const u16 = (...values) => Uint8Array.from(values.flatMap(v => [v >> 8 & 255, v & 255]));
const u32 = (...values) => Uint8Array.from(values.flatMap(v => [v >>> 24, v >> 16 & 255, v >> 8 & 255, v & 255]));
function join(parts) {
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const part of parts) { out.set(part, at); at += part.length; }
  return out;
}
const box = (type, ...parts) => { const body = join(parts); return join([u32(body.length + 8), text(type), body]); };
const MATRIX = u32(0x10000, 0, 0, 0, 0x10000, 0, 0, 0, 0x40000000);

/** An MP4 of `frames` ({data, key}), all of one length, in the order they are shown. `avcC` is the decoder's description. */
export function mp4(frames, avcC, width, height, fps = FPS) {
  const count = frames.length, scale = fps * 1000, each = 1000, length = count * each;
  const keys = frames.flatMap((f, i) => f.key ? [i + 1] : []);
  const entry = box("avc1", u32(0), u16(0, 1), u32(0, 0, 0, 0), u16(width, height), u32(0x480000, 0x480000, 0), u16(1),
    new Uint8Array(32), u16(24, 0xffff), box("avcC", avcC));
  const moov = offset => box("moov",
    box("mvhd", u32(0, 0, 0, scale, length, 0x10000), u16(0x100, 0), u32(0, 0), MATRIX, u32(0, 0, 0, 0, 0, 0, 2)),
    box("trak",
      box("tkhd", u32(3, 0, 0, 1, 0, length, 0, 0), u16(0, 0, 0, 0), MATRIX, u32(width << 16 >>> 0, height << 16 >>> 0)),
      box("mdia",
        box("mdhd", u32(0, 0, 0, scale, length), u16(0x55c4, 0)),
        box("hdlr", u32(0, 0), text("vide"), u32(0, 0, 0), text("Usagi\0")),
        box("minf", box("vmhd", u32(1, 0, 0)), box("dinf", box("dref", u32(0, 1), box("url ", u32(1)))),
          box("stbl", box("stsd", u32(0, 1), entry), box("stts", u32(0, 1, count, each)), box("stss", u32(0, keys.length, ...keys)),
            box("stsc", u32(0, 1, 1, count, 1)), box("stsz", u32(0, 0, count, ...frames.map(f => f.data.length))),
            box("stco", u32(0, 1, offset)))))));
  const head = box("ftyp", text("isom"), u32(0x200), text("isomiso2avc1mp41"));
  // The place of the pictures does not change the length of what comes before them.
  const offset = head.length + moov(0).length + 8;
  return join([head, moov(offset), box("mdat", ...frames.map(f => f.data))]);
}

/** Takes the canvas after each frame is drawn: `add(canvas)`, then `finish()` for the file and its size. */
export function filmMaker() {
  const frames = [];
  let encoder, avcC, width, height, issue, count = 0;
  async function begin(canvas) {
    // H.264 wants even sides.
    width = canvas.width & ~1;
    height = canvas.height & ~1;
    const config = { codec: "avc1.640028", width, height, framerate: FPS, bitrate: Math.round(width * height * FPS * 0.28), avc: { format: "avc" } };
    if (typeof VideoEncoder === "undefined" || !(await VideoEncoder.isConfigSupported(config)).supported) throw Error("このブラウザーでは動画を作れません");
    encoder = new VideoEncoder({
      output(chunk, meta) {
        const data = new Uint8Array(chunk.byteLength);
        chunk.copyTo(data);
        if (meta?.decoderConfig?.description) {
          const d = meta.decoderConfig.description;
          avcC ??= new Uint8Array(ArrayBuffer.isView(d) ? d.buffer.slice(d.byteOffset, d.byteOffset + d.byteLength) : d.slice(0));
        }
        frames.push({ data, key: chunk.type === "key", at: chunk.timestamp });
      },
      error(error) { issue = error; }
    });
    encoder.configure(config);
  }
  return {
    async add(canvas) {
      if (issue) throw issue;
      let frame;
      // Take the picture before anything is awaited: the canvas shows it for this turn only.
      if (encoder) frame = shot(canvas);
      else {
        const copy = new OffscreenCanvas(canvas.width, canvas.height);
        copy.getContext("2d").drawImage(canvas, 0, 0);
        await begin(copy);
        frame = shot(copy);
      }
      encoder.encode(frame, { keyFrame: count % FPS === 0 });
      frame.close();
      count++;
      while (encoder.encodeQueueSize > 4) await new Promise(resolve => setTimeout(resolve, 2));
    },
    async finish() {
      await encoder.flush();
      encoder.close();
      if (issue) throw issue;
      if (frames.length !== count || !avcC || frames.some((f, i) => i && f.at <= frames[i - 1].at)) throw Error("動画のコマがそろいませんでした");
      return { bytes: mp4(frames, avcC, width, height), width, height, seconds: count / FPS };
    },
    stop() { if (encoder && encoder.state !== "closed") encoder.close(); }
  };
  function shot(canvas) {
    return new VideoFrame(canvas, { timestamp: Math.round(count * 1e6 / FPS), duration: Math.round(1e6 / FPS), visibleRect: { x: 0, y: 0, width, height }, alpha: "discard" });
  }
}
