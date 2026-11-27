"""Generate the small owned Windows icon without third-party image tooling."""
import binascii
import pathlib
import struct
import zlib

root = pathlib.Path(__file__).resolve().parents[1]
size = 32
rows = bytearray()
for y in range(size):
    rows.append(0)
    for x in range(size):
        diamond = abs(x - 15.5) + abs(y - 15.5)
        rows.extend((242, 255, 250, 255) if 7 < diamond < 12 else (29, 137, 123, 255))
def chunk(name, data):
    return struct.pack('>I', len(data)) + name + data + struct.pack('>I', binascii.crc32(name + data) & 0xffffffff)
png = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', size, size, 8, 6, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(rows)) + chunk(b'IEND', b'')
icons = root / 'apps/desktop/src-tauri/icons'
(icons / 'icon.png').write_bytes(png)
(icons / 'icon.ico').write_bytes(struct.pack('<HHH', 0, 1, 1) + struct.pack('<BBBBHHII', size, size, 0, 0, 1, 32, len(png), 22) + png)
