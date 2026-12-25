// Check language coverage independently of the renderer or browser storage.
import {test} from 'node:test';
import assert from 'node:assert/strict';
import {translate} from './language.js';
import {english} from './english.js';
import {species} from './species.js';
import {entries} from './field-guide.js';
import {termsVersion,usageTerms,englishTerms} from './avatar-terms.js';
import {KINDS} from './transfer.js';

test('every sample and field note has an English rendering',()=>{
  for(const s of species){
    const entry=entries[s.id];
    for(const label of [s.name,s.cite,entry.title,entry.life,entry.find,entry.focus,entry.extra,entry.cite]){
      if(label)assert.doesNotMatch(translate(label),/[ぁ-龠]/u);
    }
    for(const trait of ['夏毛の色','部位の色分布','顔つき','耳']){
      assert.equal(translate(s.name+'の'+trait+'を試す'),'Try '+english[s.name]+' · '+english[trait]);
    }
  }
});

test('identity parameters retain their spelling even when they match buttons',()=>{
  for(const name of ['白','冬毛','アトリエ','春の換毛','杏 · 冬毛 🐰']){
    assert.equal(translate(name+'を迎える'),'Adopt '+name);
    assert.equal(translate(name+'の記念撮影'),'Portrait of '+name);
    assert.equal(translate('ようこそ、'+name+'。アルバムに最初の一枚を残しました。'),'Welcome, '+name+'! Your first photo is in the album.');
  }
});

test('both readers describe the same edition and identify the controlling text',()=>{
  assert(usageTerms.includes('第'+termsVersion+'版'));
  assert(englishTerms.includes('Version '+termsVersion));
  assert(englishTerms.includes('Japanese original prevails'));
});

test('all export kind labels and Unity/VRChat steps translate cleanly to English',()=>{
  for(const kind of KINDS){
    for(const text of [kind.title,kind.detail,kind.place,...kind.chips,kind.format,...kind.next]){
      assert.doesNotMatch(translate(text),/[ぁ-龠]/u,`Untranslated Japanese in: ${text}`);
    }
  }
  assert.equal(translate('白.usagi.json のダウンロードを開始しました。'),'白.usagi.json download started.');
  assert.equal(translate('MB　のダウンロードを開始しました。'),' MB download started.');
  for(const msg of [
    '書き出し中に内容が変わったため、古いファイルの保存を中止しました。もう一度書き出してください。',
    '書き出し中に内容が変わったため、古いファイルの書き出しを中止しました。もう一度書き出してください。',
    '連絡先もこのファイルに含まれています。',
  ]){
    assert.doesNotMatch(translate(msg),/[ぁ-龠]/u,`Untranslated Japanese in: ${msg}`);
  }
});
