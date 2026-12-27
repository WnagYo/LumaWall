"""Build the offline land geometry from a Natural Earth 110m land archive.
Usage: python tools/land.py ne_110m_land.zip
Source: https://naturalearth.s3.amazonaws.com/110m_physical/ne_110m_land.zip
"""
import hashlib
import struct
import sys
import zipfile
from pathlib import Path

archive = Path(sys.argv[1])
if hashlib.sha256(archive.read_bytes()).hexdigest() != "1926c621afd6ac67c3f36639bb1236134a48d82226dc675d3e3df53d02d2a3de":
    raise ValueError("Unexpected archive version")
with zipfile.ZipFile(archive) as z:
    data = z.read("ne_110m_land.shp")
offset = 100
out = bytearray()
while offset < len(data):
    _, words = struct.unpack_from(">2i", data, offset)
    start = offset + 8
    offset = start + 2 * words
    kind, parts, n = struct.unpack_from("<i32xii", data, start)
    assert kind == 5
    indices = struct.unpack_from(f"<{parts}i", data, start + 44) + (n,)
    for a, b in zip(indices, indices[1:]):
        out.extend(struct.pack("<H", b - a))
        for i in range(a, b):
            lon, lat = struct.unpack_from("<dd", data, start + 44 + parts * 4 + 16*i)
            out.extend(struct.pack("<HH", round((lon+180)*65535/360), round((90-lat)*65535/180)))
Path("src/land.bin").write_bytes(out)
