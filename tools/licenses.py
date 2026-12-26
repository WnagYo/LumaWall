"""Collect license notices after fetching target dependencies with cargo fetch."""
import os, tomllib, html
from pathlib import Path

registry = Path(os.environ.get("CARGO_HOME", Path.home()/".cargo"))/"registry"/"src"
source = next(registry.glob("index.crates.io-*"))
groups = {}
for pkg in tomllib.loads(Path("Cargo.lock").read_text())["package"]:
    crate = pkg["name"]+"-"+pkg["version"]
    root = source/crate
    if not root.is_dir():
        continue
    meta = tomllib.loads((root/"Cargo.toml").read_text("utf8"))["package"]
    found = False
    for p in sorted(root.iterdir()):
        if p.is_file() and p.name.upper().startswith(("LICEN","COPYING","NOTICE","UNLICENSE")):
            notice = p.read_text("utf8",errors="replace").strip()
            groups.setdefault(notice,[]).append(crate)
            found = True
    if not found:
        groups.setdefault(meta.get("license","See crate source")+"\n"+meta.get("repository",""),[]).append(crate)
with open("THIRD-PARTY.html","w",encoding="utf8") as out:
    print('<!doctype html><meta charset=utf-8><title>LumaWall · Rust dependencies</title><style>body{max-width:900px;margin:auto;font:16px sans-serif}pre{white-space:pre-wrap}</style><h1>Third-party notices</h1>',file=out)
    for notice, crates in groups.items():
        print('<h3>'+html.escape(", ".join(crates))+'</h3><pre>'+html.escape(notice)+'</pre>',file=out)
