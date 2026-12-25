import test from "node:test";
import assert from "node:assert/strict";
import { coatIds } from "./avatar-data.js";
import { exporter, Stopped } from "./export-client.js";
import { bounds, camera } from "./surface-preview.js";
import { COATS, KINDS, fileStem } from "./transfer.js";

test("a rabbit's name becomes a file name every system takes", () => {
  assert.equal(fileStem("はな"), "はな");
  assert.equal(fileStem('  a/b\\c:d*e?f"g<h>i|j  '), "abcdefghij");
  assert.equal(fileStem("moko. ."), "moko");
  assert.equal(fileStem(" \u0001 "), "rabbit");
  assert.equal(fileStem(""), "rabbit");
});

test("every coat has a short name and every kind of export a file ending", () => {
  for (const id of coatIds) assert.ok(COATS[id], id);
  assert.deepEqual(KINDS.map(kind => kind.suffix), ["-rabbit.unitypackage", "-humanoid.unitypackage", ".vrm", ".unavatar"]);
});

test("the preview's camera puts what it looks at in the middle, nearer things in front", () => {
  const view = camera([0, 0, 5], [0, 0, 0], 0.5, 1.5, 0.1, 100);
  const project = ([x, y, z]) => {
    const w = view[3] * x + view[7] * y + view[11] * z + view[15];
    return [0, 1, 2].map(r => (view[r] * x + view[4 + r] * y + view[8 + r] * z + view[12 + r]) / w);
  };
  const centre = project([0, 0, 0]);
  assert.ok(Math.abs(centre[0]) < 1e-6 && Math.abs(centre[1]) < 1e-6);
  assert.ok(project([0, 0, 1])[2] < centre[2]);
  assert.ok(project([1, 0, 0])[0] > 0 && project([0, 1, 0])[1] > 0);
  assert.deepEqual(bounds(new Float32Array([1, 2, 3, 0, 0, 0, 0, 0, 0, -1, 5, 2, 0, 0, 0, 0, 0, 0])), [[-1, 2, 2], [1, 5, 3]]);
});

function fakeWorker(log) {
  return () => {
    const worker = { terminated: false, postMessage(message) { log.push(message); }, terminate() { worker.terminated = true; } };
    log.workers.push(worker);
    return worker;
  };
}

test("the exporter passes phases on and resolves with the file", async () => {
  const log = Object.assign([], { workers: [] });
  const client = exporter(fakeWorker(log)), phases = [];
  const file = client.write(new Float64Array([1, 2]), 2, { name: "n", author: "a", code: "c", terms: "t" }, phase => phases.push(phase));
  const [worker] = log.workers, [message] = log;
  assert.deepEqual({ ...message, id: 0 }, { id: 0, task: "write", state: [1, 2], standing: true, kind: 2, name: "n", author: "a", code: "c", terms: "t" });
  worker.onmessage({ data: { id: message.id, phase: "shape" } });
  worker.onmessage({ data: { id: message.id + 99, done: "someone else's" } });
  worker.onmessage({ data: { id: message.id, done: "bytes" } });
  assert.equal(await file, "bytes");
  assert.deepEqual(phases, ["shape"]);
});

test("stopping rejects what is pending and the next request gets a new worker", async () => {
  const log = Object.assign([], { workers: [] });
  const client = exporter(fakeWorker(log));
  const preview = client.preview([1], true);
  client.stop();
  await assert.rejects(preview, Stopped);
  assert.ok(log.workers[0].terminated);
  const again = client.preview([1], true);
  assert.equal(log.workers.length, 2);
  log.workers[1].onmessage({ data: { id: log[1].id, error: "no base in the mix" } });
  await assert.rejects(again, /no base/);
});

test("a file does not wait behind the preview of the other stance", async () => {
  const log = Object.assign([], { workers: [] });
  const client = exporter(fakeWorker(log));
  const standing = client.preview([1], true);
  const sameStance = client.write([1], 1, {});
  assert.equal(log.workers.length, 1);
  const crouching = client.write([1], 0, {});
  await assert.rejects(standing, Stopped);
  await assert.rejects(sameStance, Stopped);
  assert.equal(log.workers.length, 2);
  log.workers[1].onmessage({ data: { id: log[2].id, done: "package" } });
  assert.equal(await crouching, "package");
});

import { readCoat } from "./unity-coat.js";

test("coat and seated package share the worker, abandoning standing work", async()=>{
  const log=Object.assign([],{workers:[]}), client=exporter(fakeWorker(log));
  const standing=client.preview([3],true);
  const coat=client.coat([3]);
  await assert.rejects(standing,Stopped);
  const file=client.write([3],0,{});
  assert.equal(log.workers.length,2);
  assert.equal(log[1].task,"coat");
  assert.equal(log[1].standing,false);
  for(const id of [1,2])log.workers[1].onmessage({data:{id:log[id].id,done:id}});
  assert.deepEqual(await Promise.all([coat,file]),[1,2]);
});

test("seated inspection reads both material groups, winding and top-down maps",()=>{
  const a=new Uint32Array(4+3*11+1+8+8),f=new Float32Array(a.buffer);
  f.set([.1,.5,1]);a[3]=3;
  f.set([.25,.75],31);
  a.set([2,3,0,1,2,3,1,2,0,1,11,1,12,1,13,1,14],37);
  const b=new Uint8Array(a.buffer),m=readCoat(b);
  assert.deepEqual([...m.indices[0]],[0,2,1]);
  assert.deepEqual([...readCoat(b).indices[1]],[1,0,2]);
  assert.deepEqual([...m.mesh.slice(12,14)],[.25,.25]);
  assert.deepEqual(m.maps.map(x=>x.pixels[0]),[11,12,13,14]);
  assert.throws(()=>readCoat(b.slice(0,-4)));
});

test("Fleece travels with opted-in Unity writes only", async () => {
  const log=Object.assign([], {workers:[]});
  const client=exporter(fakeWorker(log));
  for(const [kind,fleece,expect] of [[0,true,true],[0,false,false],[1,true,true],[2,true,false]]){
    const file=client.write([1],kind,{fleece});
    const message=log.at(-1);
    assert.equal(!!message.fleece,expect);
    log.workers.at(-1).onmessage({data:{id:message.id,done:"ok"}});
    await file;
  }
});

test("each Unity guide starts with the prefab that matches the chosen rig", () => {
  assert.match(KINDS[0].next[2], /RabbitRig/);
  assert.match(KINDS[1].next[2], /HumanoidRig \/ VRChat\.prefab/);
  assert.match(KINDS[1].next[2], /HumanoidRig \/ Rabbit\.prefab/);
  assert.match(KINDS[1].next[3], /Sit.*Foot IK.*RabbitRig/);
  assert.deepEqual(KINDS.map(k=>k.beta), [false,false,false,false]);
});

test("only VRM writes may bypass highlight protection",async()=>{
  const log=Object.assign([],{workers:[]}),client=exporter(fakeWorker(log));
  for(const kind of [3,2,1,0]){
    const file=client.write([1],kind,{originalTones:true});
    const message=log.at(-1);
    assert.equal(!!message.originalTones,kind===2);
    log.workers.at(-1).onmessage({data:{id:message.id,done:"ok"}});
    await file;
  }
});

test("only VRM writes carry thumbnail bytes",async()=>{
  const log=Object.assign([],{workers:[]}),client=exporter(fakeWorker(log));
  const thumb=new Uint8Array([0x89,0x50,0x4e,0x47]);
  for(const kind of [2,1,0]){
    const file=client.write([1],kind,{thumbnail:thumb});
    const message=log.at(-1);
    assert.equal(message.thumbnail===thumb,kind===2);
    assert.equal(message.thumbnail===undefined,kind!==2);
    log.workers.at(-1).onmessage({data:{id:message.id,done:"ok"}});
    await file;
  }
});
