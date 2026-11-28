import importlib.util
import pathlib
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location('prepare_pngquant', pathlib.Path(__file__).with_name('prepare-pngquant.py'))
prepare = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(prepare)


class PrepareTests(unittest.TestCase):
    def test_hash_mismatch(self):
        with self.assertRaisesRegex(ValueError, 'SHA-256 mismatch'):
            prepare.contents(b'not the pinned archive', 'x86_64-unknown-linux-gnu')

    def test_real_binary_architectures_and_gpl(self):
        for target in prepare.PACKAGES:
            directory = prepare.ROOT / 'resources/codecs' / target
            prepare.validate_binary((directory / 'pngquant').read_bytes(), target)
            license_text = (directory / 'LICENSE.txt').read_bytes()
            self.assertIn(b'Version 3, 29 June 2007', license_text)
            self.assertIn(b'GPL v3 or later', license_text)

    def test_wrong_binary_rejected(self):
        for target in prepare.PACKAGES:
            with self.assertRaises(ValueError):
                prepare.validate_binary(b'MZ' + bytes(100), target)

    def test_install_preserves_unexpected_content(self):
        original_root, original_contents = prepare.ROOT, prepare.contents
        original_root.joinpath('.cache').mkdir(exist_ok=True)
        try:
            with tempfile.TemporaryDirectory(dir=original_root / '.cache') as directory:
                prepare.ROOT = pathlib.Path(directory)
                prepare.contents = lambda *_: {'pngquant': b'expected'}
                target = 'x86_64-unknown-linux-gnu'
                output = prepare.ROOT / 'resources/codecs' / target / 'pngquant'
                output.parent.mkdir(parents=True)
                output.write_bytes(b'keep user data')
                with self.assertRaisesRegex(ValueError, 'refusing to overwrite'):
                    prepare.install(target, b'fixture')
                self.assertEqual(output.read_bytes(), b'keep user data')
        finally:
            prepare.ROOT, prepare.contents = original_root, original_contents


if __name__ == '__main__':
    unittest.main()
