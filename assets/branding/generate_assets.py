#!/usr/bin/env python3
"""Generate cohesive LunaClient raster branding assets (PNG & ICO)."""
import os
import math
from PIL import Image, ImageDraw, ImageFilter, ImageFont

OUT = "/home/antigravity/lunaclient/assets/branding"
TAURI_ICONS = "/home/antigravity/lunaclient/apps/desktop/src-tauri/icons"
MOD_ICON = "/home/antigravity/lunaclient/mods/lunaclient-hud/src/main/resources/assets/lunaclient/icon.png"

MIDNIGHT = (8, 7, 16)
SURFACE = (17, 16, 26)
SECONDARY = (25, 22, 36)
PURPLE = (117, 69, 232)
VIOLET = (154, 105, 255)
WHITE = (246, 244, 252)
MUTED = (153, 148, 168)

os.makedirs(OUT, exist_ok=True)
os.makedirs(TAURI_ICONS, exist_ok=True)
os.makedirs(os.path.dirname(MOD_ICON), exist_ok=True)

def load_font(size, bold=False):
    candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ]
    for path in candidates:
        if os.path.exists(path):
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()

def draw_crescent_icon(size: int) -> Image.Image:
    s = size * 4  # 4x supersampling
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    pad = int(s * 0.05)
    r = int(s * 0.22)
    draw.rounded_rectangle([pad, pad, s - pad, s - pad], radius=r, fill=(*SURFACE, 255), outline=(*VIOLET, 235), width=max(2, int(s * 0.022)))

    # Soft inner glow
    glow = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse([s * 0.18, s * 0.16, s * 0.86, s * 0.84], fill=(*PURPLE, 70))
    glow = glow.filter(ImageFilter.GaussianBlur(radius=s * 0.09))
    img = Image.alpha_composite(img, glow)
    draw = ImageDraw.Draw(img)

    # Crescent moon using mask subtraction
    moon_layer = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    md = ImageDraw.Draw(moon_layer)
    md.ellipse([s * 0.21, s * 0.20, s * 0.79, s * 0.80], fill=(*VIOLET, 255))
    # Carve inner circle for crisp crescent
    md.ellipse([s * 0.34, s * 0.15, s * 0.88, s * 0.71], fill=(0, 0, 0, 0))
    img = Image.alpha_composite(img, moon_layer)

    # Diamond spark
    draw = ImageDraw.Draw(img)
    cx, cy, d = int(s * 0.65), int(s * 0.41), int(s * 0.075)
    draw.polygon([(cx, cy - d), (cx + d, cy), (cx, cy + d), (cx - d, cy)], fill=(*WHITE, 255))
    cx2, cy2, d2 = int(s * 0.74), int(s * 0.30), int(s * 0.036)
    draw.polygon([(cx2, cy2 - d2), (cx2 + d2, cy2), (cx2, cy2 + d2), (cx2 - d2, cy2)], fill=(*VIOLET, 255))

    return img.resize((size, size), Image.Resampling.LANCZOS)

def make_ambient_bg(w: int, h: int, seed_shift: float = 0.0) -> Image.Image:
    base = Image.new("RGB", (w, h), MIDNIGHT)
    glow = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    # Subtle deep-purple atmospheric lighting (restrained, premium)
    gd.ellipse([int(w * (0.60 + seed_shift)), int(-h * 0.25), int(w * 1.15), int(h * 0.65)], fill=(*PURPLE, 68))
    gd.ellipse([int(-w * 0.20), int(h * 0.45), int(w * 0.38), int(h * 1.20)], fill=(*VIOLET, 40))
    glow = glow.filter(ImageFilter.GaussianBlur(radius=max(20, min(w, h) // 7)))
    out = Image.alpha_composite(base.convert("RGBA"), glow)

    # Subtle geometric horizon grid
    grid = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    grd = ImageDraw.Draw(grid)
    step = max(36, w // 24)
    for x in range(0, w, step):
        grd.line([(x, 0), (x, h)], fill=(255, 255, 255, 7), width=1)
    for y in range(0, h, step):
        grd.line([(0, y), (w, y)], fill=(255, 255, 255, 7), width=1)
    out = Image.alpha_composite(out, grid)
    return out.convert("RGB")

def draw_wordmark_banner(w: int, h: int, title: str, subtitle: str, out_path: str, icon_scale: float = 0.34):
    bg = make_ambient_bg(w, h)
    draw = ImageDraw.Draw(bg)
    icon_size = int(min(w, h) * icon_scale)
    icon = draw_crescent_icon(icon_size)
    ix = int(w * 0.08)
    iy = (h - icon_size) // 2
    bg.paste(icon, (ix, iy), icon)

    tx = ix + icon_size + int(w * 0.035)
    f_title = load_font(int(h * 0.19), bold=True)
    f_sub = load_font(int(h * 0.055), bold=False)

    draw.text((tx, iy + int(icon_size * 0.18)), title, font=f_title, fill=WHITE)
    draw.text((tx + 2, iy + int(icon_size * 0.68)), subtitle, font=f_sub, fill=MUTED)
    bg.save(out_path, "PNG")

# 1. Core icons
icon_512 = draw_crescent_icon(512)
icon_512.save(f"{OUT}/luna-icon.png", "PNG")
icon_512.save(f"{TAURI_ICONS}/icon.png", "PNG")
icon_512.resize((256, 256), Image.Resampling.LANCZOS).save(f"{OUT}/luna-logo.png", "PNG")
icon_512.resize((128, 128), Image.Resampling.LANCZOS).save(MOD_ICON, "PNG")
icon_512.resize((128, 128), Image.Resampling.LANCZOS).save(f"{TAURI_ICONS}/128x128.png", "PNG")
icon_512.resize((256, 256), Image.Resampling.LANCZOS).save(f"{TAURI_ICONS}/128x128@2x.png", "PNG")
icon_512.resize((32, 32), Image.Resampling.LANCZOS).save(f"{TAURI_ICONS}/32x32.png", "PNG")

# 2. Favicon / ICO
icon_512.save(f"{OUT}/luna-favicon.ico", format="ICO", sizes=[(16,16),(32,32),(48,48),(64,64),(128,128),(256,256)])
icon_512.save(f"{TAURI_ICONS}/icon.ico", format="ICO", sizes=[(16,16),(32,32),(48,48),(64,64),(128,128),(256,256)])

# 3. Backgrounds
make_ambient_bg(1920, 1080, 0.0).save(f"{OUT}/luna-background.png", "PNG")
make_ambient_bg(1600, 900, -0.05).save(f"{OUT}/luna-launcher-background.png", "PNG")

# 4. Banners & social preview
draw_wordmark_banner(1600, 480, "LunaClient", "BEYOND THE FRAME LIMIT.", f"{OUT}/luna-banner.png", icon_scale=0.46)
draw_wordmark_banner(960, 540, "LunaClient", "BEYOND THE FRAME LIMIT.  •  JAVA EDITION CLIENT", f"{OUT}/luna-discord-banner.png", icon_scale=0.34)
draw_wordmark_banner(1200, 630, "LunaClient", "BEYOND THE FRAME LIMIT.", f"{OUT}/luna-social-preview.png", icon_scale=0.36)

# 5. Installer sidebar artwork (NSIS 164x314)
inst = make_ambient_bg(328, 628)
inst_icon = draw_crescent_icon(140)
inst.paste(inst_icon, ((328 - 140) // 2, 180), inst_icon)
idraw = ImageDraw.Draw(inst)
fi = load_font(30, bold=True)
fs = load_font(12, bold=False)
tw = idraw.textlength("LunaClient", font=fi)
idraw.text(((328 - tw) / 2, 345), "LunaClient", font=fi, fill=WHITE)
sw = idraw.textlength("Beyond the Frame Limit.", font=fs)
idraw.text(((328 - sw) / 2, 386), "Beyond the Frame Limit.", font=fs, fill=MUTED)
inst.resize((164, 314), Image.Resampling.LANCZOS).save(f"{OUT}/installer-artwork.png", "PNG")

print("Generated all LunaClient branding assets successfully.")
