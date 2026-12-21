// Build a fresh static site. Bind both cold-start caches to this exact generator.
import {spawnSync} from 'node:child_process';
import {usageTerms,englishTerms,termsVersion} from "./avatar-terms.js";
import {writeFileSync,readFileSync, mkdirSync, copyFileSync} from 'node:fs';
import {homedir} from 'node:os';
import {dirname} from 'node:path';
import {createHash} from 'node:crypto';
import {species} from './species.js';

function run(command,args,env=process.env){
  const result=spawnSync(command,args,{stdio:'inherit',env});
  if(result.error) throw result.error;
  if(result.status!==0) throw Error(command+' failed');
}
const paths=[homedir(),process.cwd()];
const flags=paths.map(p=>'--remap-path-prefix='+p+'=/build');
run('wasm-pack',['build','app','--release','--target','web','--','--locked'],
    {...process.env,CARGO_ENCODED_RUSTFLAGS:flags.join('\x1f')});
run(process.execPath,['app/bake-first.mjs']);
const info=JSON.parse(readFileSync('app/pkg/first.json'));
for(const [file,expected] of [['usagi_study_bg.wasm',info.generator],['first.bin',info.digest],['surface.bin',info.surface.digest]]){
  const bytes=readFileSync('app/pkg/'+file);
  if(createHash('sha256').update(bytes).digest('hex')!==expected) throw Error('Stale '+file);
  if(paths.some(p=>bytes.includes(p))) throw Error('Local path in '+file);
}
const files=[
  'album.js english.js language.js atelier.js avatar-data.js avatar-file.js avatar-random.js avatar-terms.js color-name.js export-client.js export-worker.js field-guide.js first.js recipe.js render-client.js render-worker.js restore.js skin-worker.js site-links.js sniff-motion.js species.js surface-preview.js theme.js transfer.js unity-coat.js unity-compression.js warm.js'.split(' '),
  ['index.html','atelier.css','transfer.css','theme.css','unuit-theme.css','atelier-icon.svg','marking-guide.svg','unity-coat.wgsl','examples/trio.usagi.json'],
  species.map(s=>'samples/'+s.id+'.jpg'),
  ['pkg/usagi_study.js','pkg/usagi_study_bg.wasm','pkg/first.json','pkg/first.bin','pkg/surface.bin']
].flat();
mkdirSync('dist');
writeFileSync('dist/usagi-terms-'+termsVersion+'.txt',usageTerms,{flag:'wx'});
writeFileSync('dist/usagi-terms-'+termsVersion+'-en.txt',englishTerms,{flag:'wx'});
for(const file of files){
  mkdirSync(dirname('dist/'+file),{recursive:true});
  copyFileSync('app/'+file,'dist/'+file);
}
