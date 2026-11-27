"""Generate owned PNG, Windows ICO and macOS ICNS icons using only stdlib."""
import binascii
import pathlib
import struct
import zlib


def chunk(name, data):
    return struct.pack('>I', len(data)) + name + data + struct.pack('>I', binascii.crc32(name + data) & 0xffffffff)


def png(size):
    rows = bytearray()
    for y in range(size):
        rows.append(0)
        for x in range(size):
            diamond = abs((x + .5) * 32 / size - 16) + abs((y + .5) * 32 / size - 16)
            rows.extend((242, 255, 250, 255) if 7 < diamond < 12 else (29, 137, 123, 255))
    return b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', size, size, 8, 6, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(rows)) + chunk(b'IEND', b'')


icons = pathlib.Path(__file__).resolve().parents[1] / 'apps/desktop/src-tauri/icons'
images = {size: png(size) for size in (32, 128, 256, 512, 1024)}
(icons / 'icon.png').write_bytes(images[512])
entries, payload = bytearray(), bytearray()
for size in (32, 128, 256):
    image = images[size]
    entries.extend(struct.pack('<BBBBHHII', size % 256, size % 256, 0, 0, 1, 32, len(image), 6 + 16 * 3 + len(payload)))
    payload.extend(image)
(icons / 'icon.ico').write_bytes(struct.pack('<HHH', 0, 1, 3) + entries + payload)
parts = b''.join(kind + struct.pack('>I', len(images[size]) + 8) + images[size]
                 for kind, size in ((b'icp5', 32), (b'ic07', 128), (b'ic08', 256), (b'ic09', 512), (b'ic10', 1024)))
(icons / 'icon.icns').write_bytes(b'icns' + struct.pack('>I', len(parts) + 8) + parts)
