import io
import json
from pathlib import Path
import sys
import urllib.request
import zipfile
import zlib

root = Path(__file__).resolve().parents[1]
revision = sys.argv[1] if len(sys.argv) > 1 else json.load(urllib.request.urlopen("https://api.github.com/repos/the-via/keyboards/commits/master"))["sha"]
archive = zipfile.ZipFile(io.BytesIO(urllib.request.urlopen(f"https://codeload.github.com/the-via/keyboards/zip/{revision}", timeout=60).read()))
index = []
payload = bytearray()
seen = set()
for path in sorted(archive.namelist(), key=lambda p: ("/v3/" not in p, p)):
    relative = path.split("/", 1)[-1]
    if not relative.startswith(("v3/", "src/")) or not relative.endswith(".json"):
        continue
    try:
        obj = json.loads(archive.read(path))
        number = lambda v: int(v, 16) if isinstance(v, str) else int(v)
        vid, pid = number(obj["vendorId"]), number(obj["productId"])
        if not obj.get("matrix") or not obj.get("layouts", {}).get("keymap"):
            continue
        identity = (vid, pid, json.dumps(obj["matrix"], sort_keys=True), json.dumps(obj["layouts"], sort_keys=True))
        if identity in seen:
            continue
        seen.add(identity)
        data = zlib.compress(json.dumps(obj, separators=(",", ":"), ensure_ascii=False).encode("utf-8"), 9)
        index.append([vid, pid, obj.get("name") if isinstance(obj.get("name"), str) else relative, relative, len(payload), len(data)])
        payload.extend(data)
    except (ValueError, KeyError, TypeError):
        continue
dest = root / "crates/vial-core/data"
(dest / "via_catalog.bin").write_bytes(payload)
(dest / "via_catalog.json").write_text(json.dumps({"revision": revision, "entries": index}, separators=(",", ":")), encoding="utf-8")
(dest / "VIA-LICENSE").write_bytes(archive.read(next(p for p in archive.namelist() if p.endswith("/LICENSE"))))
print(f"Bundled {len(index)} definitions ({len(payload):,} bytes), revision {revision}")
