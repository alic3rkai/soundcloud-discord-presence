"""Renders assets/icon.svg into every icon the project uses.

Needs Google Chrome (for SVG rendering) and Pillow:  pip install pillow
Run from the repo root:  python tools/render_icons.py
"""
import os
import subprocess
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
CHROME = Path(os.environ.get("PROGRAMFILES", r"C:\Program Files")) / "Google/Chrome/Application/chrome.exe"

with tempfile.TemporaryDirectory() as tmp:
    master = Path(tmp) / "icon.png"
    subprocess.run([
        str(CHROME), "--headless=new", f"--user-data-dir={tmp}", "--hide-scrollbars",
        "--default-background-color=00000000", "--window-size=512,512",
        f"--screenshot={master}", (ROOT / "assets/icon.svg").as_uri(),
    ], check=True, capture_output=True)
    img = Image.open(master).convert("RGBA")
    assert img.size == (512, 512), img.size

    img.save(ROOT / "assets/icon-512.png")  # Discord app icon + Rich Presence art asset
    (ROOT / "extension/icons").mkdir(exist_ok=True)
    for size in (16, 32, 48, 128):
        img.resize((size, size), Image.LANCZOS).save(ROOT / f"extension/icons/icon{size}.png")
    img.save(ROOT / "host/icon.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])

print("icons written")
