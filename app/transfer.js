// Offer highlight protection only on VRM. The source recipe keeps its colours.
// U.N. Avatar gets one file with the fur in it: nothing to choose, nothing to install.
// One Unity archive per choice. Fleece applies to long coats in quadruped and humanoid rigs.
// Edits in the export form also belong to the local draft. Shared previews
// stay isolated until adoption. The Humanoid controller uses the fitted foot contacts.
// A saved file names its type, or Chrome on Android adds .txt to its name.
// An export draws only while its own `out` is current. Leaving the sheet or stopping replaces it.
// Without a working 3D view the design can still be saved, shared and met. Only model files need the view.
// Links and files share a reversible meeting. Ignore late reads after cancellation.
// Request the live state and inset asynchronously from the canvas owner.
// The seated coat inspector is opt-in. Its camera follows the maker, and
// the worker keeps the same baked atlas for the subsequent download.
// Unity gestures use the seated RabbitRig in either package.
// The model export leads; saving only the design and what each file holds come after it.
// Handing a rabbit over as a file, and meeting one from a file.
// A sheet beside the rabbit takes the place of the atelier's controls; the rabbit on the left is
// the one the sheet talks about.
import {termsVersion} from "./avatar-terms.js";
import { bases, decodeAvatar, readAvatar } from "./avatar-data.js";
import { species } from "./species.js";
import { codeFromFile } from "./avatar-file.js";
import { Stopped } from "./export-client.js";
import { mountSurfacePreview } from "./surface-preview.js";
import { setMessage } from "./messages.js";

export const KINDS = [
  { icon: "paw", beta:false, title: "うさぎのまま動かす", detail: "Unity 用。四足で動く、毛つきのうさぎ。しぐさ8種付き", chips: ["四足の骨", "毛つき（lilToon）"], format: "この姿のまま Unity へ",
    suffix: "-rabbit.unitypackage", seconds: 10, size: "約 8 MB", place: "Unity", next: ["プロジェクトに lilToon を入れる", "保存したファイルを Unity の画面へドラッグしてすべてインポートする", "Assets / Lagomorphs 内の RabbitRig / Rabbit.prefab をシーンへ置く", "同じフォルダーの .anim を Animator で再生する（うたっちは Rabbit Rear、ティモテは Rabbit Wash）"] },
  { icon: "person", beta:false, title: "人の動きで動かす（VRChat / Unity）", detail: "VRChat・Unity 用。立ち姿で人型アバターとして動く。しぐさ8種付きの四足版も同梱", chips: ["立ち姿", "毛は Unity で付く（lilToon）"], format: "Unity の Humanoid",
    suffix: "-humanoid.unitypackage", seconds: 25, size: "約 15 MB", place: "VRChat / Unity", next: ["プロジェクトに lilToon を入れる（VRChat 用は VRChat Avatars SDK 3.x も先に導入）", "保存したファイルを Unity の画面へドラッグしてすべてインポートする", "VRChat 用は Assets / Lagomorphs 内の HumanoidRig / VRChat.prefab、素の Unity 用は HumanoidRig / Rabbit.prefab をシーンへ置く", "VRChat ではメニューから Sit / Sniff / Close Eyes を使えます。素の Unity では再生中に Animator の Parameters で Sit を切り替え（付属の立ち座りは Foot IK オフ）、しぐさ8種は RabbitRig / Rabbit.prefab で再生します。"] },
  { icon: "cube", beta:false, title: "VRM 対応アプリで使う", detail: "立ち姿。毛は色と形だけになる", chips: ["立ち姿", "毛は色と形だけ"], format: "VRM 1.0",
    suffix: ".vrm", seconds: 15, size: "約 8 MB", place: "VRM 対応アプリ", next: ["VRM 1.0 に対応したアプリを開く", "保存したファイルを読み込む"] },
  { icon: "stage-star", beta:false, title: "U.N. Avatar で使う", detail: "立ち姿。毛つきのまま配信や通話へ", chips: ["立ち姿", "毛つき"], format: "U.N. Avatar の舞台へ",
    suffix: ".unavatar", seconds: 15, size: "約 9 MB", place: "U.N. Avatar 2.4 以降", next: ["U.N. Avatar を開く", "保存したファイルを U.N. Avatar の窓へドラッグする"] },
];
/** The kinds that are Unity packages: only they choose between two coats. */
const forUnity = kind => kind < 2;
const PHASES = [["shape", "形を作る", 8], ["paint", "毛並みを描く", 42], ["pack", "包む", 88]];
/** Short names of the coats, by id (avatar-data.js `coatIds`). */
export const COATS = { "winter": "冬毛", "summer": "夏毛", "northern-summer": "夏毛", "blue-winter": "冬毛", "early-autumn": "秋の換毛の途中", "early-spring": "春の換毛の途中", "start-autumn":"秋の換毛の始まり", "start-spring":"春の換毛の始まり", "late-autumn":"秋の換毛の終わり", "late-spring":"春の換毛の終わり" };
const SWATCHES = Object.fromEntries(species.map(s => [s.id, s.swatch]));
/** Larger files are not read: an export is at most a few tens of megabytes. */
const FILE_LIMIT = 256 << 20;

/** A name that can be a file name on every system; "rabbit" when nothing is left. */
export function fileStem(name) {
  return name.trim().replace(/[\\/:*?"<>|\u0000-\u001f]/g, "").replace(/[. ]+$/, "") || "rabbit";
}

function h(tag, attributes = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(attributes)) {
    if (key.startsWith("on")) node[key] = value;
    else if (value === true) node.setAttribute(key, "");
    else if (value !== false && value != null) node.setAttribute(key, value);
  }
  node.append(...children.filter(child => child != null && child !== false));
  return node;
}
function betaBadge(kind) { return kind.beta ? h("small", { class:"tf-beta" }, "BETA") : null; }
function icon(name, size) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("class", "i");
  svg.setAttribute("aria-hidden", "true");
  if (size) svg.style.width = svg.style.height = size + "px";
  const use = document.createElementNS("http://www.w3.org/2000/svg", "use");
  use.setAttribute("href", "#" + name);
  svg.append(use);
  return svg;
}
const step = (state, mark, title, ...body) => h("section", { class: "step " + state }, h("i", {}, mark === "ok" ? icon("check", 13) : String(mark)), h("h3", {}, ...[title].flat()), body.length ? h("div", { class: "body" }, ...body) : null);
const button = (label, kind, onclick, ...before) => h("button", { type: "button", class: "btn " + kind, onclick }, ...before, label);
const link = (label, onclick) => h("button", { type: "button", class: "inline", onclick }, label);

/**
 * `page` carries the mode (`data-mode`: make, out, in); `stage` is the box around the live
 * rabbit and `sheet` the empty box beside it; `tabs` are the three buttons of the header.
 * `identity` holds the atelier's name and author inputs, `coat()` is the id of the coat on
 * screen, `exportState()` the rabbit for the exporter, `currentCode()` its share code.
 * `stageImage()` is a picture of the rabbit on screen. `tryOn(avatar)` shows another rabbit
 * in its place and returns `{keep(), revert()}`. `showTerms()` opens the terms of use.
 * `copyLink()` and `saveDesign()` hand the rabbit over without a model file and resolve to
 * what to tell the person. `onEnter(mode)` hears every change of mode. `hasView()` is false once
 * the 3D view has failed to start.
 */
export function mountTransfer({ page, stage, sheet, tabs, identity, coat, exportState, exporter, followCamera, currentCode, terms, stageImage, vrmThumbnail, tryOn, showTerms, copyLink, saveDesign, hasView = () => true, openStudio = null, openBackup = null, onIdentity = () => {}, onEnter = () => {} }) {
  const tag = h("div", { class: "tf-tag" }), chips = h("div", { class: "tf-chips" }), inset = h("figure", { class: "tf-inset", hidden: true });
  const surfaceCanvas = h("canvas", { class: "tf-surface", hidden: true, "aria-label": "書き出される立ち姿" }), wait = h("p", { class: "tf-wait", hidden: true });
  stage.append(surfaceCanvas, wait, tag, chips, inset);
  const fur = h("canvas", { class:"tf-surface tf-coat", hidden:true, "aria-label":"Unity向けの毛並みの近似表示" });
  stage.insertBefore(fur,wait);
  let surface = null;
  let coatView = null, dressed = false, preparing = false, issue = "", generation = 0;
  const makerButton = button("メーカー", "", () => toggle(false));
  const unityButton = button("Unityの毛並み", "", () => toggle(true));
  const note = h("small", { role:"status" });
  const comparison = h("div", { class:"tf-compare" },
    h("div", { role:"group", "aria-label":"毛並みを見比べる" }, makerButton,unityButton),note);
  function report(){
    makerButton.setAttribute("aria-pressed", String(fur.hidden));
    unityButton.setAttribute("aria-pressed", String(!fur.hidden));
    unityButton.disabled = preparing;
    makerButton.textContent = preparing ? "準備をやめる" : "メーカー";
    note.textContent = issue || (fur.hidden ? "同じ角度で、書き出す毛並みと見比べられます。" :
      "lilToon のみの近似表示です。UAM Fleece の長毛は Unity で確認できます。");
  }
  function resetCoat(){
    generation++;
    followCamera(null);
    if(preparing && out.step!==3) exporter.stop();
    preparing=false;
    coatView?.dispose();
    coatView=null;
    dressed=false;
    fur.classList.remove("over");
    fur.hidden=true;
    issue="";
    report();
  }
  async function toggle(show){
    if(!show){
      if(preparing){resetCoat();return;}
      followCamera(null);
      fur.hidden=true;
      report();
      return;
    }
    if(preparing || !fur.hidden)return;
    const token=++generation;
    const fail=error=>{
      if(token!==generation)return;
      resetCoat();
      issue="毛並みを表示できません ／ "+error.message;
      report();
    };
    try{
      if(!coatView){
        preparing=true;
        issue="";
        report();
        note.textContent="書き出す形を作っています…";
        const [module,bytes]=await Promise.all([import("./unity-coat.js"), exporter.coat(await exportState(),phase=>{
          if(token===generation && phase==="paint")note.textContent="毛色と毛流れを描いています…";
        })]);
        if(token!==generation)return;
        const ready=await module.mountCoat(fur,bytes,fail);
        if(token!==generation){ready.dispose();return;}
        coatView=ready;
        preparing=false;
      }
      fur.hidden=false;
      report();
      followCamera((matrix,w,h)=>{
        try{coatView.draw(matrix,w,h);}catch(error){fail(error);}
      });
    }catch(error){fail(error);}
  }
  const nameOf = who => who || "名前のない一羽";
  function showTag(name, note) { tag.replaceChildren(h("b", {translate:name?"no":"yes"}, nameOf(name)), h("span", {}, note)); }
  const authorNote = author => "作者　" + (author || "未記入");

  // ---- Handing over.
  let out = { step: 1, kind: 0 }, editGen = 0, previewed = 0, useFleece = false, originalTones = true;
  function showForm() {
    resetCoat();
    const kind = KINDS[out.kind], standing = out.kind !== 0;
    showTag(identity.name.value.trim(), authorNote(identity.author.value.trim()));
    if (!hasView()) { chips.replaceChildren(); return; }
    chips.replaceChildren(...kind.chips.map(text => h("span", { class: "chip" }, text)), h("span", { class: "chip quiet" }, kind.format));
    const request = ++previewed;
    surfaceCanvas.hidden = true;
    wait.hidden = !standing;
    if (!standing) return;
    // The standing rabbit is the surface that goes into the file. Its fur follows once the maps are
    // painted, except in a VRM, which has none.
    // Construct the standing surface only for formats which need it.
    wait.textContent = "立ち姿を用意しています…（10 秒ほど）";
    Promise.resolve(exportState()).then(state=>exporter.preview(state, true)).then(mesh => {
      if (request !== previewed || page.dataset.mode !== "out" || out.kind === 0) return;
      surface ??= mountSurfacePreview(surfaceCanvas, (matrix, w, h) => { if (dressed) coatView?.draw(matrix, w, h); });
      surfaceCanvas.hidden = false;
      wait.hidden = true;
      surface.show(mesh);
      if (out.kind !== 2) return dress(request);
    }).catch(error => {
      if (request !== previewed || error instanceof Stopped || out.kind === 0) return;
      wait.textContent = "立ち姿を表示できません ／ " + error.message;
    });
  }
  // Fur over the standing surface, from the maps that go into the file.
  async function dress(request) {
    const token = ++generation, last = chips.lastElementChild, format = last.textContent;
    const current = () => token === generation && request === previewed;
    preparing = true;
    last.textContent = "毛並みを描いています…";
    try {
      const [module, bytes] = await Promise.all([import("./unity-coat.js"), exportState().then(state => exporter.coat(state, undefined, true))]);
      if (!current()) return;
      const ready = await module.mountCoat(fur, bytes, () => { if (current()) resetCoat(); });
      if (!current()) { ready.dispose(); return; }
      coatView = ready;
      dressed = true;
      fur.classList.add("over");
      fur.hidden = false;
      surface.draw();
      last.textContent = format;
    } catch (error) {
      if (current() && !(error instanceof Stopped)) last.textContent = "毛並みは表示できません。ファイルには入ります。";
    } finally { if (token === generation) preparing = false; }
  }
  function mirror(source) {
    return h("input", { class: "field", maxlength: source.maxLength, value: source.value, placeholder: "（入れなくてもよい）", "aria-label": source === identity.name ? "名前" : "作者",
      oninput: event => { source.value = event.target.value; onIdentity(); showTag(identity.name.value.trim(), authorNote(identity.author.value.trim())); } });
  }
  async function write() {
    const kind = out.kind, name = identity.name.value.trim(), author = identity.author.value.trim();
    const fleece = forUnity(kind) && useFleece;
    const startGen = editGen;
    const snapshot = { name, author, hasContact: Boolean(identity.contact?.value?.trim()), fleece, originalTones };
    const job = out = { step: 3, kind, phase: "shape", startGen };
    drawOut();
    try {
      const state = await exportState(), code = await currentCode();
      const thumbnail = kind === 2 && vrmThumbnail ? await vrmThumbnail() : undefined;
      if (out !== job) return;
      const bytes = await exporter.write(state, kind, { name, author, code, terms, fleece, originalTones, thumbnail }, phase => { if (out === job) { job.phase = phase; if (page.dataset.mode === "out") drawOut(); } });
      if (out !== job) return;
      if (editGen !== startGen) {
        out = { step: 2, kind, problem: "書き出し中に内容が変わったため、古いファイルの保存を中止しました。もう一度書き出してください。" };
        if (page.dataset.mode === "out") drawOut();
        return;
      }
      out = { step: "done", kind, startGen, snapshot, saved: { url: URL.createObjectURL(new Blob([bytes], {type:"application/octet-stream"})), file: fileStem(name) + (fleece ? "-fleece" : kind===2 && originalTones ? "-original" : "") + KINDS[kind].suffix, size: bytes.length } };
      if (page.dataset.mode === "out") drawOut();
      save();
    } catch (error) {
      if (out !== job) return;
      out = { step: 2, kind, problem: error instanceof Stopped ? null : "書き出せませんでした ／ " + error.message + "。" + nameOf(name) + "はそのままです。" };
      if (page.dataset.mode === "out") drawOut();
    }
  }
  function save() {
    h("a", { href: out.saved.url, download: out.saved.file }).click();
  }
  function drawOut() {
    const kind = KINDS[out.kind], name = nameOf(identity.name.value.trim());
    const lead = h("p", { class: "lead" }, name + "を、ほかのアプリで使えるファイルにします。");
    // Without a model file: a link, or the small file that holds the avatar data alone. Both open in the maker.
    const light = h("p", { class: "quiet", role: "status" });
    const manual = h("input", { hidden:true, readOnly:true, "aria-label":"共有リンク", style:"width:100%" });
    const lightly = action => async () => {
      manual.hidden = true;
      light.textContent = await action(url => {
        manual.value = url;
        manual.hidden = false;
        manual.focus();
        manual.select();
      });
    };
    const designCard = () => h("div", { class: "card light" }, h("b", {}, name + "の設計図"),
      "リンクや設計図から、この子を迎えて続きを作れます。",
      h("div", { class: "go" }, button("設計図だけ保存", "", lightly(()=>saveDesign())), button("リンクをコピー", "", lightly(copyLink))),
      h("small", {}, "名前・作者・連絡先も含まれます。"), light, manual,
      h("button",{type:"button",class:"terms",onclick:showTerms},"このうさぎの利用条件　第"+termsVersion+"版"));
    const saveGuide = () => h("details", { class: "save-guide" },
      setMessage(h("summary"), "save.guide.title"),
      h("dl", {},
        ...["design", "link", "photo", "backup"].flatMap(id => {
          const action = id === "photo" && openStudio && hasView()
            ? [" ", setMessage(h("button", { type: "button", class: "inline", onclick: openStudio }), "save.photo.open")]
            : id === "backup" && openBackup
              ? [" ", setMessage(h("button", { type: "button", class: "inline", onclick: openBackup }), "save.backup.open")]
              : [];
          return [
            setMessage(h("dt"), `save.${id}.label`),
            h("dd", {}, setMessage(h("span"), `save.${id}.summary`), ...action),
          ];
        })));
    comparison.hidden=out.kind!==0;
    if (!hasView()) {
      sheet.replaceChildren(h("h2", {}, "保存・共有"), designCard(), saveGuide(),
        h("p", { class: "quiet" }, "3Dモデルの書き出しには、3D表示が必要です。"),
        h("div", { class: "go" }, button("アトリエに戻る", "quiet", () => enter("make"))));
    } else if (out.step === 1) {
      sheet.replaceChildren(h("h2", {}, "保存・共有"),
        h("h3", {}, "3Dモデルを書き出す"),
        h("p",{class:"quiet"},"Unity（lilToon）では毛並みや陰影が変わります。VRMでは毛束を再現しません。U.N. Avatar では毛つきのまま動きます。"),
        step("now", 1, "どこで使いますか", h("div", { role: "radiogroup", "aria-label": "どこで使いますか" }, ...KINDS.map((k, i) =>
          h("label", { class: "use" }, h("input", { type: "radio", name: "tf-kind", checked: i === out.kind, onchange: () => { out.kind = i; showForm(); comparison.hidden=i!==0; } }), icon(k.icon), h("span", {}, h("b", {}, k.title, k.beta ? " " : "", betaBadge(k)), h("small", {}, k.detail)))))),
        comparison, step("later", 2, "ファイルに入るもの"), step("later", 3, "書き出す"),
        h("div", { class: "go" }, button("次へ", "main", () => { out.step = 2; drawOut(); }), button("アトリエに戻る", "quiet", () => enter("make"))),
        designCard(), saveGuide());
    } else if (out.step === 2) {
      sheet.replaceChildren(h("h2", {}, "渡す",...(kind.beta ? [" ",betaBadge(kind)] : [])), lead,
        step("done", "ok", [kind.title, link("替える", () => { out = { step: 1, kind: out.kind }; drawOut(); })]),
        ...(out.kind===1 ? [h("p",{class:"quiet"},"人型には立ち座り用のコントローラーが付属します。別の人型モーションを使うときは Animator の Controller を差し替えてください。")] : []),
        ...(out.kind===2 ? [h("p",{class:"quiet"},"VRM は毛束を含みません。毛色の補正は書き出す画像だけに適用されます。")] : []),
        comparison, step("now", 2, "ファイルに入るもの", h("dl", {},
          h("dt", {}, "名前"), h("dd", {}, mirror(identity.name)), h("dt", {}, "作者"), h("dd", {}, mirror(identity.author)),
          h("dt", {}, "毛衣"), h("dd", {}, COATS[coat()]),
          !forUnity(out.kind) ? null : h("dt",{},"Unity の被毛"),
          !forUnity(out.kind) ? null : h("dd",{class:"tf-fur"},
            ...["lilToon のみ","lilToon ＋ UAM Fleece"].map((title,i)=>h("label",{},
              h("input",{type:"radio",name:"tf-fur",checked:useFleece===!!i,onchange:()=>{useFleece=!!i;}}),title)),
            h("small",{},"長毛の四足版・人型（VRChat PC Good 枠内）に自動適用（Built-in 専用）。短毛は lilToon のみです。")),
          out.kind===2 ? h("dt",{},"VRM の毛色") : null,
          out.kind===2 ? h("dd",{class:"tf-tones"},
            h("label",{},h("input",{type:"checkbox",checked:!originalTones,onchange:e=>{originalTones=!e.target.checked;}}),"白飛びを抑える"),
            h("small",{},"使うアプリで白い毛の陰影が飛ぶときにオンにしてください。明るい毛色を少し暗くします。")) : null,
          h("dt", {}, "設計図"), h("dd", {}, "入ります。このファイルから、同じ子をメーカーに迎えられます。")),
          h("button", { type: "button", class: "terms", onclick: showTerms }, icon("doc"), "利用条件も一緒に入ります（読む）"),
          out.problem ? h("p", { class: "alert", role: "alert" }, icon("warn"), h("span", {}, out.problem)) : null),
        step("later", 3, "書き出す"),
        h("div", { class: "go" }, button("書き出す", "main", write, icon("out")), h("small", {}, kind.seconds + " 秒ほどかかります。端末によって長くなります。", h("br"), kind.size + " のファイルができます。")));
    } else if (out.step === 3) {
      const at = PHASES.findIndex(([id]) => id === out.phase);
      sheet.replaceChildren(h("h2", {}, "渡す",...(kind.beta ? [" ",betaBadge(kind)] : [])), lead,
        step("done", "ok", kind.title + (forUnity(out.kind) && useFleece ? " ＋ UAM Fleece" : "")), step("done", "ok", "名前・作者・毛衣・設計図・利用条件"),
        step("now", 3, "書き出しています…", h("div", { class: "bar", role: "progressbar", "aria-label": "書き出しの進み具合", "aria-valuetext": PHASES[at][1] }, h("b", { style: "width:" + PHASES[at][2] + "%" })),
          h("div", { class: "phases", role: "status" }, ...PHASES.map(([, label], i) => h("span", { class: i < at ? "ok" : i === at ? "cur" : "" }, label)))),
        h("div", { class: "go" }, button("やめる", "quiet", () => { out = { step: 2, kind: out.kind }; exporter.stop(); drawOut(); }), h("small", {}, "このままお待ちください。")));
    } else {
      const { file, size } = out.saved;
      const exportedName = nameOf(out.snapshot?.name ?? "");
      const exportedAuthor = out.snapshot?.author || "";
      const exportedContact = Boolean(out.snapshot?.hasContact);
      sheet.replaceChildren(h("h2", {}, "書き出しました"), h("p", { class: "lead", role: "status" }, file + "　" + Math.max(1, Math.round(size / 1e6)) + " MB　のダウンロードを開始しました。"),
        h("div", { class: "card" }, h("b", {}, "次にすること（" + kind.place + "）"), forUnity(out.kind) && out.snapshot?.fleece ? h("p",{},"UAM Fleece は同梱済みです。lilToon を導入してから、このファイルをすべてインポートしてください。") : null, h("ol", {}, ...kind.next.map(text => h("li", {}, text)))),
        h("div", { class: "card" }, h("b", {}, "ファイルの中身"), exportedName + "の設計図と利用条件が入っています。受け取った人は、このファイルから" + exportedName + "をメーカーに迎えられます。", exportedAuthor ? h("small", { style: "display:block;margin-top:.35em" }, authorNote(exportedAuthor)) : null, exportedContact ? h("small", { style: "display:block;margin-top:.2em" }, "連絡先もこのファイルに含まれています。") : null),
        h("div", { class: "go" }, button("アトリエに戻る", "main", () => enter("make")), button("もう一度保存", "", save),
          button("別の形でも書き出す", "quiet", () => { URL.revokeObjectURL(out.saved.url); out = { step: 1, kind: out.kind }; drawOut(); })));
    }
    sheet.querySelector(out.step === 1 && hasView() ? "input:checked" : ".btn.main, .btn")?.focus({ preventScroll: true });
  }

  // ---- Meeting.
  let met = {}, meeting = 0;
  function leaveTrial() {
    ++meeting;
    met.trial?.revert();
    met = {};
    inset.hidden = true;
  }
  function meetLink(code) {
    if (page.dataset.mode !== "in") enter("in");
    history.replaceState(null, "", location.pathname + location.search);
    return read(null, code);
  }
  async function read(file, code) {
    const current = nameOf(identity.name.value.trim());
    leaveTrial();
    const request = meeting;
    const source = file?.name ?? "共有リンク";
    const pending = h("p", { role:"status" }, source + "を開いています…");
    sheet.replaceChildren(pending, button("やめる", "quiet", () => enter("make")));
    try {
      if (file && file.size > FILE_LIMIT) throw new Error("ファイルが大きすぎます");
      const bytes = file && new Uint8Array(await file.arrayBuffer());
      // A saved avatar is JSON; an exported model carries the same data as a code.
      // Text editors can prepend a UTF-8 BOM and whitespace to exported JSON.
      let start=bytes?.[0]===239 && bytes[1]===187 && bytes[2]===191 ? 3 : 0;
      while(bytes && [9,10,13,32].includes(bytes[start]))start++;
      const avatar = code ? await decodeAvatar(code) : bytes[start] === 0x7b ? readAvatar(JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes))) : await decodeAvatar(await codeFromFile(bytes));
      if (request !== meeting) return;
      // Deep links can arrive before the renderer is ready.
      if (file && hasView()) {
        const picture = await stageImage();
        if (request !== meeting) return;
        inset.replaceChildren(picture, h("figcaption", {}, "いまの子　" + current));
        inset.hidden = false;
      }
      met = { file: source, link: !!code, avatar, current, trial: tryOn(avatar) };
    } catch (error) {
      if (request !== meeting) return;
      met = { refused: source, problem: (error instanceof SyntaxError || error instanceof TypeError ? "ファイルが壊れているようです。" : error.message === "うさぎアバターメーカーのファイルではない" ? "うさぎアバターメーカーで書き出したファイルではないようです。" : "読めない内容です（" + error.message + "）。") + current + "はそのままです。" };
    }
    drawIn();
  }
  function drawIn() {
    const picker = h("input", { type: "file", accept: ".vrm,.unavatar,.glb,.unitypackage,.json", onchange: event => { if (event.target.files[0]) read(event.target.files[0]); } });
    const drop = (title, small) => h("label", { class: "drop" + (small ? " small" : ""),
      ondragover: event => { event.preventDefault(); event.currentTarget.classList.add("over"); },
      ondragleave: event => event.currentTarget.classList.remove("over"),
      ondrop: event => { event.preventDefault(); event.currentTarget.classList.remove("over"); if (event.dataTransfer.files[0]) read(event.dataTransfer.files[0]); } },
      small ? null : icon("in"), h("b", {}, title), h("small", {}, "または　", h("u", {}, "手元のファイルを選ぶ"), small ? null : h("br"), small ? null : ".vrm　.unavatar　.unitypackage　.usagi.json"), picker);
    const safe = h("p", { class: "safe" }, icon("shield"), h("span", {}, "読むのは設計図だけです。ファイルの中のプログラムは動かしません。"));
    chips.replaceChildren();
    if (!met.avatar) {
      showTag(identity.name.value.trim(), "いま作っている子");
      sheet.replaceChildren(h("h2", {}, "ファイルから迎える"), h("p", { class: "lead" }, "書き出されたファイルから、その子をアトリエに迎えます。"),
        step("now", 1, "ファイルを置く", drop(met.refused ? "別のファイルを置く" : "ここにファイルを置く", Boolean(met.refused)),
          met.refused ? h("p", { class: "alert", role: "alert" }, icon("warn"), h("span", {}, h("b", {}, met.refused + " からは迎えられません"), met.problem)) : null, safe),
        step("later", 2, "この子で合っていますか"), step("later", 3, "迎える"),
        h("div", { class: "go" }, button("アトリエに戻る", "quiet", () => enter("make"))));
      return;
    }
    const { avatar, current } = met, name = nameOf(avatar.name);
    const names = new Map(bases.map(({id, name}) => [id, name]));
    showTag(avatar.name, "迎える子　／　" + authorNote(avatar.author));
    sheet.replaceChildren(h("h2", {}, met.link ? "リンクから迎える" : "ファイルから迎える"), h("p", { class: "lead", role: "status" }, met.link ? "「" + name + "」をプレビュー中です。今の子はまだ入れ替わりません。" : met.file + "　から見つかりました。"),
      met.link ? "" : step("done", "ok", [met.file, link("別のファイルにする", () => { leaveTrial(); drawIn(); })]),
      step("now", met.link ? 1 : 2, "この子で合っていますか", h("dl", {},
        h("dt", {}, "名前"), h("dd", {translate:avatar.name?"no":"yes"}, name), h("dt", {}, "作者"), h("dd", {translate:avatar.author?"no":"yes"}, avatar.author || "（書かれていない）"),
        avatar.contact ? h("dt", {}, "連絡先") : null, avatar.contact ? h("dd", {translate:"no"}, avatar.contact) : null,
        h("dt", {}, "もとの見本"), h("dd", {},
          h("div", { class: "mix" }, ...avatar.recipe.bases.map(b => h("b", { style: "flex:" + b.weight + ";background:" + SWATCHES[b.id] }))),
          h("div", { class: "legend" }, ...avatar.recipe.bases.map(b => h("span", {}, h("i", { style: "background:" + SWATCHES[b.id] }), names.get(b.id) + " " + b.weight)))),
        h("dt", {}, "毛衣"), h("dd", {}, COATS[avatar.recipe.coat])),
        h("button", { type: "button", class: "terms", onclick: showTerms }, icon("doc"), avatar.termsVersion===termsVersion ? "この子の利用条件を読む（第"+termsVersion+"版）" : (avatar.termsVersion ? "第"+avatar.termsVersion+"版は未収録" : "旧データ・条件版の記載なし")+" ／ 現行の条件を読む")),
      step("now", met.link ? 2 : 3, "迎える", h("p", { class: "quiet" }, current + "と入れ替わります。迎えた後も「一つ戻す」で、" + current + "に戻せます。")),
      h("div", { class: "go" }, button(name + "を迎える", "main", () => { met.trial.keep(); met = {}; inset.hidden = true; enter("make", true); }), button("やめる", "quiet", () => enter("make"))));
    sheet.querySelector(".btn.main").focus({ preventScroll: true });
  }

  function enter(mode, adopted = false) {
    const from = page.dataset.mode;
    if (from === "out" && mode !== "out") { ++previewed; resetCoat(); surfaceCanvas.hidden = wait.hidden = true; }
    if (from === "in" && mode !== "in") leaveTrial();
    page.dataset.mode = mode;
    for (const [key, tab] of Object.entries(tabs)) { if (key === mode) tab.setAttribute("aria-current", "page"); else tab.removeAttribute("aria-current"); }
    sheet.hidden = mode === "make";
    // Release studio and comparison poses before reading any export state.
    onEnter(mode, adopted);
    if (mode === "out") {
      if (out.step === "done" && out.startGen !== editGen) {
        URL.revokeObjectURL(out.saved.url);
        out = { step: 1, kind: out.kind };
      } else if (out.step === 3 && out.startGen !== editGen) {
        exporter.stop();
        out = { step: 2, kind: out.kind, problem: "書き出し中に内容が変わったため、古いファイルの書き出しを中止しました。もう一度書き出してください。" };
      }
      // Come back to the first page, where the link and the design are. The destination stays chosen.
      if (out.step === 2 && !out.problem) out = { step: 1, kind: out.kind };
      if (out.step === 3 || out.step === "done") {
        const kind = KINDS[out.kind];
        if (out.step === "done") showTag(out.snapshot?.name ?? "", authorNote(out.snapshot?.author ?? ""));
        else showTag(identity.name.value.trim(), authorNote(identity.author.value.trim()));
        if (hasView()) chips.replaceChildren(...kind.chips.map(text => h("span", { class: "chip" }, text)), h("span", { class: "chip quiet" }, kind.format));
        else chips.replaceChildren();
      } else {
        showForm();
      }
      drawOut();
    }
    if (mode === "in") { met = {}; drawIn(); }
    if (mode === "make") sheet.replaceChildren();
  }
  for (const [key, tab] of Object.entries(tabs)) tab.onclick = () => { if (page.dataset.mode !== key) enter(key); };
  enter("make");
  return { enter, meetLink, markEdited() { editGen++; } };
}
