// A named coat colour is part of each snapshot, so undo, files and links carry it.
// An asynchronous photo must not attach its album key to a later visitor.
// Album keys belong to local visits and their undo history, never portable avatars.
// Shared links are presented by the receiving screen before adoption.
// Keep the original format until the user edits a new area.
// Undo and redo exchange recipe snapshots. Only adopting a different rabbit
// also exchanges identity. Camera, lighting and animation stay with the viewer.
// Preserve independent ear and face rows across edits, undo, file and link loads.
// Manual marks are copied into each snapshot so a later drag cannot alter undo history.
// Replay the original dice version. Later local edits are saved as resolved traits.
import {rollAvatar, ROLL_VERSION} from "./avatar-random.js";
import {usageTerms} from "./avatar-terms.js";
import {species} from "./species.js";
import {MARKS, plainMarks, bases, kindOf, coatIds, generator, readRecipe, readWeights, readAvatar, makeAvatar, encodeAvatar, decodeAvatar, shareUrl, codeFromHash, designWeights, designBases, updateSchema} from "./avatar-data.js";
export {bases};

export function mountRecipe(panel, currentChoice, currentWidth, currentShape, palette, currentWeights, renderPattern, applyChoice, currentFace = () => ({eye: 100, muzzle: 100, cheek: 100}), currentDewlap = () => 0, currentVariety = () => null) {
  const save = panel.querySelector("#saveRecipe");
  const input = panel.querySelector('input[type="file"]');
  const message = panel.querySelector("output");
  let generation = null;
  let patternSeed = null, marks = null;
  // Whoever shows the rabbit's values hears of every change to them.
  const listeners = [];
  const changed = () => { for (const listener of listeners) listener(); };
  const enabled = panel.querySelector("#patternEnabled");
  function showPattern() { renderPattern(enabled.checked ? patternSeed : null, MARKS.map(k => (marks?.[k] ?? 0) / 100)); }
  function newSeed() { return crypto.getRandomValues(new Uint32Array(1))[0]; }
  let albumId = null, identityRevision=0;
  const history = [];
  const future = [];
  const undo = panel.querySelector("#undoRoll");
  // One step back: the recipe, and who the rabbit was when a met rabbit took its place.
  function remember(who = null) {
    future.length = 0;
    history.push({recipe: snapshot(), who});
    undo.disabled = false;
  }
  function clearHistory() {
    future.length = 0;
    history.length = 0;
    undo.disabled = true;
  }
  // A later manual edit owns its values; undo must not silently discard it.
  panel.addEventListener("input", event => {
    if (event.target !== input && !event.target.closest("#seedTools")) clearHistory();
  });
  document.querySelector("#season").addEventListener("change", clearHistory);
  const cards = panel.querySelector("#presetCards");
  for (const [i, {id, name}] of species.entries()) {
    const card = document.createElement("button");
    const kind = document.createElement("small");
    kind.textContent = kindOf(id);
    card.append(name, kind);
    card.onclick = () => {
      remember();
      applyChoice(currentChoice(), 100, "tapered", {summer:null,winter:null}, bases.map((_, j) => Number(i === j)));
      generation = null;
      marks = null;
      patternSeed = null;
      enabled.checked = false;
      showPattern();
      changed();
      message.textContent = name + "を選択";
    };
    cards.append(card);
  }
  function step(from, to) {
    if (!from.length) return;
    const {recipe, who, album} = from.pop();
    to.push({recipe: snapshot(), album:albumId, who: who && Object.fromEntries(Object.keys(identity).map(key => [key, identity[key].value]))});
    if (who) { albumId=album; identityRevision++; }
    if (who) for (const key of Object.keys(identity)) identity[key].value = who[key];
    undo.disabled = history.length === 0;
    restore(recipe);
  }
  undo.onclick = () => {
    step(history, future);
    message.textContent = "一つ前の子に戻した";
  };
  panel.querySelector("#rollWidth").onclick = () => {
    remember();
    const seed = generation?.seed ?? newSeed();
    const revision = ((generation?.earRevision ?? 0) + 1) >>> 0;
    const avatar = rollAvatar(seed, revision, generation?.version ?? ROLL_VERSION);
    applyChoice(currentChoice(), avatar.earWidthPercent, currentShape(), palette(), currentWeights(), currentFace(), currentDewlap(), currentVariety());
    generation = avatar.generation;
    changed();
    message.textContent = "耳幅 " + avatar.earWidthPercent + "%";
  };
  enabled.onchange = () => {
    if (enabled.checked && patternSeed === null) patternSeed = newSeed();
    showPattern();
    changed();
  };
  panel.querySelector("#rollPattern").onclick = () => {
    remember();
    patternSeed = newSeed();
    enabled.checked = true;
    showPattern();
    changed();
  };
  const seedInput = panel.querySelector("#rollSeed");
  const versionInput = panel.querySelector("#rollVersion");
  function generate(seed, version) {
    const avatar = rollAvatar(seed, 0, version);
    remember();
    applyChoice(avatar.coatIndex, avatar.earWidthPercent, avatar.earShape, avatar.palette, readWeights(avatar.bases), avatar.face, avatar.dewlap);
    marks = null;
    patternSeed = avatar.patternSeed;
    enabled.checked = true;
    showPattern();
    generation = avatar.generation;
    seedInput.value = String(seed);
    versionInput.value = String(version);
    changed();
    message.textContent = "生成シード " + seed + "（版" + version + "）";
  }
  panel.querySelector("#roll").onclick = () => generate(newSeed(), ROLL_VERSION);
  function replaySeed() {
    const text = seedInput.value.trim();
    const seed = Number(text);
    if (!/^\d{1,10}$/.test(text) || seed > 0xffffffff) {
      message.textContent = "シードは0〜4294967295の整数で入力";
      seedInput.focus();
      return;
    }
    generate(seed, Number(versionInput.value));
  }
  panel.querySelector("#replaySeed").onclick = replaySeed;
  seedInput.onkeydown = event => { if (event.key === "Enter") replaySeed(); };
  function snapshot() {
    const recipe = {
      ...designBases(currentWeights()),
      pattern: {version: marks ? ("bib" in marks ? 3 : 2) : 1, enabled:enabled.checked, seed:patternSeed, ...(marks && {marks: {...marks}})},
      generation,
      palette: palette(),
      ...(currentVariety() && {variety: {...currentVariety()}}),
      earShape: currentShape(),
      earWidthPercent: currentWidth(),
      eyeSizePercent: currentFace().eye,
      muzzleLengthPercent: currentFace().muzzle,
      cheekWidthPercent: currentFace().cheek,
      dewlapPercent: currentDewlap(),
      generator,
      coat: coatIds[currentChoice()]
    };
    if (recipe.variety) updateSchema(recipe);
    return recipe;
  }
  // Save the avatar data alone as a small file. Returns what to tell the person.
  function saveFile(onDownload) {
    let avatar;
    try { avatar = currentAvatar(); } catch (error) { return message.textContent = "保存できない ／ " + error.message; }
    const blob = new Blob([JSON.stringify({...avatar, usageTerms}, null, 2)], { type: "application/json" });
    const link = document.createElement("a");
    link.href = URL.createObjectURL(blob);
    link.download = (avatar.name.replace(/[\\/:*?"<>|\u0000-\u001f]/g, "").trim() || "avatar") + ".usagi.json";
    link.click();
    if(typeof onDownload==="function")onDownload();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    return message.textContent = link.download + " のダウンロードを開始しました。";
  }
  save.onclick = saveFile;
  function restore(recipe) {
    const r = readRecipe(recipe);
    applyChoice(r.choice, r.width, r.shape, r.colors, designWeights(r), r.face, r.dewlap, r.variety);
    marks = r.pattern.marks ?? null;
    patternSeed = r.pattern.seed;
    enabled.checked = r.pattern.enabled;
    showPattern();
    generation = r.generation;
    changed();
  }
  // Who made this rabbit; travels with the recipe in files and links.
  const identity = {name: panel.querySelector("#avatarName"), author: panel.querySelector("#avatarAuthor"), contact: panel.querySelector("#avatarContact")};
  const currentAvatar = () => makeAvatar(snapshot(), {name: identity.name.value, author: identity.author.value, contact: identity.contact.value});
  function openAvatar(data) {
    const avatar = readAvatar(data);
    albumId=null;
    identityRevision++;
    // The name goes in first: whoever hears of the change reads it together with the recipe.
    for (const key of Object.keys(identity)) identity[key].value = avatar[key];
    clearHistory();
    restore(avatar.recipe);
    return avatar;
  }
  const described = avatar => "「" + (avatar.name || "名前のない一羽") + "」" + (avatar.author ? "（作者 " + avatar.author + "）" : "");
  async function openCode(code) {
    try {
      message.textContent = described(openAvatar(await decodeAvatar(code))) + "をリンクから開いた";
      // Keep the address clean so a reload does not reopen over later edits.
      history_.replaceState(null, "", location.pathname + location.search);
    } catch (error) {
      message.textContent = "リンクを開けない ／ " + error.message;
    }
  }
  const history_ = window.history;
  // Put a link that opens this rabbit on the clipboard. Resolves to what to tell the person.
  async function copyLink(manual) {
    let url;
    try {
      url = shareUrl(location.origin + location.pathname, await encodeAvatar(currentAvatar()));
      await navigator.clipboard.writeText(url);
      return message.textContent = "リンクをコピーしました（" + url.length + " 文字）。";
    } catch (error) {
      if (url && typeof manual === "function") {
        manual(url);
        return message.textContent = "自動コピーできませんでした。下のリンクを選択してコピーできます。";
      }
      return message.textContent = "リンクを作れない ／ " + error.message;
    }
  }
  panel.querySelector("#copyLink").onclick = copyLink;
  function receiveLinks(receive = openCode) {
    const openFromAddress = () => {
      const code = codeFromHash(location.hash);
      if (code) receive(code);
    };
    addEventListener("hashchange", openFromAddress);
    openFromAddress();
  }
  panel.querySelector("#trioExample").onclick = async () => {
    try {
      const response = await fetch(new URL("./examples/trio.usagi.json", import.meta.url));
      if (!response.ok) throw new Error(String(response.status));
      const example = await response.json();
      const example_ = readAvatar(example).recipe;
      remember();
      restore(example_);
      message.textContent = "ユキウサギ・フレンチアンゴラ・アマミノクロウサギの作例";
    } catch (error) {
      message.textContent = "作例の読み込み失敗 ／ " + error.message;
    }
  };
  input.onchange = async () => {
    const file = input.files[0];
    if (!file) return;
    try {
      if (file.size > 65536) throw new Error("ファイルが大きすぎる");
      message.textContent = described(openAvatar(JSON.parse(await file.text()))) + "を開いた";
    } catch (error) {
      message.textContent = "読み込み失敗 ／ " + error.message;
    } finally {
      input.value = "";
    }
  };
  // For the export: the avatar as it stands, and its share code.
  return {
    receiveLinks,
    get identityRevision() { return identityRevision; },
    get albumId() { return albumId; },
    set albumId(id) { albumId=Number.isSafeInteger(id) && id>0 ? id : null; },
    currentAvatar,
    currentCode: async () => encodeAvatar(currentAvatar()),
    identity,
    // For a screen that edits the rabbit: the recipe as it stands, and one change to it.
    // `change` alters a copy of the recipe; `keep` makes the state before it one undo away
    // (pass false for the later steps of one drag).
    currentRecipe: snapshot,
    // A local pigment drag needs only one uniform update and one draw.
    editMarks(values, keep = true) {
      const next = snapshot();
      const merged = {...plainMarks(3), ...marks, ...values};
      const extended = MARKS.slice(9).some(k => merged[k] !== 0);
      next.pattern = {...next.pattern, version: extended ? 3 : 2, marks: merged};
      const validated = readRecipe(next).pattern;
      if (keep) remember();
      marks = validated.marks;
      showPattern();
      changed();
    },
    edit(change, keep = true) {
      const recipe = snapshot();
      change(recipe);
      readRecipe(recipe);
      if (keep) remember();
      restore(recipe);
    },
    newSeed,
    roll: () => panel.querySelector("#roll").click(),
    undo: () => undo.click(),
    canUndo: () => !undo.disabled,
    redo: () => step(future, history),
    canRedo: () => future.length > 0,
    // Open saved avatar data in place of the rabbit being made, with nothing to step back to.
    load: openAvatar,
    subscribe: listener => { listeners.push(listener); },
    copyLink,
    saveFile,
    // Show a rabbit met from a file in place of the one being made, before deciding.
    // `keep` makes it the rabbit being made, with the earlier one (and its name) one undo away;
    // `revert` puts the earlier one back as if nothing had happened.
    tryOn(avatar) {
      const met = readAvatar(avatar), before = snapshot();
      restore(met.recipe);
      return {
        keep() {
          future.length = 0;
          history.push({recipe: before, album:albumId, who: Object.fromEntries(Object.keys(identity).map(key => [key, identity[key].value]))});
          albumId=null;
          identityRevision++;
          undo.disabled = false;
          for (const key of Object.keys(identity)) identity[key].value = met[key];
          message.textContent = described(met) + "を迎えた（「一つ前の子に戻す」で元の子に戻る）";
        },
        revert() { restore(before); },
      };
    },
  };
}

