"""Render the ToastBar brand tile into every icon asset in the repo.

Design: rounded-rect purple-gradient tile + centered padded capsule pill,
transparent corners (AltKey/GazeStick style). The capsule mark comes from
icon3c-2-1024.png (render-pill2.py).

Every output derives from the 1024px tile master:
  docs/assets/icon-concepts/toastbar-tile-master-1024.png   design source
  msix/Assets/Square150x150Logo.png      150  MSIX tile
  msix/Assets/Square44x44Logo.png         44  MSIX tile (taskbar button)
  msix/Assets/StoreLogo.png               50  MSIX store logo
  msix/Assets/store-icon-300.png         300  Store listing (Partner Center)
  docs/assets/ToastBar.ico        16/32/48/256  website favicon + og:image
  docs/apple-touch-icon.png      180           touch/shortcut icon
  docs/assets/toastbar-icon.png  256           README / docs brand icon
  src/ToastBar.ico               16/32/48/256  EXE icon (build.rs, installer)
  src/tray_icon_data.rs           32x32 RGBA   tray + settings window icon

NOTE: manifest BackgroundColor is set separately to #2D2D32 (AppxManifest.xml).
"""
import os
from PIL import Image, ImageDraw

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
CONCEPTS = os.path.join(ROOT, "docs", "assets", "icon-concepts")
DOCS_ASSETS = os.path.join(ROOT, "docs", "assets")
CAPSULE_SRC = os.path.join(CONCEPTS, "icon3c-2-1024.png")
TRAY_RS = os.path.join(ROOT, "src", "tray_icon_data.rs")

S = 1024
RADIUS = 224          # 224/1024 = 0.219, matches GazeStick (112/512)
PILL_SCALE = 0.82     # capsule width as fraction of tile

GRAD_TOP = (52, 43, 80)    # #342B50
GRAD_BOT = (24, 20, 36)    # #181424

ICO_SIZES = [(16, 16), (32, 32), (48, 48), (256, 256)]


def rounded_gradient_tile():
    grad = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(grad)
    for i in range(S):
        t = i / (S - 1)
        r = int(GRAD_TOP[0] + (GRAD_BOT[0] - GRAD_TOP[0]) * t)
        g = int(GRAD_TOP[1] + (GRAD_BOT[1] - GRAD_TOP[1]) * t)
        b = int(GRAD_TOP[2] + (GRAD_BOT[2] - GRAD_TOP[2]) * t)
        d.line([(0, i), (S - 1, i)], fill=(r, g, b, 255))
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, S - 1, S - 1], radius=RADIUS, fill=255)
    tile = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    tile.paste(grad, (0, 0), mask)
    return tile


def build_master():
    capsule = Image.open(CAPSULE_SRC).convert("RGBA")
    tile = rounded_gradient_tile()
    pw = int(S * PILL_SCALE)
    pill = capsule.resize((pw, pw), Image.Resampling.LANCZOS)
    out = tile.copy()
    out.paste(pill, ((S - pw) // 2, (S - pw) // 2), pill)
    return out


def down(img, size):
    return img.resize((size, size), Image.Resampling.LANCZOS)


def save_png(img, path, size):
    im = down(img, size)
    im.save(path)
    chk = Image.open(path)
    assert chk.size == (size, size), (path, chk.size)
    print(f"  {os.path.relpath(path, ROOT):45s} {chk.size[0]}x{chk.size[1]}")
    return chk


def save_ico(img, path):
    img.save(path, format="ICO", sizes=ICO_SIZES)
    print(f"  {os.path.relpath(path, ROOT):45s} ICO {[s[0] for s in ICO_SIZES]}")


def gen_tray_rs(tile):
    """32x32 tile -> TRAY_ICON_RGBA rust array, matching the existing file format
    (32 data lines of 128 values, CRLF, 4-space indent, trailing comma)."""
    t32 = down(tile, 32)
    with open(TRAY_RS, "rb") as f:
        eol = "\r\n" if b"\r\n" in f.read() else "\n"
    flat = list(t32.tobytes())
    assert len(flat) == 32 * 32 * 4, len(flat)
    lines = ["pub const TRAY_ICON_RGBA: [u8; 32 * 32 * 4] = ["]
    for i in range(0, len(flat), 128):
        lines.append("    " + ", ".join(str(v) for v in flat[i:i + 128]) + ",")
    lines.append("];")
    with open(TRAY_RS, "w", newline="") as f:
        f.write(eol.join(lines) + eol)
    print(f"  {os.path.relpath(TRAY_RS, ROOT):45s} 32x32 RGBA rust ({len(flat)} bytes)")


def verify(master):
    a = master.getchannel("A")
    corner = a.getpixel((2, 2))
    center = master.getpixel((S // 2, S // 2))
    assert corner == 0, f"corner not transparent: {corner}"
    assert center[3] == 255, f"center not opaque: {center}"
    print(f"verify: corner_alpha={corner}  center={center[:3]}+255")


def main():
    master = build_master()
    verify(master)

    master.save(os.path.join(CONCEPTS, "toastbar-tile-master-1024.png"))
    print("design source:")
    print(f"  {'toastbar-tile-master-1024.png':45s} 1024x1024")

    print("MSIX + store:")
    save_png(master, os.path.join(ROOT, "msix/Assets/Square150x150Logo.png"), 150)
    save_png(master, os.path.join(ROOT, "msix/Assets/Square44x44Logo.png"), 44)
    save_png(master, os.path.join(ROOT, "msix/Assets/StoreLogo.png"), 50)
    store = save_png(master, os.path.join(ROOT, "msix/Assets/store-icon-300.png"), 300)
    # Store listing requires transparent corners (alpha = 0)
    assert store.getchannel("A").getpixel((2, 2)) == 0, "store icon corner not transparent"

    print("website / docs:")
    save_ico(master, os.path.join(DOCS_ASSETS, "ToastBar.ico"))
    save_png(master, os.path.join(ROOT, "docs/apple-touch-icon.png"), 180)
    save_png(master, os.path.join(DOCS_ASSETS, "toastbar-icon.png"), 256)

    print("EXE + tray/window:")
    save_ico(master, os.path.join(ROOT, "src/ToastBar.ico"))
    gen_tray_rs(master)

    print("done")


main()
