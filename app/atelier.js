// Named coat colours are offered while a domestic breed gives the coat its colours.
// Autosave follows committed editor changes only. A different tab or unreadable
// draft blocks replacement; portable design downloads remain independent.
// Naming and album entry share one identity and one portrait capture.
// A comparison can borrow the current draft without occupying a saved slot.
// The guide borrows the candidate composer without writing to either candidate.
// Browsing replaces the body in one undo step; mixing is an explicit choice.
// First-visit prompts are optional and never edit or save an avatar on their own.
// A/B can share a physical scale or frame each seated body at the same zoom.
// Album visits use the same reversible identity change as receiving a rabbit.
import { mountGuide, specimen, backColours } from "./field-guide.js";
import { mountAlbum } from "./album.js";
import { mountSpotHandles } from "./spot-handles.js";
// The studio holds the last captured PNG for a second download without rendering again.
// Flush pending edits on departure. File and link trials never replace the local draft.
// Dragging shape controls previews absolute ratios. Only change commits a recipe.
// The front-facing marking guide and precision sliders edit the same pigments.
// Candidate pictures capture the submitted frame asynchronously on the rendering thread.
// The body picker edits one patch at a time without changing the other three.
// Patches are put down and dragged on the rabbit (spot-handles.js); the sliders stay for fine work.
// Local markings are signed coverage on the animal’s own left and right.
// Preview actions run on the live rig and never change the saved design.
// The atelier: the screen on which a rabbit is made.
//
// On the rabbit itself sit only the ways of looking at it: which angle and part to look at, and the
// season of its coat. Everything that changes the rabbit is on the sheet beside it. The sheet
// is as tall as the rabbit and shows one of four parts at a time, in the order a rabbit comes
// together (samples, shape, coat, name); none has to be done before another.
//
// Viewing borrows the live canvas without changing camera, light or recipe.
// Saved looks are local recipe snapshots. A/B borrows the live camera and
// renderer. The third preview combines independent ear, head and coat
// templates, leaving identity, history and saved candidates alone.
// Every change to the live rabbit goes through
// `recipe.edit`, and `sync` then brings all controls in line with the recipe, so a rabbit that
// arrives from a roll, a file, a link or a step back shows the same way as one made by hand.
// The rabbit being made is kept on this device (localStorage) and comes back on the next visit.
import { varyPart } from "./avatar-random.js";
import { updateSchema, makeVariety, VARIETY_SCHEMA, MARKS, markMin, plainMarks, sample, hasFormer, renew, kindOf, normalRecipe, readWeights } from "./avatar-data.js";
import { species, varieties } from "./species.js";

/** A sample's share of the mix goes from 1 (few) to this (many). */
const SHARES = 5;
/** Coats beyond plain summer and winter, each offered while one of the samples that wear it
 *  (the catalogue says which) is in the mix. */
const SPECIAL_COATS = [
  ["northern-summer", "北の夏毛（夏も白っぽい）"],
  ["blue-winter", "青みのある冬毛"],
  ...[["spring","春"],["autumn","秋"]].flatMap(([season,title]) =>
    [["start","始まり"],["early","途中"],["late","終わり"]].map(([stage,label]) =>
      [stage+"-"+season,title+"の換毛の"+label,season,label])),
].map(([coat,label,season,stage]) => [coat,label,
  species.filter(s => s.coats.includes(season ? "early-"+season : coat)).map(s => s.id),season,stage]);
const moulting = coat => SPECIAL_COATS.some(([id,,,season]) => id===coat && season);
const SUMMERY = ["summer", "northern-summer"], WINTRY = ["winter", "blue-winter"];
/** Coat colours that rabbits come in, offered before any other colour. */
const NATURAL = [["#f3f0e8", "白"], ["#e6d9c2", "生成り"], ["#d9b48a", "砂色"], ["#b98a5e", "薄茶"], ["#7d5638", "栗色"], ["#4a362b", "焦茶"], ["#9c9b96", "灰色"], ["#2b2725", "黒"]];
/** Colours of the parts of the bar that shows the mix, by their place in the bar. */
const TINT = ["#edc789", "#9fc4a8", "#c98f7a", "#a9b7d6", "#d9d3c3", "#8f9f6f"];
const PARTS = [["samples", "見本", "whole"], ["shape", "かたち", "face"], ["coat", "毛色", "whole"], ["name", "名前", "whole"]];
const STORE = "uam.atelier.v1";
const LOOKS = "uam.looks.v1";
const TRAITS = {
  ears: ["earShape", "earWidthPercent"],
  face: ["eyeSizePercent", "muzzleLengthPercent", "cheekWidthPercent"],
  dewlap: ["dewlapPercent"],
  colours: ["palette", "variety"],
  pattern: ["pattern"],
};

// Transfer overrides rather than the donor's underlying breed proportions.
export function takeLook(target, source, part) {
  const saved = normalRecipe(source);
  if (part === "all") {
    delete target.earBases;
    delete target.faceBases;
    delete target.furBases;
    delete target.zoneBases;
    delete target.dewlapPercent;
    delete target.variety;
    return Object.assign(target, saved);
  }
  if (!Object.hasOwn(TRAITS, part)) throw new RangeError("未知の部位");
  for (const key of TRAITS[part]) if (key in saved) target[key] = saved[key]; else delete target[key];
  if (part === "colours" && (target.variety || target.schema === VARIETY_SCHEMA)) updateSchema(target);
}


// Compose from the originals on every change, so choosing a different
// body never resets the other choices. Natural colours follow the new body.
const localGroups = {
  blaze: MARKS.slice(0,3), tips: MARKS.slice(3,5), socks: MARKS.slice(5,9),
  chest: MARKS.slice(9,11), eyes: MARKS.slice(11,13), spots: MARKS.slice(13)
};
export function combineLooks(designs, picks, coat) {
  const from = key => designs[picks[key] ?? 0];
  const result = normalRecipe(from("body"));
  const ears=from("ears"), face=from("face");
  result.earBases=ears.earBases ?? ears.bases;
  result.faceBases=face.faceBases ?? face.bases;
  for(const [key,field] of [["fur","furBases"],["zones","zoneBases"]]){
    if(picks[key]===undefined)continue;
    const donor=from(key);
    if(donor[field] || picks[key] !== (picks.body??0))result[field]=donor[field]??donor.bases;
    else delete result[field];
  }
  // Object key order and sample insertion order are not part of a mix.
  const bodyWeights=readWeights(result.bases);
  if([result.earBases,result.faceBases].every(row=>readWeights(row).every((w,i)=>w===bodyWeights[i]))){
    delete result.earBases;
    delete result.faceBases;
  }
  // A named coat colour goes with the zones of colour.
  const variety=from("zones").variety;
  if(variety && takesVariety(result))result.variety=variety; else delete result.variety;
  updateSchema(result);
  result.coat = coat;
  for (const key of ["ears","face"])
    for (const field of TRAITS[key]) result[field] = from(key)[field];
  result.dewlapPercent = from("dewlap").dewlapPercent ?? 0;
  for (const key of ["summer","winter"]) result.palette[key] = from(key).palette[key];
  const {enabled,seed} = from("pattern").pattern;
  const marks = {};
  for (const [group,keys] of Object.entries(localGroups)) {
    const source = from(group).pattern.marks;
    for (const key of keys) if (source && key in source) marks[key] = source[key];
  }
  const version = "bib" in marks || "eyeL" in marks || "size1" in marks ? 3 : Object.keys(marks).length ? 2 : 1;
  result.pattern = {version,enabled,seed};
  if (version>1) result.pattern.marks = {...plainMarks(version),...marks};
  return normalRecipe(result);
}

// Resolve each part from its own donor. Body, pattern, dewlap and unpicked
// parts are always taken from the editor, never from a previous preview.
export function guideDesign(original, donors) {
  const designs=[original], picks={};
  for (const [key,id] of Object.entries(donors)) {
    const donor=specimen(id,"winter");
    if(key==="summer" || key==="winter") donor.palette[key]=backColours(id)[key];
    picks[key]=designs.push(donor)-1;
  }
  const design=combineLooks(designs,picks,original.coat);
  // Flat colours replace the regional pigments in the renderer. Restore the
  // natural layers unless the user explicitly selected a seasonal swatch.
  if(donors.zones){
    for(const season of ["summer","winter"])if(!donors[season])design.palette[season]=null;
    reconcileSeason(design);
  }
  return design;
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
function icon(id) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg"), use = document.createElementNS("http://www.w3.org/2000/svg", "use");
  svg.setAttribute("class", "i");
  svg.setAttribute("aria-hidden", "true");
  use.setAttribute("href", "#" + id);
  svg.append(use);
  return svg;
}

/** The mix as the sheet shows it: the samples in the mix with their shares, in catalogue order. */
export function sharesOf(recipe) {
  return species.map(({id, name}) => ({ id, name, share: recipe.bases.find(b => b.id === id)?.weight ?? 0 })).filter(entry => entry.share);
}
/** Put a sample into the mix or take it out; the last one stays. Returns whether anything changed. */
export function toggleSample(recipe, id) {
  const at = recipe.bases.findIndex(b => b.id === id);
  if (at < 0) recipe.bases.push(sample(id));
  else if (recipe.bases.length > 1) recipe.bases.splice(at, 1);
  else return false;
  reconcileSeason(recipe);
  return true;
}

/** Keep colours, markings, facial edits and independent parts while browsing. */
export function chooseBody(recipe, id) {
  const next = sample(id), now = recipe.bases;
  if (now.length === 1 && now[0].id === id && now[0].version === next.version) return false;
  recipe.bases = [next];
  reconcileSeason(recipe);
  return true;
}

/** Named coat colours belong to domestic rabbits: offered while one of them gives the coat its colours. */
export const takesVariety = recipe => (recipe.zoneBases??recipe.bases).some(b => species.find(s => s.id === b.id)?.breed);
/** Put on a named coat colour, or change whether it is broken with white; the flat colours give way. */
export function wearVariety(recipe, id, broken = null) {
  const variety = makeVariety(id, broken);
  if (variety) recipe.variety = variety; else delete recipe.variety;
  recipe.palette = {summer: null, winter: null};
  updateSchema(recipe);
}
export const varietyName = variety => variety ? [variety.id && varieties.find(v => v.id === variety.id).name, variety.broken !== null && "ブロークン"].filter(Boolean).join("・") : null;

function reconcileSeason(recipe) {
  if (recipe.variety && !takesVariety(recipe)) { delete recipe.variety; updateSchema(recipe); }
  // A coat that belonged to a sample no longer in the mix falls back to the plain one of its season.
  const special = SPECIAL_COATS.find(([coat]) => coat === recipe.coat);
  if (special && !special[2].some(sample => (recipe.zoneBases??recipe.bases).some(b => b.id === sample))) recipe.coat = recipe.coat === "northern-summer" ? "summer" : "winter";
}
/** What a coat colour is called: its own name among the natural ones, otherwise the nearest plain name. */
export function coatColourName(hex, nearest) {
  return NATURAL.find(([colour]) => colour === hex.toLowerCase())?.[1] ?? nearest(hex);
}

/**
 * `sheet` is the empty box beside the rabbit and `stage` the box around it. `recipe` is what
 * `mountRecipe` returned. `look` holds the views: whole(), face(), ears(), feet().
 * `colourName(hex)` names a colour; `handOver()` goes on to handing the rabbit over.
 * `pictures` is the folder of the samples' pictures, one `<id>.webp` each, clear around the rabbit.
 * `storage` keeps the rabbit being made on this device between visits (null: nowhere).
 * Returns `{sync()}`, to call when the rabbit was changed without the recipe telling.
 */
export function mountAtelier({ sheet, stage, recipe, look, colourName, handOver, pictures = "samples/", storage = null, openedFromLink = false, hasView = () => true, onIdentityChange = () => {} }) {
  const identity = recipe.identity;
  const saved = h("p", { class:"draft-state", role:"status" },
    storage ? "編集すると、この端末に続きが残ります。" : "この端末では自動保存できません。設計図を保存してください。");
  let saving=0, baseline=null, unreadable=false;
  function leaving(event) {
    flush();
    if(!warning.hidden) {
      event.preventDefault();
      event.returnValue=true;
    }
  }
  const reason=h("span",{role:"alert"});
  const copy=h("button",{type:"button",class:"btn small",onclick:()=>{
    try {
      flush();
      said.textContent=recipe.saveFile();
    } catch { said.textContent="設計図を作れません。名前や入力内容を確認してください。"; }
  }},"今の設計図を保存");
  const rescueRaw=h("button",{type:"button",class:"btn small",hidden:true,onclick:()=>{
    try {
      const raw=baseline??storage?.getItem(STORE);
      if(raw==null)return;
      const blob=new Blob([raw],{type:"application/json"});
      const url=URL.createObjectURL(blob);
      const link=document.createElement("a");
      link.href=url;
      link.download="usagi-unreadable-draft.json";
      document.body.append(link);
      link.click();
      link.remove();
      setTimeout(()=>URL.revokeObjectURL(url),10000);
      said.textContent="読めないデータの控えのダウンロードを開始しました。";
    } catch { said.textContent="控えを作成できませんでした。"; }
  }},"読めないデータを退避");
  const resetDraft=h("button",{type:"button",class:"btn small",hidden:true,onclick:()=>{
    const isEn=document.documentElement.lang==="en";
    if(!confirm(isEn
      ?"Clear the unreadable draft and resume autosave? Your album photos will stay."
      :"読めない下書きを消去して自動保存を再開しますか？　アルバムの写真はそのまま残ります。"))return;
    try {
      const current=storage?.getItem(STORE);
      if(current!==baseline) {
        unreadable=false;
        return blocked("別の画面で保存内容が変わりました。今の設計図を保存してから再読み込みしてください。");
      }
      storage?.removeItem(STORE);
      unreadable=false;
      baseline=null;
      warning.hidden=true;
      saved.hidden=false;
      rescueRaw.hidden=resetDraft.hidden=true;
      said.textContent="新しい下書きで自動保存を再開しました。";
      schedule();
      flush();
    } catch { said.textContent="下書きを消去できませんでした。"; }
  }},"新しい下書きで再開");
  const retry=h("button",{type:"button",class:"btn small",onclick:()=>{keep();flush()}},"再試行");
  const warning=h("div",{class:"draft-warning",hidden:true},reason,copy,rescueRaw,resetDraft,retry);
  function blocked(text,again=false) {
    reason.textContent=text;
    saved.hidden=true;
    warning.hidden=false;
    retry.hidden=!again;
    rescueRaw.hidden=resetDraft.hidden=!unreadable;
  }
  function flush() {
    if (!saving) return;
    clearTimeout(saving);
    saving=0;
    if(unreadable)return blocked("前回のデータを読み込めないため、上書きを止めています。");
    if(!storage)return blocked("自動保存できません。閉じる前に設計図を保存してください。");
    try {
      const next=JSON.stringify({...recipe.currentAvatar(),albumId:recipe.albumId});
      const current=storage.getItem(STORE);
      if(current!==baseline && current!==next)
        return blocked("別の画面で保存内容が変わりました。今の設計図を保存してから再読み込みしてください。");
      if(current!==next)storage.setItem(STORE,next);
      baseline=next;
      window.removeEventListener("beforeunload",leaving);
      saved.hidden=false;
      warning.hidden=true;
      saved.textContent="この端末に自動保存しました。";
    } catch(error) {
      blocked(error.name==="QuotaExceededError"
        ?"容量不足で自動保存できません。設計図を保存するか、空きを作って再試行してください。"
        :"自動保存できません。入力内容とブラウザーの保存設定を確認してください。",true);
    }
  }
  window.addEventListener("pagehide",flush);
  document.addEventListener("visibilitychange",()=>{if(document.hidden)flush()});
  function keep() {
    if(document.body.dataset.mode!=="make")return;
    schedule();
  }
  function schedule() {
    window.addEventListener("beforeunload",leaving);
    clearTimeout(saving);
    saved.textContent="保存中…";
    saving=setTimeout(flush,400);
  }
  const said = h("p", { class: "said", role: "status" });
  // `first` false: a later step of one drag, which is one step back together with its first.
  const edit = (change, first = true) => { try { recipe.edit(change, first); } catch (error) { said.textContent = "変えられません ／ " + error.message; } };

  // ---- On the rabbit: who it is, and the ways of looking at it.
  const tagName = h("b", {}), tagMix = h("span", {});
  const VIEWS = [["whole", "全身"], ["front", "正面"], ["side", "右"], ["opposite", "左"], ["rear", "後ろ"], ["top", "上"],
    ["face", "顔"], ["ears", "耳"], ["feet", "足"], ["tail", "しっぽ"]];
  const actions = [["うたっち", look.rearUp], ["脚ダン", look.thump], ["ティモテ", look.wash], ["伸び寝", look.stretch], ["すまん寝", look.doze], ["あごすり", look.chin], ["うさキック", look.kick], ["マウンティング", look.mount]];
  const viewButtons = VIEWS.map(([key, label]) => h("button", { type: "button", "aria-pressed": String(key === "whole"), onclick: () => view(key) }, label));
  function view(key) {
    look[key]();
    viewButtons.forEach((button, i) => button.setAttribute("aria-pressed", String(VIEWS[i][0] === key)));
  }
  const seasonButtons = [["summer", "夏毛", "sun"], ["winter", "冬毛", "snow"]].map(([coat, label, mark]) =>
    h("button", { type: "button", onclick: () => !guide.panel.hidden ? guide.changeSeason(coat) : pair ? display(active, coat) : album.changeSeason(coat) || edit(r => { r.coat = coat; }) }, icon(mark), label));
  const seasonNote = h("span", {});
  const sourceList = h("ul", { hidden: true });
  const sourceButton = h("button", { type: "button", "aria-expanded": "false", onclick: () => { sourceList.hidden = !sourceList.hidden; sourceButton.setAttribute("aria-expanded", String(!sourceList.hidden)); } }, icon("doc"), "見本の資料");
  const viewing = h("dialog", { class: "at-viewing", "aria-label": "眺める" },
    h("button", { type: "button", class: "btn small", onclick: () => viewing.close() }, icon("brush"), "アトリエに戻る"));
  const canvas = stage.querySelector("canvas");
  const watch = h("button", { type: "button", class: "btn small", "aria-haspopup": "dialog", onclick: () => {
    canvas.before(viewing);
    viewing.prepend(canvas);
    viewing.showModal();
  } }, "眺める");
  viewing.onclose = () => viewing.before(canvas);
  stage.append(h("div", { class: "at-tag" }, tagName, tagMix, h("small", {class:"rebuilding",role:"status"}, "形と毛並みを整えています…")),
    h("div", { class: "at-views at-seg", role: "group", "aria-label": "見るところ" }, ...viewButtons),
    h("div", { class: "at-season" }, h("div", { class: "at-seg", role: "group", "aria-label": "季節の毛" }, ...seasonButtons), watch, seasonNote),
    h("p", { class: "at-hint" }, "ドラッグで回す　・　ホイールで近づく"),
    h("div", { class: "at-sources" }, sourceList, sourceButton));

  // ---- The sheet: its head, the four parts, and the way on.
  const undo = h("button", { type: "button", class: "btn small quiet", onclick: () => recipe.undo() }, icon("back"), "一つ戻す");
  const redo = h("button", { type:"button", class:"btn small quiet redo", title:"やり直す", "aria-label":"やり直す", onclick:()=>recipe.redo() }, icon("back"));
  const roll = h("button", { type: "button", class: "btn small", onclick: () => { recipe.roll(); said.replaceChildren("おまかせで一羽を作りました。", h("b", {}, "気に入らなければ「一つ戻す」で戻せます。")); } }, icon("dice"), "おまかせ");

  // 1 Samples. A sample in the mix shows its share under its name: five steps, few to many.
  let mixing = false;
  const modeNote = h("p", {class:"browse-note"});
  const modes = ["一羽ずつ", "混ぜる"].map((label,i)=>h("button",{
    type:"button", onclick:()=>{ mixing=Boolean(i); showMode(); }
  },label));
  const selector = h("div",{class:"sample-mode", role:"group","aria-label":"見本の選び方"},...modes);
  function showMode(){
    modes.forEach((button,i)=>button.setAttribute("aria-pressed",String(mixing===Boolean(i))));
    modeNote.textContent=mixing ? "見本で追加・解除。目盛りで割合を変えられます。" :
      "見本を選んでみよう。自分でつけた色や模様は残ります。";
  }
  const cards = species.map(({id, name}, index) => {
    const toggle = h("button", { type: "button", class: "pick", onclick: () => {
      if (!mixing) {
        const current=recipe.currentRecipe();
        if (current.bases.length!==1 || current.bases[0].id!==id) edit(r=>chooseBody(r,id));
        if (!said.textContent || said.contains(invite) || said.contains(preparing)) {
          said.replaceChildren(name+"を選びました。", nextColour);
        }
        return;
      }
      // The only sample in the mix stays: a rabbit is made from at least one.
      if (!toggleSample(recipe.currentRecipe(), id)) { said.textContent = "見本は一つ以上必要です。"; return; }
      edit(r => { toggleSample(r, id); });
    } }, h("img", { src: pictures + id + ".webp", alt: "", decoding:"async" }), h("span", {class:"plate-no","aria-hidden":"true"},String(index+1).padStart(2,"0")), h("span", { class: "tick" }, icon("check")), h("b", {}, name));
    const steps = Array.from({ length: SHARES }, (_, i) => h("button", { type: "button", "aria-label": name + "の割合 " + (i + 1) + " / " + SHARES,
      onclick: () => edit(r => { r.bases.find(b => b.id === id).weight = i + 1; }) }));
    const pips = h("div", { class: "pips", role: "group", "aria-label": name + "の割合" }, h("small", { "aria-hidden": "true" }, "少"), ...steps, h("small", { "aria-hidden": "true" }, "多"));
    const kind = h("small", {}, kindOf(id));
    return { id, toggle, steps, pips, kind, box: h("div", { class: "card" }, toggle, kind, pips) };
  });
  const mixBar = h("div", { class: "mix" }), legend = h("div", { class: "legend" }), mixHelp = h("p", {});
  // The same shortcuts work during generation and after first paint. Only
  // the camera and editor move. Never queue a change to the saved rabbit.
  const guideText = h("span");
  const call = h("button", { type: "button", class: "btn small", disabled: true, onclick: () => look.notice(1) }, "右から呼んでみる");
  const firstLook = h("div", { class: "first-look" }, guideText, call);
  const explore = h("div", { class: "explore", role: "group", "aria-label": "気になるところから作る" },
    ...[["ear", "耳の形", "ears"], ["face", "顔つき", "face"], ["coat", "毛色と模様", "whole"]].map(([mark, label, angle]) =>
      h("button", { type: "button", onclick: () => {
        const part = mark === "coat" ? "coat" : "shape";
        open(part, false);
        view(angle);
        const panel = sheet.querySelector("#at-part-" + part);
        guideText.textContent = {
          ear: "耳の幅を変えて、呼んだときの動きを見てみよう。",
          face: "目の大きさや頬の丸みで、どんな表情になるかな。",
          coat: "夏毛と冬毛、季節ごとに似合う色を探そう。"
        }[mark];
        call.hidden = mark === "coat";
        panel.prepend(firstLook);
        panel.scrollTop = 0;
        const target = mark === "coat" ? panel.querySelector(".swatches button") : sliders[mark === "ear" ? 0 : 1].input;
        target?.focus({ preventScroll: true });
      } }, icon("find-" + mark), label)));
  const nextColour=h("button",{type:"button",class:"next-step",onclick:()=>explore.lastElementChild.click()},"毛色を試す ›");
  const invite=h("button",{type:"button",class:"next-step",onclick:()=>{
    look.notice(1);
    said.replaceChildren("次は、好きな色を探そう。",nextColour);
    nextColour.focus({preventScroll:true});
  }},"呼んでみる");
  // A rabbit made before a sample changed keeps its body until its owner asks for the new one.
  const formerBox = h("div", {class:"former"}, h("p", {}, "前の版で作った体を、そのまま残しています。"),
    h("button", {type:"button", class:"btn small", onclick:() => {
      edit(renew);
      if (!said.textContent) said.textContent = "新しい体になりました。「一つ戻す」で前の体に戻せます。";
    }}, "新しい体で会う"));
  const samples = [explore, formerBox, selector, modeNote,
    h("div", { class: "cards" }, ...cards.map(card => card.box)), mixBar, legend, mixHelp];

  // 2 Shape. Preview while dragging. Regenerate once on release.
  // Send absolute controls so a new drag can supersede a pending build.
  function preview(key, value) {
    const r = { ...recipe.currentRecipe(), [key]: value };
    look.previewShape?.(...TRAITS.face.map(k => r[k]), r.dewlapPercent ?? 0,
      r.earWidthPercent, r.earShape === "rounded");
  }
  const earShapes = [["tapered", "先が細い", "M8 32C4 22 6 8 13 2c7 6 9 20 5 30"], ["rounded", "先が丸い", "M7 32C3 20 4 3 13 3s10 17 6 29"]].map(([value, label, outline]) => {
    const drawing = document.createElementNS("http://www.w3.org/2000/svg", "svg"), path = document.createElementNS("http://www.w3.org/2000/svg", "path");
    drawing.setAttribute("viewBox", "0 0 26 34");
    drawing.setAttribute("aria-hidden", "true");
    path.setAttribute("d", outline);
    drawing.append(path);
    return { value, button: h("button", { type: "button", onclick: () => {
      if (recipe.currentRecipe().earShape === value) return;
      preview("earShape", value);
      edit(r => { r.earShape = value; });
      inspect("耳先 · " + label, "ears", "耳を近くで見る");
    } }, drawing, label) };
  });
  // Offer a close-up without moving a camera the user has positioned.
  function inspect(text, angle, label) {
    if (!said.textContent) said.replaceChildren(text, h("button", {type:"button",onclick:()=>view(angle)}, label));
  }
  const slider = (label, key, min, max) => {
    const input = h("input", { type: "range", min, max, step: 1, "aria-label": label }), value = h("output", {});
    input.oninput = () => {
      value.textContent = input.value + "%";
      preview(key, input.valueAsNumber);
    };
    input.onpointercancel = () => {
      input.value = recipe.currentRecipe()[key] ?? 0;
      value.textContent = input.value + "%";
      look.previewShape?.(0,0,0,0,0,false);
    };
    input.onchange = () => {
      const before = recipe.currentRecipe()[key];
      if (before === input.valueAsNumber) {
        look.previewShape?.(0,0,0,0,0,false);
        return;
      }
      edit(r => { r[key] = input.valueAsNumber; });
      const ear = key === "earWidthPercent";
      if (key !== "dewlapPercent") inspect(label + "　" + before + "% → " + input.value + "%",
        ear ? "ears" : "face", ear ? "耳を近くで見る" : "顔を近くで見る");
    };
    return { key, input, value, row: h("label", { class: "slide" }, h("span", {}, label), h("span", { class: min === 0 ? "track absolute" : "track", style: "--base:" + (100 - min) * 100 / (max - min) + "%" }, input), value) };
  };
  const sliders = [slider("耳の幅", "earWidthPercent", 65, 145), slider("眼の大きさ", "eyeSizePercent", 70, 130), slider("吻の長さ", "muzzleLengthPercent", 85, 115), slider("頬の張り", "cheekWidthPercent", 85, 115)];
  const dewlap = slider("マフマフ", "dewlapPercent", 0, 100);
  const variations = [["ears", "耳", "ears"], ["face", "顔", "face"], ["dewlap", "マフ", "whole"]].map(([part, label, camera]) =>
    h("button", { type: "button", onclick: () => {
      edit(r => {
        const previous = TRAITS[part].map(key => r[key]);
        // Zero is a common dewlap draw. Avoid spending an undo on the same look.
        const seed = recipe.newSeed();
        for (let i = 0; i < 64; i++) {
          varyPart(r, part, (seed + i) >>> 0);
          if (TRAITS[part].some((key, j) => r[key] !== previous[j])) return;
        }
        throw new Error("違う値を選べませんでした");
      });
      if (!said.textContent) {
        view(camera);
        said.textContent = label + "だけ変えました。ほかの調整はそのままです。";
      }
    } }, icon("dice"), label + "だけ"));
  const inherited = h("div",{class:"chips"});
  const shape = [inherited,h("div", { class: "chips variations", role: "group", "aria-label": "部分ごとのおまかせ" }, ...variations),
    h("p", {class:"note"}, "耳と顔は100％、マフは0％が見本の形です。"), h("h3", {}, "耳の形"),
    h("div", { class: "choice", role: "group", "aria-label": "耳の形" }, ...earShapes.map(e => e.button)),
    h("div", { class: "slides" }, ...sliders.map(s => s.row)),
    h("div", { class: "scale", "aria-hidden": "true" }, h("span", {}, "小さく・細く"), h("span", {}, "大きく・広く")),
    dewlap.row,
    h("div", { class: "scale", "aria-hidden": "true" }, h("span", {}, "なし"), h("span", {}, "ふっくら")),
    h("div", { class: "choice", role: "group", "aria-label": "動きの確認" },
      ...[[-1, "左から呼ぶ"], [1, "右から呼ぶ"]].map(([side, label]) =>
        h("button", { type: "button", class: "btn small", onclick: () => look.notice(side) }, label)),
      ...actions.map(([label, play]) =>
        h("button", { type: "button", class: "btn small", onclick: () => {
          // The shape panel opens on the face. Show the feet for body movements,
          // retaining a whole-body angle the user has already chosen.
          if (viewButtons.some((button, i) => VIEWS[i][0] === "face" && button.getAttribute("aria-pressed") === "true")) view(play === look.wash ? "front" : "side");
          play();
        } }, label))),
    h("button", { type: "button", class: "btn small quiet", onclick: () => edit(r => { r.earShape = "tapered"; r.earWidthPercent = r.eyeSizePercent = r.muzzleLengthPercent = r.cheekWidthPercent = 100; r.dewlapPercent = 0; }) }, icon("back"), "見本そのままの形に戻す")];

  // 3 Coat. Choosing a colour for a season turns the rabbit to that season, so that the colour is seen.
  const colour = (season, label) => {
    const wear = r => { if (!moulting(r.coat) && !(season === "summer" ? SUMMERY : WINTRY).includes(r.coat)) r.coat = season; };
    const set = (value, first = true) => {
      const r = recipe.currentRecipe(), before = r.palette[season], previous = r.coat;
      if (value !== null) wear(r);
      if (before === value && previous === r.coat) return;
      edit(next => { next.palette[season] = value; next.coat = r.coat; }, first);
      if (!said.textContent && first) {
        const chip = hex => hex ? h("span",{class:"pigment", style:"--pigment:"+hex},coatColourName(hex,colourName)) : "見本の色";
        said.replaceChildren(label + "　",chip(before)," → ",chip(value));
        if(!identity.name.value.trim())said.append(h("button",{type:"button",class:"next-step",onclick:()=>{
          open("name");
          fields[0].input.focus({preventScroll:true});
        }},"名前をつける ›"));
      }
    };
    const own = h("button", { type: "button", class: "own", onclick: () => set(null) }, "見本の色");
    const natural = NATURAL.map(([value, name]) => h("button", { type: "button", style: "background:" + value, title: name, "aria-label": label + "を" + name + "に", onclick: () => set(value) }));
    let dragging = false;
    const picker = h("input", { type: "color", "aria-label": label + "をほかの色に",
      oninput: () => { set(picker.value, !dragging); dragging = true; }, onchange: () => { dragging = false; } });
    const other = h("label", { class: "more", title: "ほかの色" }, h("span", { "aria-hidden": "true" }, "＋"), picker);
    const name = h("small", {});
    return { season, own, natural, picker, other, name, box: h("div", { class: "coat" }, h("span", {}, label, name), h("div", { class: "swatches" }, own, ...natural, other)) };
  };
  const paint = colours => colours.length === 1 ? colours[0] :
    "linear-gradient(135deg," + colours.map((c, i) => c + " " + [0, 46, 74][i] + "% " + [46, colours.length === 2 ? 100 : 74, 100][i] + "%").join(",") + ")";
  const wearColour = id => edit(r => wearVariety(r, id, r.variety?.broken ?? null));
  const dressed = [{id: null, name: "見本の色", swatch: null}, ...varieties].map(v => ({id: v.id, button: h("button", {type: "button", onclick: () => wearColour(v.id)},
    h("i", {"aria-hidden": "true", ...(v.swatch ? {style: "background:" + paint(v.swatch)} : {class: "own"})}), v.name)}));
  const setBroken = seed => edit(r => {
    const palette = {...r.palette};
    wearVariety(r, r.variety?.id ?? null, seed);
    // White patches also go over a flat colour that was chosen.
    r.palette = palette;
  });
  const broken = h("input", {type: "checkbox", onchange: () => setBroken(broken.checked ? recipe.newSeed() : null)});
  const reBroken = h("button", {type: "button", class: "btn small", onclick: () => setBroken(recipe.newSeed())}, icon("dice"), "斑を振り直す");
  const varietyBox = h("section", {class: "varieties"}, h("h3", {}, "うさぎの毛色"),
    h("div", {class: "row"}, h("label", {class: "switch"}, broken, h("i", {}), "ブロークン（白地に斑）"), reBroken),
    h("div", {class: "variety-list", role: "group", "aria-label": "うさぎの毛色"}, ...dressed.map(d => d.button)));
  const colours = [colour("summer", "夏毛"), colour("winter", "冬毛")];
  const patterned = h("input", { type: "checkbox", onchange: () => edit(r => { r.pattern = { ...r.pattern, enabled: patterned.checked, seed: r.pattern.seed ?? recipe.newSeed() }; }) });
  const reroll = h("button", { type: "button", class: "btn small", onclick: () => edit(r => { r.pattern = { ...r.pattern, enabled: true, seed: recipe.newSeed() }; }) }, icon("dice"), "模様を振り直す");
  const setMarks = (values, first = true) => {
    try { recipe.editMarks(values, first); }
    catch (error) { said.textContent = "模様を変えられません ／ " + error.message; }
  };
  const markControls = MARKS.map((key, i) => {
    const label = ["白斑の幅", "額への長さ", "左右の寄り", "左耳", "右耳", "左前足", "右前足", "左後ろ足", "右後ろ足", "胸の白", "襟の幅", "左目", "右目"][i]
      ?? ["前後位置", "背から脇へ", "色と大きさ", "斑の長さ"][(i - 13) % 4];
    const control = slider(label, key, markMin(key), 100);
    const {input, row} = control;
    if (markMin(key) < 0) row.querySelector(".track").style.setProperty("--base", "50%");
    let dragging = false;
    input.oninput = () => { setMarks({[key]: input.valueAsNumber}, !dragging); dragging = true; };
    input.onchange = input.onblur = () => { dragging = false; };
    return {...control, label};
  });
  const chooseMark = (label, values) => h("button", {type:"button", onclick: () => setMarks(values)}, label);
  const spotGroup = i => markControls.slice(13+i*4,17+i*4);
  const spots = [0,1,2,3].map(i => {
    const box = h("div", {hidden:i!==0}, ...spotGroup(i).map(c=>c.row));
    const tab = h("button", {type:"button","aria-pressed":String(i===0),onclick:()=>chooseSpot(i)}, "斑 " + (i+1));
    return {box, tab};
  });
  const chosenSpot = () => spots.findIndex(s => !s.box.hidden);
  function chooseSpot(i) {
    spots.forEach((s, k) => {
      s.box.hidden = k !== i;
      s.tab.setAttribute("aria-pressed", String(k === i));
    });
    handles.choose(i);
    showSpot();
  }
  const spotSize = i => recipe.currentRecipe().pattern.marks?.["size"+(i+1)] ?? 0;
  const colourSpot = sign => {
    const key = "size" + (1 + chosenSpot());
    const size = recipe.currentRecipe().pattern.marks?.[key];
    setMarks({[key]: sign * (Math.abs(size ?? 0) || 38)});
  };
  const resetSpot = () => {
    const i = chosenSpot();
    setMarks(Object.fromEntries(spotGroup(i).map(c=>[c.key,0])));
  };
  // The colour the next tap puts down, and what the chosen patch is.
  let spotInk = -1;
  const spotInks = [[-1,"黒を置く"],[1,"白を置く"]].map(([sign,label]) =>
    h("button",{type:"button","aria-pressed":String(sign===spotInk),onclick:event=>{
      spotInk = sign;
      for(const b of spotInks) b.setAttribute("aria-pressed",String(b===event.currentTarget));
    }},label));
  const spotColours = [[-1,"黒"],[1,"白"]].map(([sign,label]) => ({sign,button:h("button",{type:"button",onclick:()=>colourSpot(sign)},label)}));
  const eraseSpot = h("button",{type:"button",onclick:resetSpot},"消す");
  const spotCount = h("b",{});
  function showSpot() {
    const size = spotSize(chosenSpot());
    for(const {sign,button} of spotColours) button.setAttribute("aria-pressed",String(sign===Math.sign(size)));
    eraseSpot.disabled = !size;
    spotCount.textContent = [0,1,2,3].filter(spotSize).length + " / 4";
  }
  const spotSay = h("p",{class:"spot-say",role:"status",hidden:true});
  let spotSaid = 0;
  const saySpot = text => {
    spotSay.textContent = text;
    spotSay.hidden = false;
    clearTimeout(spotSaid);
    spotSaid = setTimeout(()=>{spotSay.hidden=true},3600);
  };
  const handles = mountSpotHandles({canvas:stage.querySelector("canvas"),touch:(x,y)=>look.touchCoat?.(x,y),size:spotSize,
    wanted:()=>!spotSheet.hidden&&spotSheet.offsetParent!==null&&!viewing.open,select:chooseSpot,
    place(i,[position,arc]) {
      setMarks({["position"+(i+1)]:position,["arc"+(i+1)]:arc,["size"+(i+1)]:spotInk*28,["stretch"+(i+1)]:0});
      chooseSpot(i);
    },
    move:(i,[position,arc],first)=>setMarks({["position"+(i+1)]:position,["arc"+(i+1)]:arc},first),
    resize:(i,size,first)=>setMarks({["size"+(i+1)]:size},first),
    refuse:why=>saySpot(why==="full"?"斑は4個までです。輪を引いて動かすか、どれかを消してください。":"斑を置けるのは背・脇・腰です。ほかの場所は「耳先」「足先」などで。")});
  stage.querySelector("canvas").after(spotSay);
  look.followSpots?.(handles);
  const markSheets = [
    ["顔の白斑", 0, 3, "左右はうさぎから見た向きです。", [
      chooseMark("鼻先", {width:48, height:0, shift:0}),
      chooseMark("細い筋", {width:30, height:80, shift:0}),
      chooseMark("広い白斑", {width:88, height:77, shift:0})]],
    ["耳先", 3, 5, "左へ動かすと黒、右へ動かすと白。中央で元の毛色です。", [
      chooseMark("黒い耳先", {earL:-45, earR:-45}), chooseMark("白い耳先", {earL:45, earR:45})]],
    ["足先", 5, 9, "左へ動かすと黒、右へ動かすと白。中央で元の毛色です。", [
      chooseMark("白い前足", {frontL:65, frontR:65}), chooseMark("四つ足に白", {frontL:65, frontR:65, hindL:54, hindR:54})]],
    ["胸と首",9,11,"胸の白は顎下から、襟は肩から背へ広がります。",[
      chooseMark("白い胸",{bib:68,collar:0}), chooseMark("白い襟と胸",{bib:86,collar:72})]],
    ["目元",11,13,"うさぎの左右それぞれ、中央から黒か白に広げます。",[
      chooseMark("黒い目元",{eyeL:-40,eyeR:-40}), chooseMark("白い目元",{eyeL:38,eyeR:38})]],
    ["背と脇",13,29,"体をタップすると斑を置けます。輪を引くと動き、輪の丸で大きさが変わります。輪の外を引くと、うさぎが回ります。",[
      ...spotInks,
      chooseMark("背筋と脇斑",{position1:0,arc1:0,size1:-14,stretch1:100,
        position2:-49,arc2:64,size2:-34,stretch2:6,position3:9,arc3:31,size3:-19,stretch3:0,
        position4:-28,arc4:-59,size4:-43,stretch4:5})]],
  ].map(([name, start, end, note, buttons], index) => {
    const reset = Object.fromEntries(Object.entries(plainMarks(3)).slice(start, end));
    const box = h("div", {hidden: index !== 0}, h("div", {class:"chips"}, ...buttons, chooseMark(start === 13 ? "全斑を消す" : "この部分を戻す", reset)),
      ...(start === 13 ? [h("div",{class:"chips chosen-spot",role:"group","aria-label":"えらんだ斑"},h("span",{},"えらんだ斑"),
          ...spotColours.map(c=>c.button),eraseSpot,h("small",{},h("span",{},"置いた斑")," ",spotCount)),
        h("details",{class:"spot-fine"},h("summary",{},"つまみで細かく調整"),
          h("div",{class:"chips"},...spots.map(s=>s.tab)),...spots.map(s=>s.box),
          h("p",{class:"note"},"左右はうさぎから見た向きで、中央が背筋です。"))]
        : markControls.slice(start, end).map(c => c.row)), h("p", {class:"note"}, note));
    const button = h("button", {type:"button", "aria-pressed": String(index === 0), onclick: () => {
      for (const s of markSheets) { s.box.hidden = s.box !== box; s.button.setAttribute("aria-pressed", String(s.box === box)); }
      look.redraw?.();
    }}, name);
    return {button, box};
  });
  const spotSheet = markSheets.at(-1).box;
  // Facing the rabbit, its right is on our left. A tap edits just one
  // signed mark. Keep the user's chosen strength when switching pigments.
  let ink = 1;
  const inks = [[1,"白"],[-1,"黒"],[0,"消す"]].map(([sign,label]) =>
    h("button", {type:"button", "aria-pressed":String(sign===ink), onclick:event=>{
      ink = sign;
      for(const b of inks) b.setAttribute("aria-pressed",String(b===event.currentTarget));
    }},label));
  const pads = [["ear", "耳先", 28, 15, 45, 1], ["eye", "目元", 34, 42, 38, 4],
    ["front", "前足", 40, 90, 65, 2], ["hind", "後ろ足", 16, 84, 54, 2]]
    .flatMap(([prefix, part, x, y, strength, group]) => ["R","L"].map((side,i)=>{
      const key = prefix + side, label = (i ? "左" : "右") + part;
      const pad = h("button", {type:"button", class:prefix+"-pad", style:`left:${i?100-x:x}%;top:${y}%`, onclick:()=>{
        const old = recipe.currentRecipe().pattern.marks?.[key] ?? 0;
        const next = ink * (Math.abs(old) || strength);
        if(next!==old) setMarks({[key]:next});
        markSheets[group].button.click();
        if(next!==old) inspect(pad.title, ["face","ears","whole","whole","face"][group], group===2?"全身を見る":"近くで見る");
      }});
      return {key,label,pad};
    }));
  const stamp = h("details", {class:"stamp"},
    h("summary", {}, "片耳や片足に色をのせる"),
    h("div", {class:"stamp-tools"},
      h("div", {class:"stamp-map",role:"group","aria-label":"正面から見たうさぎ"}, ...pads.map(p=>p.pad)),
      h("div", {}, h("p", {}, "色を選んで、図の丸をタップ。"),
        h("div", {class:"chips",role:"group","aria-label":"模様の色"}, ...inks),
        h("p", {class:"note"}, "左右はうさぎから見た向き。下のつまみで広さも調整できます。"))));
  const localMarks = h("section", {class:"local-marks"}, h("h3", {}, "この子の模様"), stamp,
    h("div", {class:"chips"}, ...markSheets.map(s => s.button)), ...markSheets.map(s => s.box));
  const otherCoats = h("div", { class: "chips", role: "group", "aria-label": "ほかの毛衣" });
  // Keep the stage buttons mounted across edits so keyboard focus stays on the chosen patch.
  const transitions = SPECIAL_COATS.filter(row=>row[3]).map(([value,label,from,season,stage]) => ({
    value,from,season,button:h("button",{type:"button","aria-label":label,
      onclick:()=>edit(now=>{now.coat=value;})},stage)
  }));
  const seasonsOfChange=h("div",{class:"at-moult"},h("h3",{},"換毛の季節"),
    ...[["spring","春","冬毛から夏毛へ"],["autumn","秋","夏毛から冬毛へ"]].map(([id,title,description])=>
      h("div",{class:"row"},h("strong",{title:description},title),
        h("div",{class:"at-seg",role:"group","aria-label":title+"・"+description},
          ...transitions.filter(t=>t.season===id).map(t=>t.button)))),
    h("p",{class:"note"},"春は背に夏毛がのぞき、秋は足もとから冬毛に。模様を残したまま、下で両方の毛色を調整できます。"));
  const otherCoatsBox = h("div", {}, h("h3", {}, "ほかの毛衣"), otherCoats);
  const coatSources=h("div",{class:"chips","aria-label":"被毛の見本"});
  const varietyNote = h("p", {class: "note"}, "名前のついた毛色とブロークンは、ロップやダッチなど家うさぎの品種を選ぶと使えます。");
  const coat = [varietyBox,varietyNote,coatSources,seasonsOfChange,h("p", {}, "単色を選ぶとその季節の色分布に優先します。"), ...colours.map(c => c.box),
    localMarks, h("h3", {}, "全身の斑模様"), h("div", { class: "row" }, h("label", { class: "switch" }, patterned, h("i", {}), "入れる"), reroll), otherCoatsBox];

  // 4 Name.
  const field = (key, label, note, hint) => {
    const input = h("input", { maxlength: identity[key].maxLength, oninput: () => { identity[key].value = input.value; onIdentityChange(); showTag(); keep(); } });
    const about = hint ? h("small", { id: "at-about-" + key }, hint) : null;
    if (about) input.setAttribute("aria-describedby", about.id);
    return { key, input, box: h("div", { class: "field" }, h("label", {}, h("span", {}, label, note ? h("em", {}, note) : null), input), about) };
  };
  const fields = [field("name", "名前"), field("author", "作者", null, "共有リンクとファイルに入ります。"), field("contact", "連絡先", "入れなくてもかまいません", "入れると、共有リンクとファイルに入ります。")];

  // Set up a portrait without changing the chosen camera or downloading anything.
  const portrait = h("button", {type:"button", class:"btn small", disabled:true, onclick:()=>{
    enter.click();
    choices[shots.indexOf(portraitShot)].click();
    photo.pause(0.85);
  }});
  const invitations=h("div",{class:"invitations"},portrait);
  const bodies = { samples, shape, coat, name: [fields[0].box, invitations, ...fields.slice(1).map(f => f.box), saved, h("p", {class:"note"}, "別の端末で続きを作るときは「保存・共有」から設計図を保存できます。")] };
  const tabs = PARTS.map(([key, label], i) => h("button", { type: "button", role: "tab", id: "at-tab-" + key, "aria-controls": "at-part-" + key, onclick: () => open(key) }, h("i", { "aria-hidden": "true" }, String(i + 1)), label));
  const panels = PARTS.map(([key]) => h("div", { class: "panel", "data-un-surface": "moon", role: "tabpanel", id: "at-part-" + key, "aria-labelledby": "at-tab-" + key }, ...bodies[key]));
  /** Show one part. Opening a part turns the rabbit to what the part is about. */
  function open(key, turn = true) {
    firstLook.remove();
    if(turn && said.contains(preparing))preparing.remove();
    if(said.querySelector(".next-step"))said.replaceChildren();
    PARTS.forEach(([part, , where], i) => {
      tabs[i].setAttribute("aria-selected", String(part === key));
      tabs[i].tabIndex = part === key ? 0 : -1;
      panels[i].hidden = part !== key;
      if (part === key && turn) view(where);
    });
  }
  const tablist = h("div", { class: "parts", role: "tablist", "aria-label": "作るところ" }, ...tabs);
  tablist.onkeydown = event => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (!step) return;
    const next = (tabs.indexOf(document.activeElement) + step + tabs.length) % tabs.length;
    open(PARTS[next][0]);
    tabs[next].focus();
    event.preventDefault();
  };
  // Backdrop and long-edge size belong to the studio, never to the recipe.
  const photo = look.photo;
  const color = h("input", { type: "color", value: "#555669", "aria-label": "背景色", oninput: () => { painted = true; backdrop(); } });
  let painted = false;
  const room = h("button", { type: "button", class: "btn small", hidden: true, onclick: () => { painted = false; backdrop(); } }, "舞台に戻す");
  const clear = h("input", { type: "checkbox", onchange: backdrop });
  function backdrop() {
    color.disabled = clear.checked;
    room.hidden = !painted || clear.checked;
    // The lit room stays until a colour is picked.
    photo.background(painted ? color.value : undefined, clear.checked);
  }
  const size = h("select", { "aria-label": "撮影解像度" },
    h("option", { value: 0 }, "プレビュー原寸"),
    ...[1024, 2048, 4096].map(edge => h("option", { value: edge }, "長辺 " + edge + " px")));
  const scrub = h("input", { type: "range", min: 0, step: "0.001", "aria-label": "動作の時刻", oninput: () => photo.pause(scrub.valueAsNumber) });
  const clock = h("output");
  const toggle = h("button", { type: "button", class: "btn small" });
  const nudge = (direction, label) => h("button", { type:"button", class:"btn small",
    "aria-label":label, title:label, onclick:()=>photo.pause(scrub.valueAsNumber+direction/30)
  }, direction<0 ? "−1/30 秒" : "＋1/30 秒");
  const back = nudge(-1,"1/30秒戻す"), forward = nudge(1,"1/30秒進める");
  const caption = h("p", {class:"studio-guide"});
  const receipt = h("a", {class:"last-shot", hidden:true});
  const feedback = h("p", {class:"capture-state",role:"status"});
  const shutter = h("button", {type:"button",class:"btn main",onclick:async()=>{
    if(shutter.disabled)return;
    shutter.disabled=true;
    feedback.textContent="写真を仕上げています…";
    const isEn = document.documentElement.lang === "en";
    const pose = choices.find(b=>b.getAttribute("aria-pressed")==="true")?.textContent?.trim() || (isEn ? "Natural pose" : "自然なしぐさ");
    const title = (identity.name.value.trim() || (isEn ? "rabbit" : "うさぎ"))+(isEn ? " - " : "・")+pose;
    const transparent=clear.checked;
    try {
      const {blob,filename}=await photo.save(Number(size.value),title);
      const url=URL.createObjectURL(blob);
      if(receipt.href)URL.revokeObjectURL(receipt.href);
      receipt.href=url;
      receipt.download=filename;
      const print=h("img",{src:url,alt:""});
      const dimensions=h("small",{},"PNG");
      print.onload=()=>{dimensions.textContent=print.naturalWidth+" × "+print.naturalHeight+" px"+(transparent?"　透過":"");};
      receipt.replaceChildren(print,h("span",{},h("b",{},title),dimensions),h("u",{},"再保存"));
      receipt.hidden=false;
      receipt.click();
      feedback.textContent="直前の一枚";
    } catch(error){
      feedback.textContent="写真を保存できませんでした。"+error.message;
    } finally {shutter.disabled=false;}
  }},"この瞬間を保存（PNG）");
  // The same gesture as a film, for places where a picture cannot show it.
  const reel = h("button", {type:"button",class:"btn small",hidden:typeof VideoEncoder==="undefined",onclick:async()=>{
    if(photo.filming){photo.filming.abort();return;}
    const pose = choices.find(b=>b.getAttribute("aria-pressed")==="true")?.textContent?.trim() ?? "";
    const isEn = document.documentElement.lang === "en";
    const title = (identity.name.value.trim() || (isEn ? "rabbit" : "うさぎ"))+(isEn ? " - " : "・")+pose;
    const others=[...studio.children].filter(node=>node!==reel&&node!==feedback);
    for(const node of others)node.inert=true;
    reel.textContent="動画をやめる";
    const say=share=>{feedback.textContent="動画を作っています… "+Math.round(100*share)+"%";};
    say(0);
    try {
      // A film has no transparency: it is made in the lit room, or on the colour that was picked.
      photo.background(painted ? color.value : undefined, false);
      const film=await photo.film(Math.min(1920,Number(size.value)||1280),title,say);
      if(!film)feedback.textContent="動画をやめました。";
      else {
        const url=URL.createObjectURL(new Blob([film.bytes],{type:"video/mp4"}));
        h("a",{href:url,download:film.filename}).click();
        setTimeout(()=>URL.revokeObjectURL(url),60000);
        feedback.textContent="動画を保存しました（"+film.seconds.toFixed(1)+" 秒・"+film.width+" × "+film.height+"）";
      }
    } catch(error){
      feedback.textContent="動画を保存できませんでした。"+error.message;
    } finally {
      for(const node of others)node.inert=false;
      reel.textContent="しぐさを動画で保存（MP4）";
      if(sheet.classList.contains("shooting"))backdrop();
    }
  }},"しぐさを動画で保存（MP4）");
  function tick(cue, held, error) {
    back.disabled=!cue||cue.t<=0;
    forward.disabled=!cue||cue.t>=cue.duration;
    scrub.disabled = !cue;
    if (!photo.filming) reel.disabled = !cue;
    scrub.max = cue?.duration ?? 1;
    scrub.value = cue?.t ?? 0;
    clock.textContent = error ?? (cue ? cue.t.toFixed(2) + " / " + cue.duration.toFixed(2) + " 秒" : "自然なしぐさ");
    toggle.textContent = held ? "再生" : "一時停止";
    toggle.onclick = held ? photo.resume : () => photo.pause();
  }
  const portraitShot = ["右から呼ぶ", () => look.notice(1)];
  const shots = [...actions, ["左から呼ぶ", () => look.notice(-1)], portraitShot];
  const choices = shots.map(([label, run]) => {
    const btn = h("button", { type: "button", class: "btn small", "data-pose": label, onclick: () => {
      choices.forEach(button => button.setAttribute("aria-pressed", String(button === btn)));
      album.result.textContent = "";
      run();
    } }, label);
    return btn;
  });
  const exit = h("button", { type: "button", class: "btn small", onclick: () => {
    photo.leave(); sheet.classList.remove("shooting"); enter.focus();
  } }, "編集に戻る");
  const enter = h("button", { type: "button", class: "btn small", onclick: () => {
    album.result.textContent = "";
    choices.forEach(button => button.removeAttribute("aria-pressed"));
    caption.textContent=(identity.name.value.trim() || "この子")+"のしぐさを選んで、好きな瞬間で止めてみよう。";
    sheet.classList.add("shooting"); photo.enter(tick); backdrop(); exit.focus();
  } }, "撮影");
  const seasonName = r => SPECIAL_COATS.find(row=>row[0]===r.coat)?.[1] ?? (SUMMERY.includes(r.coat) ? "夏毛" : "冬毛");
  const album = mountAlbum({h, recipe, look, hasView,
    rename(value) {
      fields[0].input.value=identity.name.value=value;
      onIdentityChange();
      showTag();
      keep();
    },
    describe: r => sharesOf(r).map(m=>m.name).join(" × ")+"・"+seasonName(r),
    onAlbumChange() { showTag(); keep(); flush(); },
    showViewing(design,name) {
      showViewing(design);
      if(name===undefined)showTag();
      else {
        tagName.classList.remove("unnamed");
        tagName.translate=false;tagName.textContent=name;
        tagMix.textContent=sharesOf(design).map(m=>m.name).join(" × ");
      }
    },
    onVisit(data,id) {
      showShelf(false);
      recipe.tryOn(data).keep();
      recipe.albumId=id;
      sync();
      keep();
      open("name");
      if (hasView()) look.greet(data);
      said.textContent = (data.name || "この子")+"に会いに来ました。「一つ戻す」で前の子に戻れます。";
    },
    onCompare(design, picture) {
      if (!canReadLooks) throw Error("候補を読めません。");
      if (!looks.some(l=>JSON.stringify(l.design)===JSON.stringify(design))) {
        if (looks.length >= 6) throw Error("候補は6つまでです。見比べる画面で整理してください。");
        updateLooks([{design, picture}, ...looks]);
      }
      showShelf(true);
      said.textContent = "この姿を候補で見比べられます。";
    }
  });
  invitations.prepend(album.welcome);
  const studio = h("section", { class: "shoot", "data-un-surface": "moon" },
    h("header", {}, h("h2", {}, "撮影スタジオ"), exit),
    caption,
    h("div", { class: "choice" }, ...choices),
    scrub, h("div", {class:"playback"}, toggle, back, forward, clock),
    h("div", { class: "backdrop" }, h("label", {}, "背景色", color), room, h("label", {}, clear, "背景を透過")),
    h("label", { class: "resolution" }, "撮影解像度", size),
    shutter, reel, album.pose, album.result, feedback, receipt);
  sheet.append(studio);
  // Save explicitly, never evict another candidate. A thumbnail records
  // the angle at capture; applying a look keeps the live camera unchanged.
  const shelf = h("section", { class: "panel saved", "data-un-surface": "moon", hidden: true, "aria-label": "残した候補" });
  const compare = h("button", { type: "button", class: "btn small", "aria-expanded": "false",
    onclick: () => showShelf(shelf.hidden) });
  const saveLook = h("button", { type: "button", class: "btn small", onclick: async () => {
    saveLook.disabled=true;
    try {
      const design = normalRecipe(recipe.currentRecipe());
      if (looks.some(l => JSON.stringify(l.design) === JSON.stringify(design))) {
        showShelf(true);
        said.textContent = "この姿はもう候補にあります。";
        return;
      }
      const picture = (await look.stageImage()).toDataURL("image/jpeg", 0.84);
      if(looks.length>=6||looks.some(l=>JSON.stringify(l.design)===JSON.stringify(design)))return;
      updateLooks([{design, picture}, ...looks]);
      said.textContent = storage ? "候補に残しました。色や形を変えて「見比べる」で比べよう。" : "この画面を閉じるまで候補を残します。";
    } catch (error) { said.textContent = "候補を残せません ／ " + error.message; } finally { saveLook.disabled=damagedLooks||looks.length>=6; }
  } }, "＋ 候補に残す");
  let canReadLooks = true, damagedLooks = false;
  let looks = [];
  let stored = null;
  function updateLooks(next) {
    if(damagedLooks)throw Error("読めない候補があるため、元のデータを保護しています。");
    if (storage) {
      if (storage.getItem(LOOKS) !== stored) throw new Error("別の画面で候補が変わりました。再読み込みしてください。");
      const data = JSON.stringify(next);
      try { storage.setItem(LOOKS, data); }
      catch(error) {
        if(error.name==="QuotaExceededError")throw Error("容量不足です。元の候補はそのままです。今の子は「保存・共有」で設計図を保存できます。");
        throw error;
      }
      stored = data;
    }
    looks = next;
    drawShelf();
  }
  // Choose two saved designs. Season is a viewing condition here, never a
  // change to the saved designs or to the rabbit on the editing table.
  let firstPick = null, pair = null, active = 0, season, previousScroll;
  const pairButtons = ["A","B","C"].map((letter,i) => h("button", {type:"button", onclick:()=>display(i,season)}, letter));
  const differences = h("div", {class:"pair-diff"});
  const parts = {body:"体格",ears:"耳",face:"顔",fur:"毛質",zones:"色分布",dewlap:"マフ",summer:"夏毛",winter:"冬毛",
    pattern:"自動模様",blaze:"額の白斑",tips:"耳の模様",socks:"足先",chest:"胸と襟",eyes:"目元",spots:"背と脇"};
  const partName=(r,key)=>sharesOf({bases:r[key]??r.bases}).map(m=>m.name+" ×"+m.share).join("、");
  const originals = () => pair.map(entry=>entry.design);
  let returnPick;
  let picks, steps;
  const rows = Object.entries(parts).map(([key,label])=>{
    const buttons = ["A","B"].map((letter,i)=>h("button",{type:"button","aria-label":label+"を"+letter+"から",onclick:()=>{
      if(picks[key]!==i){
        steps.push(picks);
        picks={...picks,[key]:i};
      }
      display(2,key==="summer"||key==="winter"?key:season);
    }},letter));
    return {key,buttons,row:h("div",{class:"part-pick"},h("span",{},label),...buttons)};
  });
  const revert=h("button",{type:"button",class:"btn small",onclick:()=>{
    picks=steps.pop();
    display(2,season);
  }},"選択を戻す");
  const builder=h("div",{class:"part-builder",hidden:true},
    h("p",{},"毛質と色分布も別々に選べます。夏毛・冬毛の単色は色分布に優先します。"),
    ...rows.map(r=>r.row));
  const note=h("p",{class:"note"});
  function adopt(toAlbum) {
    // A and B retain their own season, even after a winter/summer comparison.
    const design=active===2 ? combineLooks(originals(),picks,season) : pair[active].design;
    const changed=JSON.stringify(normalRecipe(recipe.currentRecipe()))!==JSON.stringify(design);
    endPair(false,design);
    showShelf(false);
    if(changed) {
      try { recipe.edit(r=>takeLook(r,design,"all")); }
      catch(error) {
        look.preview(recipe.currentRecipe(),true);
        said.textContent="変えられません ／ "+error.message;
        return;
      }
    }
    if(toAlbum) album.library.click();
    else {
      said.textContent=changed?"この姿で編集します。元の候補はそのままです。":"編集中の子に戻りました。";
      compare.focus();
    }
  }
  const apply=h("button",{type:"button",class:"btn main",onclick:()=>adopt(false)});
  const toAlbum=h("button",{type:"button",class:"btn small",onclick:()=>adopt(true)});
  const details=h("button",{type:"button",class:"btn small",onclick:()=>{
    builder.hidden=true;
    differences.hidden=false;
    display(active===2?0:active,season);
  }},"違いを見る");
  const fitPair = h("input", {type:"checkbox", onchange:()=>{
    if (viewButtons[0].getAttribute("aria-pressed") !== "true") view("whole");
    look.compareFit(fitPair.checked);
  }});
  const pairPanel = h("section", {class:"saved pair", hidden:true, "data-un-surface":"moon"},
    h("div",{class:"chips",role:"group","aria-label":"比較する候補"},...pairButtons),
    h("label", {class:"pair-frame"}, fitPair, "全身を一羽ずつ画面に合わせる（オフで実寸比）"),
    note,differences,builder,
    h("div",{class:"pair-actions"},revert,details,apply,toAlbum,
      h("button",{type:"button",class:"btn small",onclick:()=>endPair(true)},"候補一覧に戻る")));
  function display(index, coat) {
    if(index===2){
      if(!picks)picks=Object.fromEntries(Object.keys(parts).map(k=>[k,active]));
      builder.hidden=false;
      differences.hidden=true;
      for(const {key,buttons} of rows)buttons.forEach((button,i)=>{
        button.setAttribute("aria-pressed",String(picks[key]===i));
        const donor=pair[i].design;
        if(["body","ears","face","fur","zones"].includes(key)){
          const source=partName(donor,({ears:"earBases",face:"faceBases",fur:"furBases",zones:"zoneBases"})[key]??"bases");
          button.replaceChildren("AB"[i],h("small",{title:source},source));
          return;
        }
        const color=donor.palette[key];
        if(color)button.replaceChildren(h("i",{style:"background:"+color}),"AB"[i]);
        else button.textContent="AB"[i];
      });
    }
    revert.disabled=!steps.length;
    revert.hidden=details.hidden=builder.hidden;
    apply.textContent="ABC"[index]+" を採用して編集";
    toAlbum.textContent="ABC"[index]+" を採用してアルバムへ";
    note.textContent=builder.hidden?"A / B は元の季節で採用します。C で好きな部分を組み合わせられます。":
      "A / B は元の候補。選ぶと C に反映し、表示中の季節で採用します。";
    const design = index===2 ? combineLooks(originals(),picks,coat) : pair[index].design;
    look.preview({...design, coat});
    active = index;
    season = coat;
    pairButtons.forEach((button,i)=>{
      button.textContent = i===2 ? "C 組み合わせ" : "AB"[i]+" "+pair[i].label;
      button.setAttribute("aria-pressed",String(i===active));
    });
    tagName.classList.remove("unnamed");
    tagName.translate=true;tagName.textContent = index===2?"C 組み合わせ":"AB"[index]+" "+pair[index].label;
    tagMix.textContent = sharesOf(design).map(m=>m.name).join(" × ");
    showViewing({...design, coat});
    differences.dataset.active = "ABC"[index];
  }
  function compareDetails() {
    const designs = originals();
    differences.replaceChildren();
    function row(label, read, always=false, swatch=false) {
      const values = designs.map(read);
      if (!always && values[0]===values[1]) return;
      differences.append(h("div",{},h("small",{},label),...values.map(value=>
        h("span",{title:swatch && value},swatch && value && h("i",{style:"background:"+value}),
          swatch && value ? coatColourName(value,hex=>hex) : value ?? "見本の色"))));
    }
    row("見本", r=>sharesOf(r).map(m=>m.name+" ×"+m.share).join("、"),true);
    row("保存時の季節",seasonName);
    row("耳の見本",r=>partName(r,"earBases"));
    row("顔の見本",r=>partName(r,"faceBases"));
    row("毛質",r=>partName(r,"furBases"));
    row("色分布",r=>partName(r,"zoneBases"));
    row("毛色",r=>varietyName(r.variety));
    row("夏毛",r=>r.palette.summer,true,true);
    row("冬毛",r=>r.palette.winter,true,true);
    row("耳先",r=>r.earShape==="rounded"?"丸い":"細い");
    for(const [key,label] of [["earWidth","耳幅"],["eyeSize","目"],["muzzleLength","鼻先"],["cheekWidth","頬"],["dewlap","マフ"]])
      row(label,r=>(r[key+"Percent"]??0)+"%");
    row("自動模様",r=>r.pattern.enabled?"#"+r.pattern.seed:"なし");
    MARKS.forEach((key,i)=>row((i<13?"":"斑"+(1+Math.floor((i-13)/4))+" ")+markControls[i].label,
      r=>(r.pattern.marks?.[key]??0)+"%"));
  }
  function endPair(focus,adopted) {
    if(!pair)return;
    look.preview(adopted??recipe.currentRecipe(),true);
    pair=null;
    sheet.classList.remove("paired");
    pairPanel.hidden=true;
    sync();
    shelf.scrollTop=previousScroll;
    if(focus)returnPick.focus({preventScroll:true});
  }
  document.addEventListener("keydown",e=>{
    if(!pair || e.ctrlKey || e.metaKey || e.altKey || e.isComposing || e.repeat ||
       e.target.closest("input,textarea,select,[contenteditable]"))return;
    if(e.key==="Escape")endPair(true);
    else if(/^[abc]$/i.test(e.key))display("abc".indexOf(e.key.toLowerCase()),season);
  });
  function startPair(a,b,button) {
    previousScroll=shelf.scrollTop;
    returnPick=button;
    pair=[a,b].map(i=>i===null
      ? {label:"今の子",design:normalRecipe(recipe.currentRecipe())}
      : {label:"候補 "+(i+1),design:looks[i].design});
    sheet.classList.add("paired");
    pairPanel.hidden=false;
    picks=null; steps=[]; builder.hidden=true; differences.hidden=false;
    compareDetails();
    differences.scrollTop=builder.scrollTop=0;
    display(0,WINTRY.includes(recipe.currentRecipe().coat)?"winter":"summer");
    pairButtons[0].focus();
  }
  function showShelf(visible) {
    if(!visible)endPair(false);
    shelf.hidden = !visible;
    sheet.classList.toggle("comparing", visible);
    compare.setAttribute("aria-expanded", String(visible));
    compare.textContent = visible ? "編集に戻る" : "見比べる " + looks.length;
    if (visible) {
      shelf.scrollTop = 0;
      syncDraftButtons();
    }
  }
  function syncDraftButtons() {
    const draft=JSON.stringify(normalRecipe(recipe.currentRecipe()));
    shelf.querySelectorAll(".with-draft").forEach((button,i)=>{
      const same=JSON.stringify(looks[i].design)===draft;
      button.disabled=same;
      button.textContent=same?"今の姿":"今の子と比べる";
    });
  }
  function drawShelf() {
    firstPick=null;
    compare.disabled = !looks.length;
    saveLook.disabled = damagedLooks || looks.length >= 6;
    saveLook.title = saveLook.disabled ? "候補は6つまで。見比べる画面で整理できます。" : "今の姿と写真をこの端末に残す";
    if(damagedLooks)saveLook.title="読めない候補があるため追加と削除を停止中";
    const visible=!shelf.hidden && looks.length > 0;
    const guide=h("p",{role:"status"},looks.length>1?"「比較に選ぶ」で二羽を選ぶと、同じ構図で見比べられます。":"編集で色や形を変えたら、候補を増やさず今の子と見比べられます。");
    shelf.replaceChildren(guide,
      h("p", { class: "note" }, "耳・顔の独立した見本や毛質を移せます。色分布は夏冬の単色を置き換え、模様は残します。"));
    if(damagedLooks)shelf.prepend(h("p",{role:"status"},"開ける候補だけ表示しています。元のデータを守るため追加と削除はできません。"));
    for (const [i, item] of looks.entries()) {
      const r = item.design;
      const colour=r.palette[WINTRY.includes(r.coat)?"winter":"summer"];
      const title = sharesOf(r).map(m => m.name).join(" × ")+"・"+seasonName(r)
        +(r.variety ? "・"+varietyName(r.variety) : "")
        +(colour && !moulting(r.coat) ? "・"+coatColourName(colour,hex=>hex) : "");
      const use = (part, label) => {
        const current = recipe.currentRecipe();
        // A fitted ear or face has a separate base row. Scalar sliders alone
        // cannot carry the shape back from the candidate shelf.
        const independent = part==="fur" || part==="zones" || (r.earBases && (part==="ears" || part==="face"));
        const source = independent ? combineLooks([current,r],{[part]:1},current.coat) : r;
        if(part==="zones"){
          source.palette={summer:null,winter:null};
          reconcileSeason(source);
        }
        const keys = independent || part==="all" ? [...new Set([...Object.keys(current),...Object.keys(source)])] : TRAITS[part];
        if (keys.every(key => JSON.stringify(current[key]) === JSON.stringify(source[key]))) {
          said.textContent = "今の子と同じ設定です。";
          return;
        }
        edit(target => takeLook(target, source, independent?"all":part));
        if (!said.textContent) said.textContent = "候補 " + (i + 1) + " の" + label + "を取り入れました。";
      };
      const remove = h("button", { type: "button", disabled:damagedLooks, class: "btn small quiet", onclick: () => {
        if (!confirm(document.documentElement.lang==="en"?"Remove look "+(i+1)+"? Your current edits will stay.":"候補 " + (i + 1) + " を外しますか？　編集中の姿は変わりません。")) return;
        try { updateLooks(looks.filter(l => l !== item)); said.textContent = "候補を外しました。"; }
        catch (error) { said.textContent = "候補を外せません ／ " + error.message; }
      } }, "外す");
      const labels = [["ears", r.earBases?"耳ごと":"耳"], ["face", r.faceBases?"顔ごと":"顔"], ["dewlap", "マフ"], ["fur","毛質"], ["zones","色分布"], ["colours", "夏冬の色"], ["pattern", "模様"]];
      const pick=h("button",{type:"button",class:"btn small","aria-pressed":"false",onclick:()=>{
        if(!firstPick){
          firstPick={i,button:pick};
          pick.textContent="A を解除";
          pick.setAttribute("aria-pressed","true");
          guide.textContent="A は候補 "+(i+1)+"。もう一羽を選んでください。";
        }else if(firstPick.i===i){
          drawShelf();
        }else{
          startPair(firstPick.i,i,firstPick.button);
        }
      }},"比較に選ぶ");
      shelf.append(h("div", { class: "saved-look" },
        h("img", { src: item.picture, alt: "候補 " + (i + 1) + " の撮影時の姿" }),
        h("div", {}, h("b", {}, "候補 " + (i + 1)), h("small", { title }, title),
          h("button",{type:"button",class:"btn small with-draft",onclick:e=>startPair(null,i,e.currentTarget)}),
          looks.length>1 && pick,h("button", { type: "button", class: "btn small", onclick: () => use("all", "姿") }, "この姿にする"), remove),
        h("div", { class: "chips", role: "group", "aria-label": "候補 " + (i + 1) + " から取り入れる部分" },
          ...labels.map(([part, label]) => h("button", { type: "button", onclick: () => use(part, label) }, label)))));
    }
    showShelf(visible);
  }
  try {
    stored = storage?.getItem(LOOKS) ?? null;
    if (stored !== null) {
      const items = JSON.parse(stored);
      if (!Array.isArray(items) || items.length > 6) throw new Error();
      for(const item of items) {
        try {
          const {design,picture}=item;
          if (typeof picture !== "string" || !/^data:image\/(jpeg|webp|png);base64,/.test(picture)) throw new Error();
          looks.push({design:normalRecipe(design),picture});
        } catch { damagedLooks=true; }
      }
      if(damagedLooks&&!looks.length)throw Error();
    }
    drawShelf();
  } catch {
    saveLook.disabled = compare.disabled = true;
    canReadLooks = false;
    compare.textContent = "候補を読めません";
  }
  // A first visit opens on the guide while the rabbit is still being made: `shown` turns true with
  // its first frame, and until then the pages turn without a view to follow them.
  let restoreCamera, savedView, shown = false;
  const guide = mountGuide({h, pictures, view, compose:guideDesign,
    begin() {
      flush();
      restoreCamera = shown ? look.borrowCamera() : null;
      savedView = viewButtons.findIndex(b => b.getAttribute("aria-pressed") === "true");
      const r = recipe.currentRecipe();
      return {original:r, id: sharesOf(r).sort((a,b) => b.share-a.share)[0].id, coat: SUMMERY.includes(r.coat) ? "summer" : "winter"};
    },
    show(s, design, seasonOnly, label) {
      if (!shown) return;
      if (seasonOnly) look.specimenCoat(design);
      else look.preview(design);
      tagName.classList.remove("unnamed");
      tagName.translate=true;tagName.textContent = label || s.name;
      tagMix.textContent = label ? sharesOf(design).map(m=>m.name).join(" × ") : "図鑑の見本";
      showViewing(design);
    },
    finish(s, part, design) {
      restoreCamera?.();
      viewButtons.forEach((b,i) => b.setAttribute("aria-pressed", String(i === savedView)));
      if (design) {
        edit(r=>takeLook(r,design,"all"));
      } else if (s) {
        mixing = false;
        showMode();
        const {bases} = recipe.currentRecipe();
        if (bases.length !== 1 || bases[0].id !== s.id || bases[0].version !== s.version) edit(r => chooseBody(r, s.id));
      }
      if (shown) look.preview(recipe.currentRecipe(), true);
      sync();
      if (design) {
        open(part==="coat"?"coat":"shape",false);
        said.textContent="選んだ部分を取り入れました。「候補に残す」で見比べられます。";
        tabs[part==="coat"?2:1].focus({preventScroll:true});
      } else if (s) {
        explore.children[{ear:0,face:1,coat:2}[part]].click();
        // The head anchor also follows short ears and ears hanging by the cheeks.
        if (part === "ear") look.earPortrait();
      }
    }
  });
  selector.append(guide.launch);
  sheet.append(guide.panel);
  sheet.append(h("header", {}, h("h2", {}, "アトリエ"), enter, album.library, roll, h("div",{class:"history-actions"},undo,redo)), warning, said, tablist, ...panels, shelf,pairPanel,
    h("div", { class: "go" }, h("div", { class: "save-actions" }, saveLook, compare), h("button", { type: "button", class: "btn main", onclick: handOver }, icon("out"), "この子を渡す")));
  sheet.append(album.panel);
  open("samples", false);

  function showTag() {
    const name = identity.name.value.trim();
    album.welcome.hidden=!name;
    album.welcome.textContent=recipe.albumId?"この子の写真を追加":"写真付きでアルバムに迎える";
    portrait.textContent = (name || "この子") + "の記念撮影";
    tagName.translate=!name;tagName.textContent = name || "名前のない一羽";
    tagName.classList.toggle("unnamed", !name);
    tagMix.textContent = sharesOf(recipe.currentRecipe()).map(m => m.name).join(" × ");
  }
  /** Bring every control in line with the rabbit. */
  // More than a sample as it comes: blended, reshaped, coloured, marked, or with parts borrowed.
  const own = r => sharesOf(r).length > 1 || r.pattern.enabled || Boolean(r.earBases || r.furBases || r.zoneBases) ||
    Object.values(r.palette).some(Boolean) || Boolean(r.dewlapPercent) || r.earShape !== "tapered" ||
    ["earWidthPercent", "eyeSizePercent", "muzzleLengthPercent", "cheekWidthPercent"].some(key => (r[key] ?? 100) !== 100);
  function sync() {
    if (!shelf.hidden && !pair) syncDraftButtons();
    const r = recipe.currentRecipe(), mix = sharesOf(r), total = mix.reduce((sum, m) => sum + m.share, 0);
    undo.disabled = !recipe.canUndo();
    // Gold marks the next step. Until this rabbit is the person's own, that is making it.
    sheet.toggleAttribute("data-own", own(r) || Boolean(identity.name.value.trim()));
    redo.disabled = !recipe.canRedo();
    showTag();
    for (const card of cards) {
      const mine = mix.find(m => m.id === card.id);
      card.box.classList.toggle("on", Boolean(mine));
      card.toggle.setAttribute("aria-pressed", String(Boolean(mine)));
      card.pips.hidden = !mine || mix.length < 2;
      card.kind.hidden = !card.pips.hidden;
      // A share from a file or a roll may be larger than the steps go: it shows as the most.
      card.steps.forEach((step, i) => {
        step.classList.toggle("on", Boolean(mine) && i < mine.share);
        step.setAttribute("aria-pressed", String(Boolean(mine) && i + 1 === Math.min(mine.share, SHARES)));
      });
    }
    mixBar.replaceChildren(...mix.map((m, i) => h("b", { style: "flex:" + m.share + ";background:" + TINT[i % TINT.length] })));
    legend.replaceChildren(...mix.map((m, i) => h("span", {}, h("i", { style: "background:" + TINT[i % TINT.length] }), m.name + " " + Math.round(100 * m.share / total) + "%")));
    // With two or more, the steps under each chosen sample say the rest.
    mixBar.hidden=legend.hidden=mixHelp.hidden=mix.length<2;
    mixHelp.textContent = mix.length<2 ? "" : "選んだ見本の目盛りで割合を調整できます。";
    inherited.replaceChildren();
    coatSources.replaceChildren();
    inherited.hidden=!r.earBases;
    coatSources.hidden=!(r.furBases||r.zoneBases);
    if(!inherited.hidden||!coatSources.hidden){
      for(const [key,label] of [["earBases","耳"],["faceBases","顔"],["furBases","毛質"],["zoneBases","色分布"]]){
        if(!r[key])continue;
        const text=partName(r,key);
        const group=key==="furBases"||key==="zoneBases"?coatSources:inherited;
        group.append(h("button",{type:"button",onclick:()=>edit(now=>{
          if(key==="furBases"||key==="zoneBases"){
            delete now[key];
            updateSchema(now);
            reconcileSeason(now);
            return;
          }
          now[key]=now.bases;
          if(["earBases","faceBases"].every(k=>JSON.stringify(now[k])===JSON.stringify(now.bases))){
            delete now.earBases; delete now.faceBases; updateSchema(now);
          }
        })},label+"　"+text+" → 体格に合わせる"));
      }
    }
    for (const s of [...sliders, dewlap]) { s.input.value = r[s.key]; s.value.textContent = r[s.key] + "%"; }
    for (const e of earShapes) e.button.setAttribute("aria-pressed", String(r.earShape === e.value));
    formerBox.hidden = !hasFormer(r);
    varietyBox.hidden = !takesVariety(r);
    varietyNote.hidden = !varietyBox.hidden;
    const flat = r.palette.summer || r.palette.winter;
    for (const d of dressed) d.button.setAttribute("aria-pressed", String(!flat && d.id === (r.variety?.id ?? null)));
    broken.checked = Number.isInteger(r.variety?.broken);
    reBroken.disabled = !broken.checked;
    for (const c of colours) {
      const chosen = r.palette[c.season]?.toLowerCase() ?? null;
      const preset = NATURAL.findIndex(([value]) => value === chosen);
      c.own.setAttribute("aria-pressed", String(chosen === null));
      c.natural.forEach((button, i) => button.setAttribute("aria-pressed", String(i === preset)));
      c.other.classList.toggle("on", chosen !== null && preset < 0);
      c.other.style.background = chosen !== null && preset < 0 ? chosen : "";
      if (chosen !== null && document.activeElement !== c.picker) c.picker.value = chosen;
      c.name.textContent = chosen === null ? varietyName(r.variety) ?? "見本の毛色" : coatColourName(chosen, colourName);
    }
    const marks = {...plainMarks(3), ...r.pattern.marks};
    for (const {key,label,pad} of pads) {
      const v = marks[key];
      if (pad.dataset.amount === String(v)) continue;
      pad.dataset.amount = v;
      pad.dataset.ink = Math.sign(v);
      pad.title = label + " · " + (v ? (v>0?"白":"黒")+Math.abs(v)+"%" : "元の毛色");
      pad.setAttribute("aria-label",pad.title);
    }
    for (const {key, input, value} of markControls) {
      const v = marks[key];
      input.value = String(v);
      const side = key === "shift" || key.startsWith("arc") ? ["左", "右"] :
        key.startsWith("position") ? ["後", "前"] : ["黒", "白"];
      value.textContent = (markMin(key) === 0 || !v ? "" : side[Number(v > 0)]) + Math.abs(v) + "%";
      input.setAttribute("aria-valuetext", value.textContent);
    }
    spots.forEach(({tab},i)=>{
      const size = marks["size"+(i+1)];
      tab.textContent = "斑 " + (i+1) + (size ? (size < 0 ? " 黒" : " 白") : "");
    });
    showSpot();
    patterned.checked = r.pattern.enabled;
    reroll.disabled = !r.pattern.enabled;
    const offered = SPECIAL_COATS.filter(([, , from]) => from.some(id => (r.zoneBases??mix).some(m => m.id === id)));
    seasonsOfChange.hidden = !offered.some(row=>row[3]);
    for(const {value,button} of transitions){
      button.hidden=!offered.some(row=>row[0]===value);
      button.setAttribute("aria-pressed",String(r.coat===value));
    }
    otherCoatsBox.hidden = !offered.some(row=>!row[3]);
    otherCoats.replaceChildren(...offered.filter(row=>!row[3]).map(([value, label]) => h("button", { type: "button", "aria-pressed": String(r.coat === value),
      onclick: () => edit(now => { now.coat = now.coat !== value ? value : WINTRY.includes(value) ? "winter" : "summer"; }) }, label)));
    showViewing(r);
    for (const f of fields) if (document.activeElement !== f.input) f.input.value = identity[f.key].value;
  }
  function showViewing(r) {
    const mix=sharesOf(r);
    for(const row of [r.earBases,r.faceBases,r.furBases,r.zoneBases])if(row)
      for(const m of sharesOf({bases:row}))if(!mix.some(b=>b.id===m.id))mix.push(m);
    seasonButtons[0].setAttribute("aria-pressed", String(SUMMERY.includes(r.coat)));
    seasonButtons[1].setAttribute("aria-pressed", String(WINTRY.includes(r.coat)));
    seasonNote.textContent = SPECIAL_COATS.find(([value]) => value === r.coat)?.[1] ?? "";
    sourceList.replaceChildren(...mix.map(m => {
      const {name, cite: reference, url} = species.find(({id}) => id === m.id);
      return h("li", {}, name, h("a", { href: url, target: "_blank", rel: "noopener" }, reference));
    }));
  }
  // Restore the resident rabbit first so a shared link can be declined or undone.
  let returned = false;
  if (storage) {
    try {
      baseline=storage.getItem(STORE);
      if (baseline!==null) { const local=JSON.parse(baseline); recipe.load(local); recipe.albumId=local.albumId; returned = true; }
    } catch { unreadable = true; }
  }
  if(unreadable)blocked("前回のデータを読み込めないため、上書きを止めています。");
  // Reading a recipe must never schedule a write back over a newer draft.
  const preparing = document.createTextNode("毛並みを整える間も、見本を選べます。");
  const fresh = !unreadable && !returned && !openedFromLink;
  mixing=recipe.currentRecipe().bases.length>1;
  showMode();
  recipe.subscribe(() => { said.textContent = ""; sync(); keep(); });
  said.replaceChildren(fresh ? preparing : unreadable ? "" : returned ? "前回の続きです。" : "");
  sync();
  if (fresh) guide.enter(true);
  return { saveIdentity:schedule, firstFrame() {
    shown = true;
    guide.launch.disabled = album.library.disabled = album.welcome.disabled = portrait.disabled = call.disabled = false;
    album.syncViewAvailability();
    if (said.contains(preparing) && !panels[0].hidden)
      said.replaceChildren("ユキウサギがこちらに気づくかな？",invite);
    else preparing.remove();
    if (!guide.panel.hidden) {
      restoreCamera = look.borrowCamera();
      guide.refresh();
    }
  }, viewFailed() {
    album.library.disabled = false;
    album.syncViewAvailability();
  }, openStudio() {
    if (hasView() && !enter.disabled) enter.click();
  }, openAlbumBackup() {
    album.library.disabled = false;
    album.openBackup();
  }, sync: adopted => { sync(); if (adopted) keep(); }, leaveStudio() {
    flush();
    guide.leave();
    if (!album.panel.hidden) album.hide(true);
    endPair(false);
    if (sheet.classList.contains("shooting")) {
      photo.leave();
      sheet.classList.remove("shooting");
    }
  } };
}
