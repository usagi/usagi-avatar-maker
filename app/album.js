// Invalid album records stay intact on disk and cannot block the other photos.
// Browse saved frames independently of the live rig. Keep the first pick
// across pages and name searches, and only build cards for the visible page.
// Each rabbit starts with its first local page key. Older unlinked photos
// stand alone until explicitly filed. A name is a caption, never a key.
// The two-view reader borrows the camera without editing or using candidate slots.
// An album page is an immutable portrait and a complete, portable avatar.
// Keep these together in IndexedDB, separate from autosave and comparison slots.
// Open only on demand. A write is successful only after transaction commit.
import { readAvatar } from "./avatar-data.js";
import { setMessage, formatMessage, albumCountMessage, exportDoneMessage, restoreDoneMessage, restoreNoneMessage } from "./messages.js";

const RABBIT_ID_RE = /^r-[0-9a-f]{24}$/;
function newRabbitId() {
  const bytes = new Uint8Array(12);
  crypto.getRandomValues(bytes);
  return "r-" + [...bytes].map(b => b.toString(16).padStart(2, "0")).join("");
}

async function openAlbumDb() {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open("uam.album", 1);
    request.onupgradeneeded = () => request.result.createObjectStore("pages", {keyPath:"id", autoIncrement:true});
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

async function pages(mode, run) {
  const db = await openAlbumDb();
  try {
    return await new Promise((resolve, reject) => {
      const transaction = db.transaction("pages", mode);
      let resolvedValue, hasResolved = false;
      const request = run(transaction.objectStore("pages"), value => { resolvedValue = value; hasResolved = true; });
      transaction.oncomplete = () => resolve(hasResolved ? resolvedValue : request?.result);
      transaction.onabort = () => reject(transaction.error);
    });
  } finally { db.close(); }
}

const pageSize=12;
const chronological=(a,b)=>a.time-b.time || a.id-b.id;

const searchKey=value=>value.normalize("NFKC").toLowerCase().replace(/[ァ-ヶ]/g,c=>String.fromCharCode(c.charCodeAt(0)-96));
const owner = page => page.albumId ?? page.id;
const title = page => page.avatar.name || "名前のない一羽";

export function mountAlbum({h, recipe, look, onVisit, onCompare, describe, rename, onAlbumChange, showViewing, hasView = () => true}) {
  let selected=null, reading=null, shelfScroll=0;
  let offset=0, firstPick=null, returnTo=null;
  const search=h("input",{type:"search",class:"un-editor","aria-label":"名前で探す",placeholder:"今の名前・前の名前・番号で探す"});
  const order=h("select",{"aria-label":"写真の順番"},h("option",{value:"desc"},"新しい順"),h("option",{value:"asc"},"古い順"));
  const tools=h("div",{class:"album-tools",hidden:true},search,order);
  const paging=h("div",{class:"album-pages"});
  const tray=h("div",{class:"album-pick",hidden:true});
  const viewer=h("dialog",{class:"album-viewer","aria-label":"思い出の写真"});
  viewer.onclose=()=>{
    if(!viewer.open) {
      viewer.onkeydown=null;
      viewer.replaceChildren();
    }
  };
  const picker=h("div",{class:"album-picker",role:"group","aria-label":"一羽ずつ見る"});
  const story=h("div",{class:"album-story"});
  const reader=h("section",{class:"album-reader",hidden:true});
  const destination=h("small",{class:"album-target"});
  const separate=h("button",{type:"button",class:"btn small",onclick:()=>add(false,true)},"別の子として迎える");
  const library = h("button", {type:"button", class:"btn small", disabled:true, onclick:show}, "アルバム");
  const heading = h("h2", {}, "うちの子のアルバム");
  const status = h("p", {role:"status", class:"note"});
  const skipped=h("p",{class:"note un-warning",role:"status",hidden:true});
  const countNote = setMessage(h("p", {class:"note album-count", role:"status"}), "backup.count.zero");
  const scopeNote = setMessage(h("p", {class:"note album-scope"}), "backup.scope.note");
  let backupModule = null, backupBusy = false, pendingRestore = null, lastAlbumCount = 0;
  const loadBackup = () => (backupModule ??= import("./album-backup.js"));
  const exportAllBtn = setMessage(h("button", {type:"button", class:"btn small", disabled:true, onclick:()=>runExport(null)}), "backup.export.all");
  const exportSelectedBtn = setMessage(h("button", {type:"button", class:"btn small", disabled:true, onclick:()=>runExport(selected)}), "backup.export.selected");
  const importInput = h("input", {type:"file", accept:".zip,.usagi-album.zip,application/zip", class:"album-backup-file", onchange:handleImportFile});
  const importLabel = h("label", {class:"btn small album-import-label"}, setMessage(h("span", {}), "backup.import.label"), importInput);
  const backupStatus = h("p", {class:"note album-backup-status", role:"status", hidden:true});
  const previewSummary = h("p", {class:"note backup-preview-summary"});
  const previewRabbits = h("p", {class:"note backup-preview-rabbits"});
  const previewConflict = setMessage(h("p", {class:"note un-warning backup-preview-conflict", hidden:true}), "backup.confirm.conflict");
  const confirmRestoreBtn = setMessage(h("button", {type:"button", class:"btn main small un-primary", disabled:true, onclick:handleConfirmRestore}), "backup.confirm.button");
  const cancelRestoreBtn = setMessage(h("button", {type:"button", class:"btn small", onclick:cancelRestore}), "backup.confirm.cancel");
  const backupPreview = h("div", {class:"backup-preview", hidden:true},
    previewSummary, previewRabbits, previewConflict,
    h("div", {class:"backup-preview-actions"}, confirmRestoreBtn, cancelRestoreBtn));
  const backupPanel = h("details", {class:"album-backup"},
    setMessage(h("summary", {}), "backup.panel.title"),
    setMessage(h("p", {class:"note"}), "backup.panel.hint"),
    h("div", {class:"album-backup-actions un-tools"}, exportAllBtn, exportSelectedBtn, importLabel),
    backupStatus, backupPreview);
  function syncBackupButtons() {
    exportAllBtn.disabled = backupBusy || lastAlbumCount === 0;
    exportSelectedBtn.disabled = backupBusy || selected === null;
    importInput.disabled = backupBusy;
    importLabel.classList.toggle("is-disabled", backupBusy);
    cancelRestoreBtn.disabled = backupBusy;
    confirmRestoreBtn.disabled = backupBusy || !pendingRestore ||
      pendingRestore.plan.conflicts > 0 || pendingRestore.plan.added === 0;
  }
  function showBackupMessage(key, args = {}, warn = false) {
    setMessage(backupStatus, key, args);
    backupStatus.classList.toggle("un-warning", warn);
    backupStatus.hidden = false;
  }
  function clearBackupPreview() {
    pendingRestore = null;
    backupPreview.hidden = true;
    previewConflict.hidden = true;
    importInput.value = "";
    syncBackupButtons();
  }
  function showBackupError(error, context = "restore") {
    const code = error?.code;
    if (error?.name === "QuotaExceededError") showBackupMessage("backup.error.quota", {}, true);
    else if (code === "TOO_MANY_PHOTOS") showBackupMessage("backup.error.tooMany", {max: error.max ?? 500}, true);
    else if (code === "SIZE_LIMIT_EXCEEDED") showBackupMessage("backup.error.sizeLimit", {}, true);
    else if (code === "UNSUPPORTED_VERSION") showBackupMessage("backup.error.version", {version: String(error.version ?? "?")}, true);
    else if (code === "UNSUPPORTED_METHOD") showBackupMessage("backup.error.method", {}, true);
    else if (code === "INVALID_PATH") showBackupMessage("backup.error.path", {}, true);
    else if (code === "CONFLICT" && context === "restore") showBackupMessage("backup.error.conflict", {conflicts: error.conflicts ?? 1}, true);
    else if (code === "CORRUPT_BACKUP" && context === "restore") showBackupMessage("backup.error.corrupt", {}, true);
    else showBackupMessage(context === "export" ? "backup.error.exportFailed" : "backup.error.failed", {reason: error?.message || "—"}, true);
  }
  function renderRestorePreview(plan) {
    setMessage(previewSummary, "backup.confirm.summary", {
      added: plan.added,
      skipped: plan.duplicates,
      conflicts: plan.conflicts,
    });
    const lang = document.documentElement.lang === "en" ? "en" : "ja";
    const unnamed = formatMessage(lang, "backup.unnamed");
    const list = (plan.rabbitNames.length ? plan.rabbitNames : plan.allRabbitNames).map(n => n || unnamed);
    const sep = lang === "en" ? ", " : "、";
    const shown = list.length > 8 ? list.slice(0, 8).join(sep) + " …" : list.join(sep);
    if (shown) {
      setMessage(previewRabbits, "backup.confirm.rabbits", {names: shown});
      previewRabbits.hidden = false;
    } else {
      previewRabbits.hidden = true;
    }
    previewConflict.hidden = plan.conflicts === 0;
    backupPreview.hidden = false;
    syncBackupButtons();
  }
  if (typeof MutationObserver !== "undefined" && typeof document !== "undefined") {
    new MutationObserver(() => {
      if (pendingRestore && !backupPreview.hidden) renderRestorePreview(pendingRestore.plan);
    }).observe(document.documentElement, { attributes: true, attributeFilter: ["lang"] });
  }
  function backupFileName(onlyOwnerId) {
    const day = new Date().toISOString().slice(0, 10);
    return onlyOwnerId == null
      ? `usagi-album-backup-${day}.usagi-album.zip`
      : `usagi-album-rabbit-${onlyOwnerId}-${day}.usagi-album.zip`;
  }
  async function runExport(onlyOwnerId) {
    if (backupBusy) return;
    backupBusy = true;
    syncBackupButtons();
    showBackupMessage("backup.status.exporting");
    try {
      const mod = await loadBackup();
      const records = await pages("readonly", store => store.getAll());
      const { bytes, manifest, skipped } = mod.buildAlbumBackup(records, { onlyOwnerId });
      if (!manifest.count) {
        if (skipped > 0) showBackupMessage("backup.error.allSkipped", { skipped }, true);
        else showBackupMessage("backup.error.empty", {}, true);
        return;
      }
      const blob = new Blob([bytes], { type: "application/zip" });
      const url = URL.createObjectURL(blob);
      const link = document.createElement("a");
      link.href = url;
      link.download = backupFileName(onlyOwnerId);
      document.body.append(link);
      link.click();
      link.remove();
      setTimeout(() => URL.revokeObjectURL(url), 10000);
      const msg = exportDoneMessage(manifest.rabbitCount, manifest.count, skipped);
      showBackupMessage(msg.key, msg.args, skipped > 0);
    } catch (error) {
      showBackupError(error, "export");
    } finally {
      backupBusy = false;
      syncBackupButtons();
    }
  }
  async function handleImportFile() {
    const file = importInput.files?.[0];
    if (!file || backupBusy) return;
    backupBusy = true;
    pendingRestore = null;
    backupPreview.hidden = true;
    syncBackupButtons();
    showBackupMessage("backup.import.checking");
    try {
      const mod = await loadBackup();
      const bytes = new Uint8Array(await file.arrayBuffer());
      const parsed = mod.parseAlbumBackup(bytes);
      const records = await pages("readonly", store => store.getAll());
      const plan = mod.planAlbumRestore(parsed, records);
      pendingRestore = { parsed, plan };
      backupStatus.hidden = true;
      renderRestorePreview(plan);
    } catch (error) {
      clearBackupPreview();
      showBackupError(error);
    } finally {
      importInput.value = "";
      backupBusy = false;
      syncBackupButtons();
    }
  }
  async function handleConfirmRestore() {
    if (!pendingRestore || backupBusy) return;
    const { parsed, plan } = pendingRestore;
    if (plan.conflicts > 0 || plan.added === 0) return;
    backupBusy = true;
    syncBackupButtons();
    showBackupMessage("backup.status.restoring");
    try {
      const mod = await loadBackup();
      const outcome = await mod.commitAlbumRestore(openAlbumDb, parsed, plan.existingFingerprint);
      clearBackupPreview();
      if (outcome.added > 0) {
        const msg = restoreDoneMessage(outcome.firstName, outcome.added);
        showBackupMessage(msg.key, msg.args);
      } else {
        const msg = restoreNoneMessage(outcome.duplicates);
        showBackupMessage(msg.key, msg.args);
      }
      if (!panel.hidden) await refresh("");
    } catch (error) {
      if (error?.code === "STALE_STATE") {
        try {
          const mod = await loadBackup();
          const records = await pages("readonly", store => store.getAll());
          const updatedPlan = mod.planAlbumRestore(parsed, records);
          pendingRestore = { parsed, plan: updatedPlan };
          renderRestorePreview(updatedPlan);
          showBackupMessage("backup.error.stale", {}, true);
        } catch (refreshError) {
          clearBackupPreview();
          showBackupError(refreshError);
        }
      } else {
        showBackupError(error);
      }
    } finally {
      backupBusy = false;
      syncBackupButtons();
    }
  }
  function cancelRestore() {
    clearBackupPreview();
    showBackupMessage("backup.status.cancelled");
  }
  const print = h("div",{class:"portraits welcome-print"});
  const list = h("div", {class:"portraits"});
  const close = h("button", {type:"button", class:"btn small", onclick:()=>hide()}, "編集に戻る");
  const nameField = h("input",{class:"un-editor",maxlength:recipe.identity.name.maxLength,placeholder:"あとでつけても大丈夫",
    oninput:()=>rename(nameField.value)});
  const welcome = h("button",{type:"button",class:"btn main",disabled:true,onclick:()=>{
    openPanel();
    add(false);
  }},"写真付きでアルバムに迎える");
  const save = h("button", {type:"button", class:"btn main", onclick:()=>add(false)}, "今の一羽を写真付きで残す");
  const pose = h("button", {type:"button", class:"btn small", onclick:()=>add(true)}, "この瞬間をアルバムに残す");
  const result = h("p", {role:"status", class:"capture-state"});
  const panel = h("section", {class:"album", hidden:true, "aria-label":"うちの子のアルバム"},
    reader,h("header", {}, heading, close), status, skipped, print, tools,picker,story,
    h("label",{class:"field"},h("span",{},"この子の名前"),nameField),destination,h("div",{class:"album-save"},save,separate),
    countNote, scopeNote, backupPanel,
    tray,list,paging,viewer);
  let revision = 0;
  function finishReading() {
    if(!reading)return;
    reading=null;
    look.preview(recipe.currentRecipe(),true);
    showViewing(recipe.currentRecipe());
    reader.hidden=true;
    reader.replaceChildren();
    panel.scrollTop=shelfScroll;
    returnTo?.focus({preventScroll:true});
    returnTo=null;
  }
  function changeSeason(coat) {
    if(!reading)return false;
    reading.coat=coat;
    reading.display(reading.active);
    return true;
  }
  const dateLabel=(time,style="short")=>h("time",{"data-date":style,datetime:new Date(time).toISOString()});
  function compareTime(oldest,latest,current,chosen=false) {
    returnTo=document.activeElement;
    try {
      const designs=[readAvatar(oldest.avatar).recipe,current?recipe.currentRecipe():readAvatar(latest.avatar).recipe];
      const labels=chosen?["写真 A","写真 B"]:[owner(oldest)===oldest.id && !oldest.refiled?"迎えた日":"最初の写真",current?"今の姿":"最新の写真"];
      const names=[title(oldest),current?recipe.identity.name.value.trim()||"今の子":title(latest)];
      const buttons=labels.map((label,i)=>h("button",{type:"button",class:"btn",onclick:()=>display(i)},label));
      const note=h("p",{class:"note"});
      function display(i) {
        reading.active=i;
        const design={...designs[i],coat:reading.coat??designs[i].coat};
        look.preview(design);
        showViewing(design,names[i]);
        buttons.forEach((b,k)=>b.setAttribute("aria-pressed",String(i===k)));
        note.textContent=labels[i]+"　"+describe(design);
      }
      shelfScroll=panel.scrollTop;
      reader.replaceChildren(h("h2",{},chosen?"二枚の姿を見比べる":names[0]===names[1]?names[0]+"の歩み":names.join(" → ")),
        h("div",{class:"chips"},...buttons),note,
        h("div",{class:"album-memories"},...[oldest,...(latest.id===oldest.id?[]:[latest])].map(page=>
          h("figure",{},h("img",{translate:page.avatar.name?"no":"yes",src:page.picture,alt:title(page)}),
            h("figcaption",{},dateLabel(page.time),"　",h("span",{translate:page.avatar.name?"no":"yes"},title(page)))))),
        h("p",{class:"note"},"同じ構図で切り替えられます。夏毛・冬毛を選ぶと両方の季節が揃います。"),
        h("button",{type:"button",class:"btn small",onclick:finishReading},"写真に戻る"));
      reading={display};
      reader.hidden=false;
      panel.scrollTop=0;
      display(0);
      buttons[0].focus();
    } catch(error) { finishReading(); status.textContent="見比べられません。"+error.message; }
  }
  // The original photograph keeps the gesture and framing that the recipe
  // alone cannot reproduce. Arrow keys move through this sequence only.
  function openPhotos(sequence,index,paired=false) {
    const frames=h("div",{class:"album-frames"});
    const caption=h("strong",{"aria-live":"polite"});
    const button=(label,run)=>h("button",{type:"button",class:"btn small",onclick:run},label);
    const closePhoto=button("一覧に戻る",()=>viewer.close());
    const prev=button("前の写真",()=>showFrame(index-1));
    const next=button("次の写真",()=>showFrame(index+1));
    function showFrame(i) {
      if(i<0||i>=sequence.length)return;
      index=i;
      prev.disabled=i===0;
      next.disabled=i===sequence.length-1;
      caption.textContent=paired?"二枚の思い出":(i+1)+" / "+sequence.length+" 枚";
      frames.replaceChildren(...(paired?sequence:[sequence[i]]).map((page,k)=>
        h("figure",{},h("img",{translate:page.avatar.name?"no":"yes",src:page.picture,alt:title(page)}),
          h("figcaption",{},h("b",{translate:page.avatar.name?"no":"yes"},(paired?"AB"[k]+"　":"")+title(page)),dateLabel(page.time,"clock")))));
    }
    viewer.onkeydown=e=>{
      if(!paired && ["ArrowLeft","ArrowRight"].includes(e.key)){
        e.preventDefault();
        showFrame(index+(e.key==="ArrowLeft"?-1:1));
      }
    };
    const compare=button("同じ構図で3D比較",()=>{
      viewer.close();
      compareTime(sequence[0],sequence[1],false,true);
    });
    viewer.replaceChildren(h("header",{},caption,closePhoto),frames,
      h("footer",{},...(paired?(hasView()?[compare]:[]):[prev,next])));
    showFrame(index);
    viewer.showModal();
  }
  function syncViewAvailability() {
    const ok = hasView();
    save.disabled = separate.disabled = pose.disabled = welcome.disabled = !ok;
    save.hidden = !ok;
    separate.hidden = !ok || !recipe.albumId;
  }
  function hide(preserveState = false) {
    if(viewer.open)viewer.close();
    returnTo=null;
    search.oninput=order.onchange=null;
    firstPick=null;
    if (!preserveState) {
      selected=null;
      search.value="";
      offset=0;
      clearBackupPreview();
      backupStatus.hidden=true;
    }
    tools.hidden=tray.hidden=true;
    finishReading();
    revision++;
    panel.hidden = true;
    for(const node of [picker,story,print,list,paging,tray])node.replaceChildren();
    if (!preserveState) library.focus();
  }
  function openPanel() {
    revision++;
    skipped.hidden=true;
    const message = recipe.albumId?"編集中の子に追加します。改名しても写真はつながります。":"新しい一羽として残します。";
    destination.textContent=message;
    syncViewAvailability();
    panel.hidden = false;
    nameField.value = recipe.identity.name.value;
    panel.scrollTop = 0;
    close.focus({preventScroll:true});
  }
  function show() {
    openPanel();
    refresh();
  }
  function openBackup() {
    show();
    backupPanel.open = true;
    const summary = backupPanel.querySelector("summary");
    summary?.focus({preventScroll:true});
    backupPanel.scrollIntoView({block:"nearest"});
  }
  function failure(node, error) {
    node.textContent = error?.name === "QuotaExceededError" ? "写真を保存できません。容量を空けて再試行するか、「保存・共有」で設計図を保存してください。" :
      error?.name === "AbortError" || !error ? "アルバムの処理が中断されました。もう一度お試しください。" :
      "アルバムを利用できません。"+(error?.message || "ブラウザーの保存設定を確認してください。");
  }
  function arrange(all,first) {
    all.sort(chronological);
    const groups=new Map();
    for(const page of all) {
      const id=owner(page);
      if(!groups.has(id))groups.set(id,[]);
      groups.get(id).push(page);
    }
    const entries=[...groups].sort((a,b)=>chronological(b[1].at(-1),a[1].at(-1)));
    lastAlbumCount=all.length;
    const countMsg=albumCountMessage(entries.length,all.length);
    setMessage(countNote,countMsg.key,countMsg.args);
    syncBackupButtons();
    const aliases=new Map(entries.map(([id,photos])=>[id,searchKey("#"+id+" "+[...new Set(photos.map(title))].join(" "))]));
    tools.hidden=all.length<2;
    search.hidden=entries.length<2;
    if(search.hidden)search.value="";
    firstPick=null;
    tray.hidden=true;
    tray.replaceChildren();
    const label=([id,photos])=>title(photos.at(-1))+"  #"+id;
    const resident=groups.get(recipe.albumId);
    if(!resident)destination.textContent="この姿を新しい一枚として残します。";
    else destination.textContent="追加先　"+label([recipe.albumId,resident])+"　改名しても同じ子に残ります。";
    if(!groups.has(selected))selected=null;
    syncBackupButtons();
    const choose=id=>{
      selected=id;
      offset=0;
      print.replaceChildren();
      status.textContent=id?"撮影時の名前と姿を残しています。":"写真を押すと、一枚ずつ見返せます。";
      syncBackupButtons();
      render();
    };
    const tabs=[null,...entries.map(([id])=>id)].map((id,i)=>{
      const last=groups.get(id)?.at(-1);
      return h("button",{type:"button",onclick:()=>choose(id)},last&&h("img",{src:last.picture,alt:"",loading:"lazy"}),
        i?label(entries[i-1])+"・"+groups.get(id).length+"枚":"すべて");
    });
    picker.replaceChildren(...(entries.length?tabs:[]));
    search.oninput=()=>{picker.scrollLeft=0;choose(null)};
    order.onchange=()=>choose(selected);
    function pick(page,button) {
      if(firstPick && firstPick!==page) {
        openPhotos([firstPick,page],0,true);
        return;
      }
      firstPick=firstPick?null:page;
      tray.hidden=!firstPick;
      if(firstPick)tray.replaceChildren(h("img",{src:page.picture,alt:""}),
        h("span",{},"A　"+title(page)+"　もう一枚を選ぼう"),
        h("button",{type:"button",class:"btn small",onclick:()=>pick(page)},"選択解除"));
      else tray.replaceChildren();
      for(const b of panel.querySelectorAll(".pick-photo")){
        const active=firstPick && b===button;
        b.setAttribute("aria-pressed",String(!!active));
        b.textContent=active?"A を解除":firstPick?"B に選ぶ":"見比べる";
      }
    }
    function photoCard(page,sequence,featured) {
      const tile=card(page,featured);
      const image=tile.querySelector("img");
      const frame=h("button",{type:"button",class:"open-photo","aria-label":title(page)+"の写真を開く",
        onclick:()=>openPhotos(sequence,sequence.indexOf(page))});
      image.replaceWith(frame);
      frame.append(image);
      if(!featured)tile.querySelector("small").replaceChildren(dateLabel(page.time,"clock"));
      if(all.length>1)tile.insertBefore(h("button",{type:"button",class:"btn small pick-photo",
        "aria-pressed":String(page===firstPick),onclick:e=>pick(page,e.currentTarget)},
        page===firstPick?"A を解除":firstPick?"B に選ぶ":"見比べる"),tile.querySelector("div"));
      return tile;
    }
    if(first)print.append(photoCard(first,all,true));
    function render() {
      const query=searchKey(search.value.trim());
      const matches=id=>!query||aliases.get(id).includes(query);
      const photos=groups.get(selected);
      tabs.forEach((b,i)=>b.hidden=i>0&&!matches(entries[i-1][0]));
      tabs.forEach((b,i)=>b.setAttribute("aria-pressed",String((i?entries[i-1][0]:null)===selected)));
      story.replaceChildren();
      if(photos) {
        const current=selected===recipe.albumId;
        const oldest=photos[0],latest=photos.at(-1);
        story.append(h("small",{},dateLabel(oldest.time),"　",...(title(latest)===title(oldest)?[oldest]:[oldest,latest]).flatMap((page,i)=>
          [i?" → ":"",h("span",{translate:page.avatar.name?"no":"yes"},title(page))])));
        if(hasView() && (current||photos.length>1))story.append(h("button",{type:"button",class:"btn small",
          onclick:()=>compareTime(oldest,latest,current)},(oldest.id===selected&&!oldest.refiled?"迎えた日":"最初の写真")+(current?"と今を見比べる":"と最新を見比べる")));
      }
      const sequence=photos??all.filter(page=>matches(owner(page)));
      const rows=sequence.filter(page=>!print.childElementCount||page!==first);
      if(order.value==="desc")rows.reverse();
      offset=Math.min(offset,Math.max(0,Math.floor((rows.length-1)/pageSize)*pageSize));
      paging.replaceChildren();
      if(!rows.length && !print.childElementCount && query)paging.append("この名前の写真は見つかりません。");
      if(rows.length>pageSize) {
        const go=delta=>{
          offset+=delta*pageSize;
          render();
          list.querySelector("button")?.focus({preventScroll:true});
          (firstPick?tray:list).scrollIntoView({block:"start"});
        };
        paging.append(h("button",{type:"button",class:"btn small",disabled:!offset,onclick:()=>go(-1)},"前のページ"),
          h("small",{},(offset+1)+"–"+Math.min(offset+pageSize,rows.length)+" / "+rows.length+" 枚"),
          h("button",{type:"button",class:"btn small",disabled:offset+pageSize>=rows.length,onclick:()=>go(1)},"次のページ"));
      }
      list.replaceChildren(...rows.slice(offset,offset+pageSize).map(page=>{
        const tile=photoCard(page,sequence,false);
        if(entries.length>1){
          const target=h("select",{"aria-label":"写真の移動先"},h("option",{value:""},"移動先を選ぶ"));
          const move=h("button",{type:"button",class:"btn small",disabled:true,onclick:async()=>{
            const id=Number(target.value);
            if(!id)return;
            move.disabled=true;
            try {
              const moved = await pages("readwrite",(store,done)=>{
                const request=store.getAll();
                request.onsuccess=()=>{
                  const all=request.result;
                  const sourceOwner=owner(page);
                  const current=all.find(r=>r.id===page.id);
                  const targetExists=all.some(r=>owner(r)===id);
                  if(!current || owner(current)!==sourceOwner || !targetExists) {store.transaction.abort();return;}
                  const remainingInSource=all.filter(r=>r.id!==page.id && owner(r)===sourceOwner).length;
                  const targetMembers=all.filter(r=>owner(r)===id);
                  const targetRabbitId=targetMembers
                    .map(r=>r.rabbitId)
                    .find(rid=>typeof rid==="string" && RABBIT_ID_RE.test(rid)) ?? newRabbitId();
                  for(const member of targetMembers) {
                    if(member.id===page.id) continue;
                    if(typeof member.rabbitId!=="string" || !RABBIT_ID_RE.test(member.rabbitId))
                      store.put({...member,rabbitId:targetRabbitId});
                  }
                  const next={...current,albumId:id,refiled:true,rabbitId:targetRabbitId};
                  const putReq=store.put(next);
                  putReq.onsuccess=()=>done({remainingInSource});
                };
                return request;
              });
              if(recipe.albumId===owner(page) && moved?.remainingInSource===0) {
                recipe.albumId=id;
                onAlbumChange();
              }
              if(!panel.hidden){selected=id;await refresh("この写真を移しました。");}
            } catch(error){failure(status,error);}
            finally{move.disabled=false;}
          }},"移す");
          target.onchange=()=>{move.disabled=!target.value};
          const details=h("details",{},h("summary",{},"写真を整理"),target,move);
          details.ontoggle=()=>{
            if(details.open && target.length===1)
              for(const entry of entries)if(entry[0]!==owner(page))
                target.append(h("option",{value:entry[0],translate:entry[1].at(-1).avatar.name?"no":"yes"},label(entry)));
          };
          tile.append(details);
        }
        return tile;
      }));
    }
    render();
  }
  async function refresh(message = "", added) {
    const ticket = ++revision;
    status.textContent = "写真を開いています…";
    try {
      const records = await pages("readonly", store=>store.getAll());
      if (ticket !== revision) return;
      // Leave unknown recipe versions visible as photos. Only skip records
      // that cannot be safely indexed, captioned or decoded as local images.
      const all=records.filter(page=>page?.avatar && Number.isSafeInteger(page.id) &&
        Number.isSafeInteger(owner(page)) && Number.isFinite(page.time) && Math.abs(page.time)<=8.64e15 &&
        (page.avatar.name==null || typeof page.avatar.name==="string") &&
        typeof page.picture==="string" && /^data:image\/(webp|png|jpeg);base64,/.test(page.picture));
      skipped.hidden=all.length===records.length;
      if(!skipped.hidden)skipped.textContent="表示できない写真が"+(records.length-all.length)+"枚あります。元のデータは残っています。";
      const fresh = added && all.find(page=>page.id===added);
      const name = fresh?.avatar?.name;
      const first = name && fresh.albumId==null;
      print.replaceChildren();
      arrange(all,first?fresh:null);
      if(first) {
        panel.scrollTop=0;
        status.textContent="ようこそ、"+name+"。アルバムに最初の一枚を残しました。";
        if(!matchMedia("(prefers-reduced-motion: reduce)").matches) look.greet(fresh.avatar);
        return;
      }
      status.textContent = message || (all.length ? "会いに行くと編集中の子と交代します。「一つ戻す」で戻れます。" : "最初の一羽を残そう。撮影スタジオで好きなしぐさも選べます。");
    } catch (error) { if (ticket === revision) failure(status, error); }
  }
  async function add(studio, split=false) {
    const node = studio ? result : status;
    const ticket = revision;
    separate.disabled = save.disabled = pose.disabled = welcome.disabled = nameField.disabled = true;
    node.textContent = "写真を仕上げています…";
    try {
      const previous=recipe.albumId;
      const identity=recipe.identityRevision;
      const albumId=split?null:previous;
      const avatar = recipe.currentAvatar();
      if (studio) look.photo.pause();
      const picture = (await look.stageImage()).toDataURL("image/webp", 0.92);
      const time = Date.now();
      const id = await pages("readwrite", (store, done) => {
        if (albumId == null) {
          const req = store.add({avatar, picture, time, albumId: null, rabbitId: newRabbitId()});
          req.onsuccess = () => done(req.result);
          return req;
        }
        const readReq = store.getAll();
        readReq.onsuccess = () => {
          const existingRabbitId = readReq.result
            .filter(r => owner(r) === albumId)
            .map(r => r.rabbitId)
            .find(rid => typeof rid === "string" && RABBIT_ID_RE.test(rid));
          const record = existingRabbitId
            ? {avatar, picture, time, albumId, rabbitId: existingRabbitId}
            : {avatar, picture, time, albumId};
          const addReq = store.add(record);
          addReq.onsuccess = () => done(addReq.result);
        };
        return readReq;
      });
      if(recipe.identityRevision===identity && recipe.albumId===previous && !albumId) {
        recipe.albumId=id;
        onAlbumChange();
      }
      if(!panel.hidden) {
        separate.hidden=!recipe.albumId;
        selected=null;
        offset=0;
        search.value="";
      }
      const message = (avatar.name || "この子")+"をアルバムに残しました。";
      if (studio) result.textContent = message;
      if (!panel.hidden) await refresh(message,!studio && ticket===revision ? id : undefined);
    } catch (error) { failure(node,error); }
    finally { nameField.disabled = false; syncViewAvailability(); }
  }
  function card({avatar, picture, time, id, albumId}, first) {
    const name = avatar.name || "名前のない一羽";
    const remove = h("button", {type:"button", class:"btn small quiet", onclick:async()=>{
      if (!confirm(document.documentElement.lang==="en"?"Delete this photo and design for “"+(avatar.name||"Unnamed rabbit")+"”? Your studio and looks will stay.":"「"+name+"」のこの一枚と設計図をアルバムから削除しますか？　アトリエと候補には影響しません。")) return;
      remove.disabled = true;
      try {
        await pages("readwrite", store=>store.delete(id));
        if (!panel.hidden) await refresh("アルバムから一枚削除しました。");
      } catch (error) { failure(status,error); }
      finally { remove.disabled = false; }
    }}, "削除");
    const tile = h("article", {"aria-label":name,...(avatar.name?{"data-rabbit-name":"true"}:{})}, h("img",{translate:avatar.name?"no":"yes",src:picture, alt:name, loading:"lazy"}),
      h("b",{translate:avatar.name?"no":"yes"},name), h("small",{},dateLabel(time)));
    if(first) {
      tile.className="homecoming";
      const date=dateLabel(time,"long");
      tile.querySelector("small").replaceChildren(date);
      tile.prepend(h("span",{class:"keepsake"},"うちの子記念日"));
    }
    try {
      const data = readAvatar(avatar);
      const visit = h("button",{type:"button",class:"btn small",onclick:()=>{
        onVisit(data,albumId??id);
        hide();
      }}, "会いに行く");
      const compare = h("button",{type:"button",class:"btn small",onclick:()=>{
        try { onCompare(data.recipe, picture); hide(); }
        catch(error) { status.textContent = "候補に追加できません。"+error.message; }
      }}, "候補へ");
      tile.append(h("small",{},describe(data.recipe)),h("div",{},visit,compare,remove));
    } catch { tile.append(h("small",{},"この版では開けません"),remove); }
    return tile;
  }
  return {changeSeason,library, welcome, panel, pose, result, hide, openBackup, syncViewAvailability};
}
