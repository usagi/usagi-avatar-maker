// Run after wasm-pack. A mismatched or absent asset always falls back to generation.
// The standard body's editing surface is fetched only after a shape edit.
import {species} from "./species.js";
import init, { bake_initial_skin, SkinJob } from "./pkg/usagi_study.js";
import {readFile, writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {gzipSync} from "node:zlib";

const path = name => new URL("./pkg/"+name, import.meta.url);
const digest = data => createHash("sha256").update(data).digest("hex");
const wasm = await readFile(path("usagi_study_bg.wasm"));
await init({module_or_path:wasm});
const raw = bake_initial_skin();
const data = gzipSync(raw, {level: 6});
const info = {generator:digest(wasm), digest:digest(data), bytes:raw.length};
const row=Uint32Array.from([...species.map(s=>Number(s.id==="lepus-timidus")),100,0,100,100,100,0]);
const job=SkinJob.editing(row,new Uint32Array());
const field=job.take_surface();
job.free();
const packed=gzipSync(new Uint8Array(field.buffer),{level:6});
info.surface={bytes:field.byteLength,digest:digest(packed)};
await writeFile(path("surface.bin"),packed);
await writeFile(path("first.bin"),data);
await writeFile(path("first.json"),JSON.stringify(info));
console.log(info, data.length);
