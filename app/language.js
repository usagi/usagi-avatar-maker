// A reversible display layer shared by the editor, gallery and transfer sheet.
// Keep source labels on the original text nodes, so a language switch never
// reruns the recipe, recreates controls or interrupts a gesture or worker.
import {english} from "./english.js";
import {usageTerms,englishTerms,termsVersion} from "./avatar-terms.js";
import {formatMessage} from "./messages.js";

const word = s => Object.hasOwn(english,s) ? english[s] : s;
const catalog = Object.keys(english).filter(s=>s.length>1 && !s.startsWith("の")).sort((a,b)=>b.length-a.length);
const tokens = new RegExp(catalog.map(s=>s.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|"),"gu");
const plain = s=>s.replace(tokens,word);
// Only the stand-ins for a missing name are translated; "  #…" is the album's id for one rabbit.
const names = s=>s.replace(/^(名前のない一羽|この子)(?=$|  #)/u,word);

export function translate(s) {
  if(Object.hasOwn(english,s))return english[s];
  if(!/[ぁ-龠]/u.test(s))return s;
  let m;
  if((m=s.match(/^(No\. \d+)　(.+)$/u)))return m[1]+' · '+word(m[2]);
  if((m=s.match(/^資料　(.+) ↗$/u)))return 'Source · '+word(m[1])+' ↗';
  if((m=s.match(/^動画を作っています… (\d+)%$/u)))return 'Making the video… '+m[1]+'%';
  if((m=s.match(/^動画を保存しました（([\d.]+) 秒・(\d+ × \d+)）$/u)))return 'Video saved ('+m[1]+' s, '+m[2]+')';
  if((m=s.match(/^動画を保存できませんでした。(.*)$/u)))return 'Cannot save video. '+word(m[1]);
  if((m=s.match(/^約 (\d+) MB のファイルができます。$/u)))return 'File size: about '+m[1]+' MB.';
  if((m=s.match(/^リンクをコピーしました（(\d+) ?文字）。$/u)))return 'Link copied ('+m[1]+' characters).';
  if((m=s.match(/^次にすること（(.+)）$/u)))return 'Next steps ('+word(m[1])+')';
  if((m=s.match(/^(.*)の設計図と利用条件が入っています。受け取った人は、このファイルから.*をメーカーに迎えられます。$/u)))return 'Includes the design and terms. The recipient can open '+names(m[1])+' in the maker.';
  if((m=s.match(/^(.*)を開いています…$/u)))return 'Opening '+(m[1]==='共有リンク'?'shared link':m[1])+'…';
  if((m=s.match(/^(.*) からは迎えられません$/u)))return 'Cannot import '+(m[1]==='共有リンク'?'shared link':m[1]);
  if((m=s.match(/^(.*)の割合(.*)$/u)))return word(m[1])+' share'+m[2];
  if((m=s.match(/^(.*)を選びました。$/u)))return word(m[1])+' selected.';
  if((m=s.match(/^(.*)を取り入れました。$/u)))return word(m[1])+' applied.';
  if((m=s.match(/^候補 (\d+) の撮影時の姿$/u)))return 'Photo of look '+m[1];
  if((m=s.match(/^候補 (\d+) から取り入れる部分$/u)))return 'Traits from look '+m[1];
  if((m=s.match(/^(.*) · (元の毛色)$/u)))return word(m[1])+' · '+word(m[2]);
  if((m=s.match(/^(.*)の見本$/u)))return word(m[1])+' sample';
  if((m=s.match(/^([白黒左右前後])(\d+%)$/u)))return word(m[1])+' '+m[2];
  if((m=s.match(/^斑 (\d+)(?: ([白黒]))?$/u)))return 'Spot '+m[1]+(m[2]?' '+word(m[2]):'');
  if((m=s.match(/^(.*) · ([白黒])(\d+%)$/u)))return word(m[1])+' · '+word(m[2])+' '+m[3];
  if((m=s.match(/^(.*)をほかの色に$/u)))return 'Custom '+word(m[1]).toLowerCase();
  if((m=s.match(/^([AB]) は候補 (\d+)。もう一羽を選んでください。$/u)))return m[1]+': look '+m[2]+'. Choose another rabbit.';
  if((m=s.match(/^(.*)を生成中…$/u)))return 'Creating '+word(m[1])+'…';
  if((m=s.match(/^第(.+)版は未収録 ／ 現行の条件を読む$/u)))return 'Version '+m[1]+' unavailable / Read current terms';
  // Capture user-provided parameters as a whole. Never translate inside them.
  if((m=s.match(/^「(.*)」をプレビュー中です。今の子はまだ入れ替わりません。$/u)))return 'Previewing “'+names(m[1])+'”. Your current rabbit is unchanged.';
  if((m=s.match(/^ようこそ、(.*)。アルバムに最初の一枚を残しました。$/u)))return 'Welcome, '+names(m[1])+'! Your first photo is in the album.';
  if((m=s.match(/^(.*)と入れ替わります。迎えた後も「一つ戻す」で、.*に戻せます。$/u)))return 'This replaces '+names(m[1])+'. Use Undo to bring them back.';
  if((m=s.match(/^(迎える子　／　)?作者　(.*)$/u)))return (m[1]?'Incoming · ':'')+'By '+(m[2]==='未記入'?'unknown creator':m[2]);
  if((m=s.match(/^(.*)を迎える$/u)))return 'Adopt '+names(m[1]);
  if((m=s.match(/^(.*)の写真を開く$/u)))return 'Open photo of '+names(m[1]);
  if((m=s.match(/^(.*)の設計図$/u)))return 'Design for '+names(m[1]);
  if((m=s.match(/^(.*)の記念撮影$/u)))return 'Portrait of '+names(m[1]);
  if((m=s.match(/^(.*)を、ほかのアプリで使えるファイルにします。$/u)))return 'Export '+names(m[1])+' for another app.';
  if((m=s.match(/^(.*)(のしぐさを選んで、好きな瞬間で止めてみよう。|に会いに来ました。「一つ戻す」で前の子に戻れます。|をアルバムに残しました。|の歩み|の撮影時の姿|を保存しました。|のダウンロードを開始しました。|　から見つかりました。)$/u)))return names(m[1])+word(m[2].trim());
  if((m=s.match(/^追加先　(.*)　改名しても同じ子に残ります。$/u)))return 'Adding to '+names(m[1])+'. Photos stay together after renaming.';
  if((m=s.match(/^(.*)・(\d+)枚$/u)))return names(m[1])+' · '+m[2]+(m[2]==='1'?' photo':' photos');
  if((m=s.match(/^A　(.*)　もう一枚を選ぼう$/u)))return 'A · '+names(m[1])+' · Choose one more';
  if((m=s.match(/^(.*)を([AB])から$/u)))return word(m[1])+' from '+m[2];
  if((m=s.match(/^(.*)を(.*)に$/u)))return word(m[1])+': '+word(m[2]);
  if((m=s.match(/^([^の]+)の(.*)(を外す|を試す)$/u)))return (m[3]==='を外す'?'Remove ':'Try ')+word(m[1])+' · '+word(m[2]);
  if((m=s.match(/^(.*)を元に戻す$/u)))return 'Reset '+word(m[1]);
  if((m=s.match(/^(.*)のページ$/u)))return word(m[1])+' page';
  if((m=s.match(/^([ABC]) を採用して(編集|アルバムへ)$/u)))return (m[2]==='編集'?'Edit ':'Add to album: ')+m[1];
  if((m=s.match(/^このうさぎの利用条件　第(.+)版$/u)))return 'Avatar terms v'+m[1];
  if((m=s.match(/^この子の利用条件を読む（第(.+)版）$/u)))return 'Read terms (v'+m[1]+')';
  if((m=s.match(/^(.*)だけ変えました。ほかの調整はそのままです。$/u)))return word(m[1])+' changed. Other settings kept.';
  if((m=s.match(/^(.*)だけ$/u)))return 'Shuffle '+word(m[1]);
  if((m=s.match(/^([左右])(.*)$/u))&&Object.hasOwn(english,m[2]))return word(m[1])+' '+word(m[2]).toLowerCase();
  if((m=s.match(/^(.*)と(今|最新)を見比べる$/u)))return word(m[1])+' vs. '+(m[2]==='今'?'now':'latest');
  if((m=s.match(/^(春|秋)の換毛の(始まり|途中|終わり)$/u)))return word(m[2])+' '+word(m[1]).toLowerCase()+' molt';
  return s.split(/([・、　／])/u).map(x=>Object.hasOwn(english,x)?word(x):plain(x)).join('')
    .replaceAll('　',' ').replaceAll('、',', ').replaceAll('／',' / ').replaceAll('（',' (').replaceAll('）',')')
    .replace(/(\d) 秒/g,'$1 s').replace(/(\d) 枚/g,'$1 photos').replace(/斑(\d)/g,'Spot $1').replaceAll('。','. ');
}

export function mountLanguage(officialPage) {
  const root=document.documentElement, picker=document.querySelector('#language');
  const key='uam.language.v1';
  const labels=new WeakMap(),attrs=['title','aria-label','placeholder','alt','aria-valuetext'];
  const observedAttrs=[...attrs,'data-i18n-key','data-i18n-args'];
  const skip='script,style,textarea,[translate=no],#viewTools,#recipe';
  let en=false;
  const dates=new Map();
  function renderKeyed(el){
    const key=el.getAttribute('data-i18n-key');
    if(!key)return;
    let args={};
    const raw=el.getAttribute('data-i18n-args');
    if(raw){
      try{args=JSON.parse(raw);}catch{args={};}
    }
    const next=formatMessage(en?'en':'ja',key,args);
    if(el.textContent!==next)el.textContent=next;
  }
  function dateText(node){
    const style=node.dataset.date;
    const key=root.lang+style;
    const options=style==='clock'?{dateStyle:'short',timeStyle:'short'}:{dateStyle:style};
    if(!dates.has(key))dates.set(key,new Intl.DateTimeFormat(en?'en-US':'ja-JP',options));
    return dates.get(key).format(new Date(node.dateTime));
  }
  function label(node,attr,source){
    if(source==null || (attr==='aria-label' && node.hasAttribute('data-rabbit-name')))return;
    const saved=labels.get(node);
    if(!saved && (!en || !/[ぁ-龠]/u.test(source)))return;
    const original=saved?.[attr]?.shown===source?saved[attr].original:source;
    const next=en?translate(original):original;
    if(source===next)return;
    const record=saved??{};
    record[attr]={original,shown:next};
    labels.set(node,record);
    if(attr)node.setAttribute(attr,next);
    else node.data=next;
  }
  function visit(node){
    if(node.nodeType===3){
      if(!node.parentElement?.closest(skip)&&!node.parentElement?.closest('[data-i18n-key]'))label(node,'',node.data);
    }else if(node.nodeType===1&&!node.closest(skip)){
      if(node.hasAttribute('data-i18n-key')){
        for(const attr of attrs)if(node.hasAttribute(attr))label(node,attr,node.getAttribute(attr));
        renderKeyed(node);
        return;
      }
      if(node.matches('time[data-date]')){
        node.textContent=dateText(node);
        return;
      }
      for(const attr of attrs)if(node.hasAttribute(attr))label(node,attr,node.getAttribute(attr));
      for(const child of node.childNodes)visit(child);
    }
  }
  const observer=new MutationObserver(records=>{
    for(const r of records){
      if(r.type==='attributes'){
        if(r.target.closest(skip))continue;
        if(r.attributeName==='data-i18n-key'||r.attributeName==='data-i18n-args')renderKeyed(r.target);
        else label(r.target,r.attributeName,r.target.getAttribute(r.attributeName));
      }else if(r.type==='characterData')visit(r.target);
      else for(const child of r.addedNodes)visit(child);
    }
  });
  function apply(){
    en=picker.value==='en';
    root.lang=picker.value;
    document.title=en?english["うさぎアバターメーカー · USAGI.NETWORK"]:"うさぎアバターメーカー · USAGI.NETWORK";
    if(officialPage){
      const links=document.querySelector('#officialLinks');
      const base=officialPage+(en?'en/':'');
      links.children[0].href=base+'terms/';
      links.children[1].href=base+'#premium';
      links.hidden=false;
      document.querySelector('footer.band a').href=base;
    }
    observer.disconnect();
    visit(document.body);
    const text=document.querySelector('#termsText');
    const body=en?englishTerms+'\n—— 日本語正文 / Japanese original ——\n\n'+usageTerms:usageTerms;
    document.querySelector('#termsBody pre').textContent=body;
    text.href='data:text/plain;charset=utf-8,'+encodeURIComponent(body);
    text.download='usagi-terms-'+termsVersion+(en?'-en':'')+'.txt';
    observer.observe(document.body,{subtree:true,childList:true,characterData:true,attributes:true,attributeFilter:observedAttrs});
  }
  picker.value=root.lang;
  picker.onchange=()=>{
    try{localStorage.setItem(key,picker.value)}catch{ /* Session only. */ }
    apply();
  };
  apply();
}
