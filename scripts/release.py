"""Validate tag versions and stage checked native package assets for GitHub Release."""
import argparse
import hashlib
import json
import pathlib
import re
import shutil
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
TARGETS = {
    'x86_64-pc-windows-msvc': ('.exe', '.zip'),
    'x86_64-unknown-linux-gnu': ('.AppImage', '.deb', '.tar.gz'),
    'x86_64-apple-darwin': ('.dmg', '.tar.gz'),
    'aarch64-apple-darwin': ('.dmg', '.tar.gz'),
}
# Build metadata is excluded because platform package managers do not preserve it consistently.
VERSION = re.compile(r'(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?')


def validate_version(root, tag):
    version = tag.removeprefix('v')
    match = VERSION.fullmatch(version)
    if not tag.startswith('v') or not match:
        raise ValueError('Tag must be vMAJOR.MINOR.PATCH with an optional SemVer prerelease')
    if match[4] and any(part.isdigit() and len(part) > 1 and part.startswith('0') for part in match[4].split('.')):
        raise ValueError('Numeric prerelease identifiers must not have leading zeroes')
    cargo = tomllib.loads((root / 'Cargo.toml').read_text(encoding='utf-8'))
    desktop = root / 'apps/desktop'
    tauri = json.loads((desktop / 'src-tauri/tauri.conf.json').read_text(encoding='utf-8'))
    npm = json.loads((desktop / 'package.json').read_text(encoding='utf-8'))
    lock = json.loads((desktop / 'package-lock.json').read_text(encoding='utf-8'))
    versions = [cargo['workspace']['package']['version'], tauri['version'], npm['version'], lock['version'], lock['packages']['']['version']]
    if any(value != version for value in versions):
        raise ValueError(f'Tag {tag} does not match Cargo/Tauri/npm/lock versions: {versions}')
    return version


def collect(root, version, target):
    validate_version(root, 'v' + version)
    extensions = TARGETS[target]
    parent = root / 'dist/packages' / version / target
    builds = sorted(parent.glob('build-*'))
    if len(builds) != 1 or not builds[0].is_dir() or builds[0].is_symlink():
        raise ValueError(f'Expected exactly one fresh package directory under {parent}')
    package = builds[0]
    records = {}
    for line in (package / 'SHA256SUMS.txt').read_text(encoding='utf-8').splitlines():
        digest, name = line.split('  ', 1)
        if not re.fullmatch(r'[0-9a-f]{64}', digest) or '/' in name or '\\' in name or name in ('', '.', '..') or name in records:
            raise ValueError('Invalid or duplicate checksum entry')
        source = package / name
        if source.is_symlink() or not source.is_file() or hashlib.sha256(source.read_bytes()).hexdigest() != digest:
            raise ValueError(f'Package checksum mismatch: {name}')
        records[name] = digest
    actual = {file.name for file in package.iterdir() if file.is_file() and file.name != 'SHA256SUMS.txt'}
    if actual != set(records):
        raise ValueError('Package file set does not match its checksums')
    for extension in extensions:
        matches = [name for name in records if name.endswith(extension)]
        if len(matches) != 1:
            raise ValueError(f'Expected exactly one {extension} asset')
    archive = f'imfotrac-cli-{version}-{target}' + extensions[-1]
    if archive not in records:
        raise ValueError('Missing target CLI archive')
    for required in ['DEPENDENCIES.json', 'DISTRIBUTION-NOTICE.txt']:
        if required not in records:
            raise ValueError(f'Missing {required}')
    if len(records) != len(extensions) + 2:
        raise ValueError('Unexpected package files')
    out = root / 'dist/release-assets'
    if out.exists():
        raise ValueError(f'Refusing to overwrite existing staging directory: {out}')
    out.mkdir(parents=True)
    staged = []
    for name, digest in records.items():
        destination = name
        if name in ['DEPENDENCIES.json', 'DISTRIBUTION-NOTICE.txt']:
            item = pathlib.Path(name)
            destination = f'{item.stem}-{target}{item.suffix}'
        shutil.copyfile(package / name, out / destination)
        staged.append(f'{digest}  {destination}')
    # Linux sha256sum treats a CR from Windows CRLF as part of the asset filename.
    (out / f'SHA256SUMS-{target}.txt').write_text('\n'.join(staged) + '\n', encoding='utf-8', newline='\n')
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    version = commands.add_parser('version')
    version.add_argument('tag')
    stage = commands.add_parser('collect')
    stage.add_argument('--version', required=True)
    stage.add_argument('--target', choices=TARGETS, required=True)
    args = parser.parse_args()
    if args.command == 'version':
        print('version=' + validate_version(ROOT, args.tag))
    else:
        print(collect(ROOT, args.version, args.target))


if __name__ == '__main__':
    main()
