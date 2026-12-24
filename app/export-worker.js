// Recompress stored Unity archives off the UI thread, including the seated companion.
// The export, off the screen's thread. One message asks for a
// preview of the shaped surface or for the file; the answers carry the same id. Before each
// step that takes seconds a message names it, so the screen can say what is going on.
import { compressUnity } from "./unity-compression.js";
import { compressVrm } from "./vrm-compression.js";
import { termsUrl } from "./avatar-terms.js";
import init, { ExportJob } from "./pkg/usagi_study.js";

const ready = init();
// The last shaped rabbit is kept: the preview and the files of one rabbit share the slow first step.
let job = null, shaped = "";

onmessage = async ({ data }) => {
  const { id, task, state, standing } = data;
  try {
    await ready;
    const wanted = standing + ":" + state.join(",");
    if (wanted !== shaped) {
      job?.free();
      job = null;
      shaped = "";
      job = new ExportJob(Float64Array.from(state), standing);
      shaped = wanted;
    }
    postMessage({ id, phase: "shape" });
    job.shape();
    if (task === "preview") {
      const vertices = job.preview_vertices(), triangles = job.preview_triangles();
      postMessage({ id, done: { vertices, triangles } }, [vertices.buffer, triangles.buffer]);
      return;
    }
    postMessage({ id, phase: "paint" });
    job.paint();
    if (task === "coat") {
      const bytes = job.coat_preview();
      postMessage({ id, done: bytes }, [bytes.buffer]);
      return;
    }
    postMessage({ id, phase: "pack" });
    let bytes = job.pack(data.kind, data.name, data.author, data.code, data.terms, termsUrl, !!data.fleece, !!data.originalTones, data.thumbnail);
    if (data.kind !== 2) bytes = await compressUnity(bytes);
    else bytes = await compressVrm(bytes);
    postMessage({ id, done: bytes }, [bytes.buffer]);
  } catch (error) {
    postMessage({ id, error: String(error?.message ?? error) });
  }
};
