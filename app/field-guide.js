// Each field note pairs a sourced observation with a view of the unedited
// specimen. The fitting page keeps donor IDs locally until explicit adoption.
// The two views use the same camera and season, including during page turns.
import {species} from "./species.js";
import {generator, sample, RECIPE_SCHEMA} from "./avatar-data.js";

export const entries = {
  "lepus-arcticus": {
    back:["#9999b3","#ffffff"],
    title:"雪を掘る足、黒い耳先",
    life:"北極圏のツンドラに暮らす。前足にも後ろ足にも長い爪があり、雪を掘ってその下の植物を探す。",
    find:"白い冬毛に、小さな黒い目印。正面から両耳の先を見てみよう。北の地域には夏も白い個体がいる。",
    angle:"front", focus:"黒い耳先", part:"coat", alternate:"northern-summer", extra:"北の夏毛"
  },
  "lepus-timidus": {
    back:["#6b5745","#ffffff"],
    title:"耳先の黒は、衣替えのあとも",
    life:"北方の草原や山地に暮らす。夏は褐色で、冬に白くなる地域が多い。冬も褐色が残る地域もある。",
    find:"夏毛と冬毛を行き来してみよう。背中は大きく変わるのに、耳の先には黒が残る。",
    angle:"side", focus:"横から見比べる", part:"coat", alternate:"early-spring", extra:"春の換毛"
  },
  "netherland-dwarf": {
    title:"短い耳がちょこんと立つ",
    life:"小柄な家兎の品種。品種標準では、しっかりと立つ短い耳と、先端のわずかな丸みが見どころ。",
    find:"額から鼻先までの短いカーブを追ってみよう。丸い頬に囲まれた目が、ぐっと近くに見える。",
    angle:"face", focus:"頬と鼻先", part:"face"
  },
  "french-angora": {
    title:"ふわふわの中から、すっきりした顔",
    life:"長い毛をもつアンゴラの一品種。フレンチでは、胴を包むような長い毛が顔や前足の先には広がらない。",
    find:"正面から鼻先、頬、胸元へ。短い毛から、空気を含んだような長い毛に変わるところを探そう。",
    angle:"front", focus:"顔と胸の境目", part:"coat"
  },
  "pentalagus-furnessi": {
    back:["#33261c","#33261c"],
    title:"森に溶け込む深いこげ茶",
    life:"野生で暮らすのは奄美大島と徳之島だけ。島の森で暮らし、耳も後ろ足も短い。",
    find:"クロウサギの毛は一色かな。横から背中と足先を見比べて、暗い毛の中の茶色を探してみよう。",
    angle:"side", focus:"背中と足先", part:"coat"
  },
  "lepus-americanus": {
    back:["#857a66","#ffffff"],
    title:"足もとに、雪のかんじき",
    life:"北アメリカの森に暮らす。大きな後ろ足には硬い毛が密に生え、雪の上で体重を広い面に分散する。",
    find:"横向きにして、前足のすぐ後ろを見てみよう。お尻の下から続く長い足が、どこまで届いているかな。",
    angle:"side", focus:"後ろ足の長さ", part:"coat", alternate:"early-autumn", extra:"秋の換毛",
    cite:"Lagomorphs pp. 163–164"
  },
  "lepus-brachyurus": {
    back:["#6b5745","#ffffff"],
    title:"同じ日本でも、冬の色はいろいろ",
    life:"本州、四国、九州などにすむ日本固有のノウサギ。海辺の林から山地まで暮らし、冬に白くなる地域と褐色のままの地域がある。",
    find:"耳を光にかざしたような、内側の淡い色に注目。夏毛と冬毛の色は、アトリエで別々に選べるよ。",
    angle:"front", focus:"耳の内側", part:"coat"
  },
  "holland-lop": {
    title:"頬を包む、幅のある耳",
    life:"小柄な垂れ耳の家兎。頭頂にある、左右の耳の付け根をつなぐ盛り上がりは「クラウン」と呼ばれる。",
    find:"頭のてっぺんから目の横を通って、丸い耳先まで。正面から両耳が頬に沿う様子をたどろう。",
    angle:"front", focus:"耳の付け根", part:"ear"
  },
  "ochotona-princeps": {
    back:["#756e63","#6b696d"],
    title:"丸い耳の小さな草集め屋",
    life:"北アメリカの山の岩場に暮らすナキウサギ科の仲間。夏の間に草を運び、冬の食べものにするために積み上げる。",
    find:"頬のすぐ上に、小さく丸い耳。耳の縁に沿った白っぽい毛を、顔を近くで見て探してみよう。",
    angle:"face", focus:"丸い耳の縁", part:"ear",
    cite:"米国国立公園局　Pikas at Rocky", url:"https://www.nps.gov/romo/learn/nature/pikas.htm"
  },
  "dutch": {
    title:"白い襟と、くっきりした境目",
    life:"白地に色の斑が決まった形で入る、小柄な家兎の品種。頬から耳までと、体の後ろ半分に色がのる。",
    find:"横から、肩の後ろの境目をぐるりとたどろう。後ろ足のつま先にも、短い白い靴下がある。",
    angle:"side", focus:"胴の境目", part:"coat"
  },
  "mini-rex": {
    title:"立ち上がる、短いビロードの毛",
    life:"短い毛がびっしりとまっすぐ立つ、小柄な家兎の品種。長い上毛が飛び出さず、手ざわりはビロードにたとえられる。",
    find:"輪郭を見てみよう。ほかのうさぎのような毛先の乱れがなく、体の丸みがそのまま見える。",
    angle:"side", focus:"毛の輪郭", part:"coat"
  },
  "lionhead": {
    title:"顔のまわりに、小さなたてがみ",
    life:"頬、額の上、うなじ、肩、胸の毛が長く伸びる、小柄な家兎の品種。体のほかの部分の毛は短い。",
    find:"正面から、短い毛の顔と長い毛の境目を探そう。耳の間から立つ前髪も見どころ。",
    angle:"front", focus:"たてがみ", part:"coat"
  },
  "oryctolagus-cuniculus": {
    title:"飼いうさぎは、ここから始まった",
    life:"家兎の祖先とされる野生種。乾いた柔らかい土に巣穴を掘り、近くの短い草を食べて暮らす。",
    find:"横から、うなじの赤茶と背中のごま塩模様を見くらべよう。尾は上が暗く、下が白い。",
    angle:"side", focus:"うなじの色", part:"coat"
  }
};

export function specimen(id, coat) {
  return {schema:RECIPE_SCHEMA,generator,bases:[sample(id)],coat,
    earWidthPercent:100,earShape:"tapered",eyeSizePercent:100,muzzleLengthPercent:100,
    cheekWidthPercent:100,dewlapPercent:0,palette:{summer:null,winter:null},
    pattern:{version:1,enabled:false,seed:null}};
}

// Representative dorsal multipliers from the coat zones, before lighting.
// White leaves the base fibre unchanged. Colour transfers do not transplant
// the distribution of pale fur or the animal's seasonal moult.
export function backColours(id) {
  const [summer,winter]=entries[id].back ?? ["#ffffff","#ffffff"];
  return {summer,winter};
}

export function mountGuide({h, pictures, begin, finish, show, view, compose}) {
  let original, donors, trial, comparing, lastPart;
  const parts={ears:"耳",face:"顔つき",summer:"夏毛の色",winter:"冬毛の色",fur:"長さと毛質",zones:"部位の色分布"};
  let index=0, coat="winter", greeting=false;
  const button=(label,onclick,cls="btn small")=>h("button",{type:"button",class:cls,onclick},label);
  const enter=welcome=>{
    if(!panel.hidden)return;
    const current=begin();
    index=species.findIndex(s=>s.id===current.id);
    original=current.original;
    donors={};
    start.textContent="部分を試す";
    trial=original;
    lastPart=null;
    coat=current.coat;
    fitting.hidden=fitActions.hidden=true;
    hint.hidden=notes.hidden=actions.hidden=false;
    panel.hidden=false;
    greeting=welcome;
    page(index);
    if(!welcome)back.focus({preventScroll:true});
  };
  const launch=button("小さな図鑑",()=>enter(false),"guide-open");
  launch.disabled=true;
  const back=button("見本に戻る",()=>leave());
  const count=h("small"), name=h("h3"), latin=h("em"), title=h("strong"), life=h("p"), find=h("p");
  const source=h("a",{target:"_blank",rel:"noopener noreferrer"});
  const strip=species.map((s,i)=>{
    const b=button("",()=>page(i),"guide-thumb");
    b.setAttribute("aria-label",s.name+"のページ");
    b.append(h("img",{src:pictures+s.id+".webp",alt:"",decoding:"async"}));
    return b;
  });
  const focus=button("",()=>view(entries[species[index].id].angle));
  const extra=button("",()=>changeSeason(entries[species[index].id].alternate));
  const seasons=["summer","winter"].map((c,i)=>button(i?"冬毛":"夏毛",()=>changeSeason(c)));
  const use=button("この体格で作る",()=>leave(true),"btn main");
  const hint=h("small",{class:"guide-hint"});
  const start=button("部分を試す",()=>fit(true));
  const actions=h("div",{class:"guide-actions"},start,use);
  const notes=h("div",{class:"guide-notes"},title,life,h("div",{class:"guide-find"},find,h("div",{},focus,...seasons,extra)),source);
  const switches=["元の子","試着中"].map((label,i)=>button(label,()=>{
    comparing=i===0;
    preview();
  },""));
  const rows=Object.entries(parts).map(([key,label])=>{
    const chip=h("span",{class:"guide-mark","aria-hidden":"true"}), donor=h("small");
    const choose=button("",()=>{
      const id=species[index].id;
      if(donors[key]===id)delete donors[key];
      else donors[key]=id;
      lastPart=key;
      if(key==="summer"||key==="winter")coat=key;
      if(key==="zones" && donors.zones)coat="summer";
      trial=compose(original,donors);
      comparing=false;
      preview();
    },"guide-choice");
    choose.append(chip,h("b",{},label),donor);
    const reset=button("戻す",()=>{
      delete donors[key];
      trial=compose(original,donors);
      comparing=false;
      preview();
    });
    reset.setAttribute("aria-label",label+"を元に戻す");
    return {key,chip,donor,choose,reset,row:h("div",{class:"guide-row"},choose,reset)};
  });
  const commit=button("選んだ部分を取り入れる",()=>leave(true),"btn main");
  const coatHint=h("small",{"aria-live":"polite"});
  const fitting=h("div",{class:"guide-fit",hidden:true},
    h("div",{class:"un-segmented",role:"group","aria-label":"同じ角度で見比べる"},...switches),
    h("p",{},"試したい部分を選ぼう。ほかのページからも選べます。"),
    ...rows.map(r=>r.row),
    coatHint);
  const returnPage=button("解説へ",()=>fit(false));
  const fitActions=h("div",{class:"guide-actions",hidden:true},returnPage,commit);
  function fit(enabled){
    hint.hidden=notes.hidden=actions.hidden=enabled;
    fitting.hidden=fitActions.hidden=!enabled;
    comparing=false;
    if(enabled){
      coat=coat==="summer"||coat==="northern-summer"?"summer":"winter";
      preview();
      switches[1].focus({preventScroll:true});
    }else{
      changeSeason(coat,false);
      start.focus({preventScroll:true});
    }
  }
  function preview(render=true){
    const s=species[index], colours=backColours(s.id);
    start.textContent=Object.keys(donors).length?"試着に戻る":"部分を試す";
    for(const {key,chip,donor,choose,reset} of rows){
      const id=donors[key], picked=id===s.id;
      choose.setAttribute("aria-pressed",String(picked));
      choose.setAttribute("aria-label",s.name+"の"+parts[key]+(picked?"を外す":"を試す"));
      donor.textContent=id ? species.find(x=>x.id===id).name : donors.zones && colours[key] ? "色分布に従う" : "元の子";
      chip.style.background=colours[key]??"";
      chip.textContent=colours[key]?"":picked?"✓":"+";
      reset.disabled=!id;
    }
    coatHint.textContent=donors.zones
      ? "背・胸・足などの配色を夏冬とも移します。選んだ単色はその季節だけ優先。自作の模様は残ります。"
      : "色分布は夏冬の単色を見本の配色に置き換えます。自作の模様は残ります。";
    switches.forEach((b,i)=>b.setAttribute("aria-pressed",String(comparing===(i===0))));
    commit.disabled=comparing||!Object.keys(donors).length;
    if(render)show(s,{...(comparing?original:trial),coat},false,comparing?"元の子":"試着中");
  }
  const panel=h("section",{class:"guide",hidden:true,"aria-label":"小さな図鑑","data-un-surface":"moon"},
    h("header",{},h("h2",{},"小さな図鑑"),back),
    h("div",{class:"guide-strip"},...strip),
    h("div",{class:"guide-leaf"},
      h("div",{class:"guide-heading"},button("前の一羽",()=>page(index-1),"guide-prev"),
        h("div",{"aria-live":"polite"},count,name,latin),button("次の一羽",()=>page(index+1),"guide-next")),
      notes,fitting),
    hint,actions,fitActions);
  function page(i){
    index=(i+species.length)%species.length;
    const s=species[index], e=entries[s.id];
    strip.forEach((b,n)=>b.setAttribute("aria-pressed",String(n===index)));
    count.textContent="No. "+String(index+1).padStart(2,"0")+"　"+(s.breed?"家兎の品種":s.id==="ochotona-princeps"?"野生種・ナキウサギ科":"野生種・ウサギ科");
    name.textContent=s.name;
    latin.textContent=s.latin;
    title.textContent=e.title;
    life.textContent=e.life;
    find.textContent=e.find;
    focus.textContent=e.focus;
    seasons.forEach(b=>b.hidden=s.breed);
    extra.hidden=!e.alternate;
    extra.textContent=e.extra??"";
    source.href=e.url??s.url;
    source.textContent="資料　"+(e.cite??s.cite)+" ↗";
    hint.textContent=greeting?"ページをめくって、気になる一羽から始めよう。":"耳・顔・毛質・色分布を、うちの子に試せます。";
    panel.querySelector(".guide-leaf").scrollTop=0;
    if(!fitting.hidden){ preview(false); return; }
    view("whole");
    changeSeason(coat==="summer"?"summer":"winter",false);
  }
  function changeSeason(value,seasonOnly=true){
    coat=value;
    if(!fitting.hidden){preview();return;}
    seasons[0].setAttribute("aria-pressed",String(value==="summer"));
    seasons[1].setAttribute("aria-pressed",String(value==="winter"));
    extra.setAttribute("aria-pressed",String(value===entries[species[index].id].alternate));
    show(species[index],specimen(species[index].id,value),seasonOnly);
  }
  function leave(adopt=false){
    if(panel.hidden)return;
    panel.hidden=true;
    const s=species[index];
    // Keep a newly chosen colour visible in both the editor and candidate portrait.
    // A look at another season alone must never change the saved appearance.
    const design=adopt&&!fitting.hidden?{...trial,coat:donors[coat]||donors.zones?coat:trial.coat}:null;
    const key=donors[lastPart]?lastPart:Object.keys(donors).at(-1);
    finish(adopt?s:null,design?(key==="ears"||key==="face"?"shape":"coat"):entries[s.id].part,design);
    original=trial=donors=null;
    if(!adopt)launch.focus({preventScroll:true});
  }
  panel.addEventListener("keydown",e=>{if(e.key==="Escape"){e.preventDefault();leave()}});
  // `enter(true)` is the front door of a first visit: the same pages, without taking the focus.
  return {launch,panel,enter,leave,changeSeason,refresh:()=>page(index)};
}
