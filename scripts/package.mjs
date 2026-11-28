import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { constants, accessSync, chmodSync, copyFileSync, cpSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { buildEnv, desktop, root } from './build-env.mjs';

const targets = {
  windows: { host:'win32', triples:['x86_64-pc-windows-msvc'], bundles:['nsis'], extensions:['.exe'], archive:'.zip' },
  linux: { host:'linux', triples:['x86_64-unknown-linux-gnu'], bundles:['appimage','deb'], extensions:['.AppImage','.deb'], archive:'.tar.gz' },
  macos: { host:'darwin', triples:['aarch64-apple-darwin','x86_64-apple-darwin'], bundles:['dmg'], extensions:['.dmg'], archive:'.tar.gz' },
};
function run(command, args, env, cwd=root) {
  console.log(`> ${command} ${args.join(' ')}`);
  const result = spawnSync(command, args, { cwd, env, stdio:'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`${command} failed (${result.status ?? result.signal})`);
}
function files(directory, rejectLinks=false) {
  return readdirSync(directory, {withFileTypes:true}).flatMap(entry => {
    const full = path.join(directory,entry.name);
    if(entry.isSymbolicLink()) {
      if(rejectLinks) throw new Error(`Symlink not allowed in package input: ${full}`);
      return [];
    }
    return entry.isDirectory() ? files(full,rejectLinks) : [full];
  });
}
function main() {
  const args=process.argv.slice(2), platform=args.shift();
  if(platform==='--help' || !platform) {
    console.log('Usage: node scripts/package.mjs <windows|linux|macos> [--target <triple>] [--codecs <directory>] [--dry-run]\nNative host only. Output: dist/packages/<version>/<target>/<unique-run>/\npngquant is required. Default codecs: resources/codecs/<target>/. Must contain pngquant[.exe], LICENSE.txt and SOURCE.txt.\nInstall frontend dependencies with npm ci first. No signing or publication is configured by this script.');
    return;
  }
  const config=targets[platform];
  if(!config) throw new Error(`Unknown platform: ${platform}`);
  let target, codecs, dry=false;
  while(args.length) {
    const option=args.shift();
    if(option==='--dry-run') dry=true;
    else if(option==='--target' || option==='--codecs') {
      const value=args.shift();
      if(!value || value.startsWith('--')) throw new Error(`Missing value for ${option}`);
      if(option==='--target') target=value; else codecs=path.resolve(value);
    } else throw new Error(`Unknown argument: ${option}`);
  }
  target ||= platform==='macos' && process.arch==='arm64' ? config.triples[0] : config.triples.at(-1);
  if(!config.triples.includes(target)) throw new Error(`Unsupported ${platform} target: ${target}`);
  if(!dry && process.platform!==config.host) throw new Error(`Build ${platform} packages on ${config.host}, not ${process.platform}`);
  const bundledCodecs=!codecs;
  codecs ||= path.join(root,'resources','codecs',target);
  if(!existsSync(codecs)) throw new Error(`Missing pngquant resources for ${target}: ${codecs}. Supply --codecs with the target binary, LICENSE.txt and SOURCE.txt.`);
  const codecFiles={};
  if(codecs) {
    if(lstatSync(codecs).isSymbolicLink()) throw new Error('Codecs directory must not be a symlink');
    const binary=platform==='windows'?'pngquant.exe':'pngquant';
    for(const required of [binary,'LICENSE.txt','SOURCE.txt']) {
      const full=path.join(codecs,required);
      if(!existsSync(full) || !lstatSync(full).isFile() || lstatSync(full).isSymbolicLink()) throw new Error(`Missing regular file: ${full}`);
    }
    // A Windows checkout cannot preserve Unix executable bits; restore our bundled tool only.
    if(!dry && bundledCodecs && platform!=='windows') chmodSync(path.join(codecs,binary),0o755);
    if(!dry && platform!=='windows') accessSync(path.join(codecs,binary),constants.X_OK);
    if(!dry) {
      const probe=spawnSync(path.join(codecs,binary),['--version'],{encoding:'utf8',timeout:10000});
      if(probe.error || probe.status!==0) throw new Error(`Cannot execute target pngquant: ${probe.error?.message || probe.stderr || probe.status}`);
      console.log(`Bundling pngquant: ${probe.stdout.trim()}`);
    }
    for(const full of files(codecs,true)) codecFiles[full]=`codecs/${path.relative(codecs,full).split(path.sep).join('/')}`;
  }
  for(const name of ['LICENSE','NOTICE.txt']) codecFiles[path.join(root,name)]=`legal/${name}`;
  const version=JSON.parse(readFileSync(path.join(desktop,'src-tauri/tauri.conf.json'),'utf8')).version;
  console.log(JSON.stringify({platform,target,version,bundles:config.bundles,codecs:codecs??null,output:`dist/packages/${version}/${target}/<unique-run>`},null,2));
  if(dry) return;
  const env=buildEnv();
  // Never mix previous target outputs or package a stale installer.
  // Keep native CMake/MSBuild scratch paths below Windows' legacy path limit.
  const buildBase=path.join(root,'.cache','p');
  mkdirSync(buildBase,{recursive:true});
  const work=mkdtempSync(path.join(buildBase,'b'));
  env.CARGO_TARGET_DIR=work;
  const rustc=spawnSync('rustc',['-vV'],{cwd:root,env,encoding:'utf8'});
  if(rustc.status!==0) throw new Error(rustc.stderr || 'rustc -vV failed');
  const host=rustc.stdout.match(/^host: (.+)$/m)?.[1].trim();
  const targetArgs=host===target?[]:['--target',target];
  const overlay=path.join(work,'tauri.package.json');
  writeFileSync(overlay,JSON.stringify({bundle:{active:true,useLocalToolsDir:true,targets:config.bundles,resources:codecFiles,icon:['icons/icon.png','icons/icon.ico','icons/icon.icns']}}));
  run('cargo',['build','--locked','--release','-p','imgconv-cli',...targetArgs],env);
  run(process.execPath,[path.join(root,'scripts/tauri.mjs'),'build','--ci','--no-sign',...targetArgs,'--bundles',...config.bundles,'--config',overlay,'--','--locked'],env);
  const release=path.join(env.CARGO_TARGET_DIR,...(host===target?[]:[target]),'release');
  // The raw desktop executable also needs its adjacent codecs, not only the installer.
  cpSync(codecs,path.join(release,'codecs'),{recursive:true});
  mkdirSync(path.join(release,'legal'),{recursive:true});
  for(const name of ['LICENSE','NOTICE.txt']) copyFileSync(path.join(root,name),path.join(release,'legal',name));
  const parent=path.join(root,'dist','packages',version,target);
  mkdirSync(parent,{recursive:true});
  const out=mkdtempSync(path.join(parent,'build-'));
  const cliName=`imfotrac-cli-${version}-${target}`, stage=path.join(out,cliName);
  mkdirSync(stage);
  copyFileSync(path.join(release,platform==='windows'?'imfotrac.exe':'imfotrac'),path.join(stage,platform==='windows'?'imfotrac.exe':'imfotrac'));
  copyFileSync(path.join(root,'README.md'),path.join(stage,'README.md'));
  for(const name of ['LICENSE','NOTICE.txt']) copyFileSync(path.join(root,name),path.join(stage,name));
  if(codecs) cpSync(codecs,path.join(stage,'codecs'),{recursive:true});
  const metadata=spawnSync('cargo',['metadata','--locked','--format-version','1'],{cwd:root,env,encoding:'utf8',maxBuffer:32*1024*1024});
  if(metadata.status!==0) throw new Error(metadata.stderr || 'cargo metadata failed');
  const dependencies=JSON.parse(metadata.stdout).packages.map(({name,version,license,source})=>({name,version,license,source}));
  writeFileSync(path.join(stage,'DEPENDENCIES.json'),JSON.stringify(dependencies,null,2));
  writeFileSync(path.join(stage,'DISTRIBUTION-NOTICE.txt'),'Imfotrac is licensed under GPL-3.0-or-later; see LICENSE and NOTICE.txt. Development package, not a compliance-approved release. DEPENDENCIES.json is an inventory, not a complete SBOM or license bundle. pngquant retains its original license and source records in codecs/. Review all third-party notices and fulfill applicable corresponding-source obligations before distribution.\n');
  if(platform==='windows') {
    const quote=value=>`'${value.replaceAll("'","''")}'`;
    run('powershell.exe',['-NoLogo','-NoProfile','-NonInteractive','-Command',`$ErrorActionPreference='Stop'; Compress-Archive -LiteralPath ${quote(stage)} -DestinationPath ${quote(path.join(out,cliName+config.archive))}`],env);
  } else run('tar',['-czf',path.join(out,cliName+config.archive),'-C',out,cliName],env);
  const installers=files(path.join(release,'bundle')).filter(file=>config.extensions.some(ext=>file.endsWith(ext)));
  for(const ext of config.extensions) if(!installers.some(file=>file.endsWith(ext))) throw new Error(`No ${ext} installer produced`);
  for(const installer of installers) copyFileSync(installer,path.join(out,path.basename(installer)));
  copyFileSync(path.join(stage,'DEPENDENCIES.json'),path.join(out,'DEPENDENCIES.json'));
  copyFileSync(path.join(stage,'DISTRIBUTION-NOTICE.txt'),path.join(out,'DISTRIBUTION-NOTICE.txt'));
  const hashes=readdirSync(out).filter(name=>lstatSync(path.join(out,name)).isFile()).map(name=>`${createHash('sha256').update(readFileSync(path.join(out,name))).digest('hex')}  ${name}`);
  writeFileSync(path.join(out,'SHA256SUMS.txt'),hashes.join('\n')+'\n');
  console.log(`Packages: ${out}`);
}
try { main(); } catch(error) { console.error(error.message); process.exitCode=1; }
