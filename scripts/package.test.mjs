import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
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
