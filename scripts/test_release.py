import hashlib
import json
import pathlib
import tempfile
import unittest

import release


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        cache = release.ROOT / '.cache'
        cache.mkdir(exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(dir=cache, prefix='release-test-')
        self.addCleanup(self.temp.cleanup)
        self.root = pathlib.Path(self.temp.name)
        desktop = self.root / 'apps/desktop'
        (desktop / 'src-tauri').mkdir(parents=True)
        (self.root / 'Cargo.toml').write_text('[workspace.package]\nversion = "1.2.3"\n', encoding='utf-8')
        (desktop / 'src-tauri/tauri.conf.json').write_text(json.dumps({'version': '1.2.3'}), encoding='utf-8')
        (desktop / 'package.json').write_text(json.dumps({'version': '1.2.3'}), encoding='utf-8')
        (desktop / 'package-lock.json').write_text(json.dumps({'version': '1.2.3', 'packages': {'': {'version': '1.2.3'}}}), encoding='utf-8')

    def package(self, target):
        folder = self.root / 'dist/packages/1.2.3' / target / 'build-fixture'
        folder.mkdir(parents=True)
        names = ['DEPENDENCIES.json', 'DISTRIBUTION-NOTICE.txt']
        for extension in release.TARGETS[target][:-1]:
            names.append('Imfotrac_1.2.3_' + target + extension)
        names.append('imfotrac-cli-1.2.3-' + target + release.TARGETS[target][-1])
        checksums = []
        for name in names:
            data = ('fixture ' + name).encode()
            (folder / name).write_bytes(data)
            checksums.append(hashlib.sha256(data).hexdigest() + '  ' + name)
        (folder / 'SHA256SUMS.txt').write_text('\n'.join(checksums) + '\n', encoding='utf-8')
        return folder

    def test_tag_and_all_version_files_must_match(self):
        self.assertEqual(release.validate_version(self.root, 'v1.2.3'), '1.2.3')
        for tag in ['1.2.3', 'v1.2', 'v01.2.3', 'v1.2.3+build', 'v1.2.3-01', 'v1.2.4', 'v1.2.3/../../x']:
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                release.validate_version(self.root, tag)
        (self.root / 'apps/desktop/package.json').write_text('{"version":"1.2.4"}', encoding='utf-8')
        with self.assertRaises(ValueError):
            release.validate_version(self.root, 'v1.2.3')

    def test_collects_every_target_and_rewrites_checksums(self):
        # Separate roots mirror isolated matrix jobs.
        for target in release.TARGETS:
            with self.subTest(target=target):
                self.package(target)
                out = release.collect(self.root, '1.2.3', target)
                self.assertTrue((out / f'DEPENDENCIES-{target}.json').is_file())
                self.assertTrue((out / f'DISTRIBUTION-NOTICE-{target}.txt').is_file())
                checksums = (out / f'SHA256SUMS-{target}.txt').read_bytes()
                self.assertNotIn(b'\r', checksums)
                self.assertTrue(checksums.endswith(b'\n'))
                for line in checksums.decode('utf-8').split('\n')[:-1]:
                    digest, name = line.split('  ', 1)
                    self.assertEqual(hashlib.sha256((out / name).read_bytes()).hexdigest(), digest)
                with self.assertRaises(ValueError):
                    release.collect(self.root, '1.2.3', target)
                for file in out.iterdir():
                    file.unlink()
                out.rmdir()

    def test_crlf_input_is_emitted_as_lf_for_linux_verification(self):
        target = 'x86_64-pc-windows-msvc'
        folder = self.package(target)
        manifest = folder / 'SHA256SUMS.txt'
        text = manifest.read_text(encoding='utf-8')
        manifest.write_bytes(text.replace('\n', '\r\n').encode('utf-8'))
        out = release.collect(self.root, '1.2.3', target)
        data = (out / f'SHA256SUMS-{target}.txt').read_bytes()
        self.assertNotIn(b'\r', data)
        # Match Linux sha256sum's LF-only record splitting, without universal-newline decoding.
        records = data.split(b'\n')
        self.assertEqual(records[-1], b'')
        for record in records[:-1]:
            digest, name = record.decode('utf-8').split('  ', 1)
            self.assertEqual(hashlib.sha256((out / name).read_bytes()).hexdigest(), digest)

    def test_tampering_missing_assets_and_stale_builds_fail(self):
        target = 'x86_64-pc-windows-msvc'
        folder = self.package(target)
        source = folder / 'DEPENDENCIES.json'
        source.write_text('tampered', encoding='utf-8')
        with self.assertRaisesRegex(ValueError, 'checksum mismatch'):
            release.collect(self.root, '1.2.3', target)
        source.unlink()
        with self.assertRaises(ValueError):
            release.collect(self.root, '1.2.3', target)
        (folder.parent / 'build-stale').mkdir()
        with self.assertRaisesRegex(ValueError, 'exactly one fresh'):
            release.collect(self.root, '1.2.3', target)

    def test_checksum_path_traversal_is_rejected_before_staging(self):
        target = 'x86_64-pc-windows-msvc'
        folder = self.package(target)
        for name in ['../outside', '..\\outside', '/outside']:
            (folder / 'SHA256SUMS.txt').write_text('0' * 64 + '  ' + name + '\n', encoding='utf-8')
            with self.subTest(name=name), self.assertRaises(ValueError):
                release.collect(self.root, '1.2.3', target)
        self.assertFalse((self.root / 'dist/release-assets').exists())


if __name__ == '__main__':
    unittest.main()
