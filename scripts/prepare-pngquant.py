"""Restore pinned official Linux/macOS pngquant resources without installing system tools."""
import argparse
import hashlib
import io
import json
import pathlib
import struct
import tarfile
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
PACKAGES = {
    'x86_64-unknown-linux-gnu': {
        'url': 'https://pngquant.org/pngquant-linux.tar.bz2',
        'sha256': '25d09032f48760d34397155f3267ffadfbbbaeb2b8b39496022fc2ef1d82529e',
        'version': '3.0.3',
    },
    'x86_64-apple-darwin': {
        'url': 'https://pngquant.org/pngquant.tar.bz2',
        'sha256': '68c32e4988d3f99f79f0642a94900756b7a2a463166067c5862826ced1e0ce1e',
        'version': '3.0.3',
    },
    'aarch64-apple-darwin': {
        'url': 'https://pngquant.org/pngquant.tar.bz2',
        'sha256': '68c32e4988d3f99f79f0642a94900756b7a2a463166067c5862826ced1e0ce1e',
        'version': '3.0.3',
    },
}


def validate_binary(data, target):
    if target.endswith('linux-gnu'):
        if len(data) < 64 or data[:6] != b'\x7fELF\x02\x01' or struct.unpack_from('<H', data, 18)[0] != 62:
            raise ValueError('Expected Linux x86_64 ELF')
    else:
        if len(data) < 8 or data[:4] != b'\xca\xfe\xba\xbe':
            raise ValueError('Expected macOS universal Mach-O')
        count = struct.unpack_from('>I', data, 4)[0]
        if count > 16 or len(data) < 8 + count * 20:
            raise ValueError('Invalid Mach-O architecture table')
        arches = set()
        for i in range(count):
            cpu, _, offset, size, _ = struct.unpack_from('>IIIII', data, 8 + i * 20)
            if offset + size > len(data):
                raise ValueError('Invalid Mach-O slice')
            arches.add(cpu)
        required = 0x100000c if target.startswith('aarch64') else 0x1000007
        if required not in arches:
            raise ValueError('Missing requested macOS architecture')


def contents(archive, target):
    package = PACKAGES[target]
    digest = hashlib.sha256(archive).hexdigest()
    if digest != package['sha256']:
        raise ValueError(f'Archive SHA-256 mismatch: {digest}; upstream URL may have changed. Review before updating pins.')
    with tarfile.open(fileobj=io.BytesIO(archive), mode='r:bz2') as source:
        result = {}
        for name, output in [('pngquant', 'pngquant'), ('COPYRIGHT', 'LICENSE.txt'), ('README.md', 'pngquant-README.txt')]:
            member = source.getmember(name)
            if not member.isfile() or member.size > 8 * 1024 * 1024:
                raise ValueError(f'Not a bounded regular archive member: {name}')
            result[output] = source.extractfile(member).read()
    validate_binary(result['pngquant'], target)
    if b'GNU GENERAL PUBLIC LICENSE' not in result['LICENSE.txt'] or b'Version 3, 29 June 2007' not in result['LICENSE.txt']:
        raise ValueError('Missing original GPLv3 license text')
    result['SOURCE.txt'] = (
        f"pngquant {package['version']} (Rust), unmodified official binary.\n"
        f"Target: {target}\nDownload: {package['url']}\nArchive SHA-256: {digest}\n"
        f"pngquant SHA-256: {hashlib.sha256(result['pngquant']).hexdigest()}\n"
        'Upstream: https://pngquant.org/\nSource: https://github.com/kornelski/pngquant/tree/3.0.3\n'
        'License: GPL-3.0-or-later. See LICENSE.txt: GNU GENERAL PUBLIC LICENSE, Version 3, 29 June 2007, plus original copyright notices.\n'
        'The upstream copyright grants GPL v3 or later; the license text date is not the program release date.\n'
        'macOS archive is Universal (Intel x86_64 + Apple Silicon arm64); it is retained unmodified to preserve upstream signatures.\n'
        'Hashes pin observed official downloads; no independent publisher checksum was provided.\n'
        'Build options and complete corresponding source for these prebuilt binaries have not been independently audited.\n'
        'Before third-party distribution, provide complete corresponding source and required notices under GPLv3 (or document a separate applicable commercial license). A source URL alone is not a completed source offer.\n'
    ).encode()
    return result


def install(target, archive=None, check=False):
    package = PACKAGES[target]
    if archive is None:
        with urllib.request.urlopen(package['url'], timeout=60) as response:
            archive = response.read(16 * 1024 * 1024 + 1)
        if len(archive) > 16 * 1024 * 1024:
            raise ValueError('Archive exceeds size limit')
    result = contents(archive, target)
    directory = ROOT / 'resources' / 'codecs' / target
    # Preflight every target before creating anything; never overwrite different user content.
    for name, data in result.items():
        output = directory / name
        if output.is_symlink() or (output.exists() and output.read_bytes() != data):
            raise ValueError(f'Existing resource differs; refusing to overwrite: {output}')
        if check and not output.is_file():
            raise ValueError(f'Missing resource: {output}')
    if not check:
        directory.mkdir(parents=True, exist_ok=True)
        for name, data in result.items():
            output = directory / name
            if not output.exists():
                with output.open('xb') as stream:
                    stream.write(data)
        (directory / 'pngquant').chmod(0o755)
    print(json.dumps({'target': target, 'version': package['version'], 'checked' if check else 'prepared': str(directory)}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--target', choices=PACKAGES, required=True)
    parser.add_argument('--archive', type=pathlib.Path, help='Use an already downloaded official archive (still hash-checked)')
    parser.add_argument('--check', action='store_true', help='Verify existing resources against the pinned archive without writing them')
    args = parser.parse_args()
    install(args.target, args.archive.read_bytes() if args.archive else None, args.check)


if __name__ == '__main__':
    main()
