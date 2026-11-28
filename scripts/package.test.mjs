import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const script=path.join(root,'scripts/package.mjs');
mkdirSync(path.join(root,'.cache'),{recursive:true});
const run=(...args)=>spawnSync(process.execPath,[script,...args],{cwd:root,encoding:'utf8'});

test('all default packages include the correct checked-in pngquant resources',()=>{
  for(const [platform,target] of [['windows','x86_64-pc-windows-msvc'],['linux','x86_64-unknown-linux-gnu'],['macos','x86_64-apple-darwin'],['macos','aarch64-apple-darwin']]) {
    const result=run(platform,'--target',target,'--dry-run');
    assert.equal(result.status,0,result.stderr);
    assert.equal(JSON.parse(result.stdout).codecs,path.join(root,'resources/codecs',target));
  }
});
test('explicit codecs must include both license and source records',()=>{
  const directory=mkdtempSync(path.join(root,'.cache','codec-test-'));
  writeFileSync(path.join(directory,'pngquant.exe'),'dry-run fixture only');
  assert.notEqual(run('windows','--codecs',directory,'--dry-run').status,0);
  writeFileSync(path.join(directory,'LICENSE.txt'),'fixture');
  assert.notEqual(run('windows','--codecs',directory,'--dry-run').status,0);
  writeFileSync(path.join(directory,'SOURCE.txt'),'fixture');
  assert.equal(run('windows','--codecs',directory,'--dry-run').status,0);
});
test('non-Windows targets use explicit target resources, not the Windows binary',()=>{
  const directory=mkdtempSync(path.join(root,'.cache','codec-test-'));
  for(const name of ['pngquant','LICENSE.txt','SOURCE.txt']) writeFileSync(path.join(directory,name),'dry-run fixture only');
  for(const [platform,target] of [['linux','x86_64-unknown-linux-gnu'],['macos','aarch64-apple-darwin'],['macos','x86_64-apple-darwin']]) {
    const result=run(platform,'--target',target,'--codecs',directory,'--dry-run');
    assert.equal(result.status,0,result.stderr);
    assert.equal(JSON.parse(result.stdout).target,target);
  }
});
test('missing codec path, invalid targets and arguments fail',()=>{
  assert.notEqual(run('windows','--codecs',path.join(root,'.cache','missing-codec-directory'),'--dry-run').status,0);
  assert.notEqual(run('windows','--target','invalid','--dry-run').status,0);
  assert.notEqual(run('windows','--codecs').status,0);
});

test('post-build resources preserve an existing legal directory and copy license files',()=>{
  const source=readFileSync(script,'utf8');
  const start=source.indexOf('  // The raw desktop executable also needs its adjacent codecs');
  const end=source.indexOf("  const parent=path.join(root,'dist','packages'",start);
  assert.ok(start>=0 && end>start,'post-build resource copy section must exist');
  const copyResources=source.slice(start,end);
  for(const existing of [false,true]) {
    const fixture=mkdtempSync(path.join(root,'.cache','legal-test-'));
    const release=path.join(fixture,'release'), codecs=path.join(fixture,'codecs');
    mkdirSync(release);
    mkdirSync(codecs);
    writeFileSync(path.join(codecs,'pngquant'),'fixture codec');
    for(const name of ['LICENSE','NOTICE.txt']) writeFileSync(path.join(fixture,name),`fixture ${name}`);
    if(existing) {
      mkdirSync(path.join(release,'legal'));
      writeFileSync(path.join(release,'legal','keep.txt'),'preserve');
    }
    const context={path,root:fixture,release,codecs,mkdirSync,copyFileSync,cpSync};
    runInNewContext(copyResources,context);
    runInNewContext(copyResources,context);
    for(const name of ['LICENSE','NOTICE.txt']) assert.deepEqual(readFileSync(path.join(release,'legal',name)),readFileSync(path.join(fixture,name)));
    assert.equal(readFileSync(path.join(release,'codecs','pngquant'),'utf8'),'fixture codec');
    if(existing) assert.equal(readFileSync(path.join(release,'legal','keep.txt'),'utf8'),'preserve');
  }
});
