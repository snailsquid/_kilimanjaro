#!/usr/bin/env python3
"""Generate deterministic risograph / 1-bit dithered visual assets for arkk.dev."""

import math
import os
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS_DIR = ROOT / "assets"
IMAGES_DIR = ASSETS_DIR / "images"
FONTS_DIR = ASSETS_DIR / "fonts"
SOURCE_DIR = ASSETS_DIR / "source"

KLEIN_BLUE = (30, 30, 242)
KLEIN_DARK = (20, 20, 212)
CHALK_WHITE = (246, 246, 255)
CORAL_TOP = (255, 78, 42)
CORAL_BOT = (255, 166, 117)

BAYER_4X4 = (
    np.array(
        [
            [0, 8, 2, 10],
            [12, 4, 14, 6],
            [3, 11, 1, 9],
            [15, 7, 13, 5],
        ],
        dtype=np.float32,
    )
    / 16.0
)


def bayer_dither_blue_white(gray: np.ndarray) -> Image.Image:
    """Convert a 0..1 grayscale float array into crisp 1-bit Klein-blue & chalk-white."""
    h, w = gray.shape
    tiled = np.tile(BAYER_4X4, (h // 4 + 1, w // 4 + 1))[:h, :w]
    mask = gray > tiled
    out = np.zeros((h, w, 4), dtype=np.uint8)
    out[~mask] = (*KLEIN_BLUE, 255)
    out[mask] = (*CHALK_WHITE, 255)
    return Image.fromarray(out, "RGBA")


def make_coral_block(w: int, h: int, seed: int = 42) -> Image.Image:
    """Create a warm coral-orange vertical gradient block with subtle risograph grain."""
    rng = np.random.default_rng(seed)
    y = np.linspace(0.0, 1.0, h, dtype=np.float32)[:, None]
    x = np.linspace(0.0, 1.0, w, dtype=np.float32)[None, :]
    t = np.clip(y * 0.85 + x * 0.15, 0.0, 1.0)

    r = CORAL_TOP[0] * (1 - t) + CORAL_BOT[0] * t
    g = CORAL_TOP[1] * (1 - t) + CORAL_BOT[1] * t
    b = CORAL_TOP[2] * (1 - t) + CORAL_BOT[2] * t

    arr = np.stack([r, g, b, np.full_like(r, 255.0)], axis=-1).astype(np.uint8)

    # Sparse photocopy speckles
    specks = rng.random((h, w)) < 0.004
    arr[specks, 0] = KLEIN_BLUE[0]
    arr[specks, 1] = KLEIN_BLUE[1]
    arr[specks, 2] = KLEIN_BLUE[2]

    return Image.fromarray(arr, "RGBA")


def generate_portrait():
    """Transform ryo.png into 1-bit Klein-blue/white dithered portrait with coral eye accent."""
    src_path = SOURCE_DIR / "ryo.png"
    src = Image.open(src_path).convert("L")
    # Scale up cleanly using nearest-neighbor to preserve crisp 1-bit dither dots
    target_w = 560
    target_h = int(src.height * (target_w / src.width))
    src = src.resize((target_w, target_h), Image.Resampling.NEAREST)

    gray = np.array(src)
    white_mask = gray >= 128

    out = np.zeros((target_h, target_w, 4), dtype=np.uint8)
    out[~white_mask] = (*KLEIN_BLUE, 255)
    out[white_mask] = (*CHALK_WHITE, 255)

    # Coral-orange accent block over the eyes (matching Post1.png placement & blend)
    bx0 = int(target_w * 0.22)
    by0 = int(target_h * 0.255)
    bx1 = int(target_w * 0.51)
    by1 = int(target_h * 0.39)
    bw, bh = bx1 - bx0, by1 - by0

    coral = np.array(make_coral_block(bw, bh, seed=101), dtype=np.float32)
    region_white = white_mask[by0:by1, bx0:bx1]

    # Let the white dithered portrait dots subtly lighten through the coral accent
    blended = coral.copy()
    blended[region_white, 0] = np.clip(blended[region_white, 0] * 0.72 + 255 * 0.28, 0, 255)
    blended[region_white, 1] = np.clip(blended[region_white, 1] * 0.72 + 255 * 0.28, 0, 255)
    blended[region_white, 2] = np.clip(blended[region_white, 2] * 0.72 + 255 * 0.28, 0, 255)

    out[by0:by1, bx0:bx1] = blended.astype(np.uint8)

    img = Image.fromarray(out, "RGBA")
    img.save(IMAGES_DIR / "portrait_ryo.png", optimize=True)
    print(f"Generated portrait_ryo.png ({target_w}x{target_h})")


def generate_blurred_title(
    text: str,
    filename: str,
    font_size: int = 160,
    max_blur: float = 18.0,
    blur_start: float = 0.22,
    pad_x: int = 36,
    pad_y: int = 28,
):
    """Render an editorial serif headline with progressive left-to-right optical defocus."""
    font_path = FONTS_DIR / "IBMPlexSerif-Regular.ttf"
    font = ImageFont.truetype(str(font_path), font_size)

    # Measure text
    dummy = Image.new("RGBA", (10, 10), (0, 0, 0, 0))
    draw = ImageDraw.Draw(dummy)
    bbox = draw.textbbox((0, 0), text, font=font)
    tw = bbox[2] - bbox[0]
    th = bbox[3] - bbox[1]

    w = tw + pad_x * 2 + int(max_blur * 2)
    h = th + pad_y * 2 + int(max_blur * 2)

    base = Image.new("RGBA", (w, h), (246, 246, 255, 0))
    draw = ImageDraw.Draw(base)
    draw.text(
        (pad_x - bbox[0], pad_y - bbox[1]),
        text,
        font=font,
        fill=(*CHALK_WHITE, 255),
    )

    # Slight photocopy ink bleed on the sharp baseline
    sharp = base.filter(ImageFilter.GaussianBlur(radius=0.6))

    # Build multi-level blur stack and blend horizontally based on x position
    levels = [0.6, 2.2, 5.5, 10.5, max_blur]
    stack = [sharp] + [base.filter(ImageFilter.GaussianBlur(radius=r)) for r in levels[1:]]
    arrays = [np.array(im, dtype=np.float32) for im in stack]

    xs = np.linspace(0.0, 1.0, w, dtype=np.float32)
    # Smooth progression from 0 to 1 starting at blur_start
    prog = np.clip((xs - blur_start) / max(1.0 - blur_start, 1e-4), 0.0, 1.0)
    prog = prog**1.35 * (len(levels) - 1)

    result = np.zeros_like(arrays[0])
    for x in range(w):
        idx = int(min(math.floor(prog[x]), len(levels) - 2))
        frac = prog[x] - idx
        result[:, x, :] = arrays[idx][:, x, :] * (1.0 - frac) + arrays[idx + 1][:, x, :] * frac

    # Subtle photocopy edge grain in alpha
    rng = np.random.default_rng(abs(hash(text)) % (2**32))
    noise = rng.normal(0.0, 6.0, size=(h, w)).astype(np.float32)
    alpha = result[:, :, 3]
    edge_mask = (alpha > 15) & (alpha < 245)
    alpha[edge_mask] = np.clip(alpha[edge_mask] + noise[edge_mask], 0, 255)
    result[:, :, 3] = alpha

    out = Image.fromarray(np.clip(result, 0, 255).astype(np.uint8), "RGBA")
    out.save(IMAGES_DIR / filename, optimize=True)
    print(f"Generated {filename} ({w}x{h})")


def generate_project_thumbnails():
    """Generate 4 cohesive 1-bit Klein-blue/white dithered project showcase thumbnails."""
    w, h = 640, 400
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    nx = (xx / w) * 2.0 - 1.0
    ny = (yy / h) * 2.0 - 1.0

    # 1. Interactive Web: Perspective wireframe + illuminated orb
    dist1 = np.sqrt((nx - 0.15) ** 2 + (ny + 0.05) ** 2 * (h / w) ** 2)
    orb = np.clip(1.0 - dist1 * 1.65, 0.0, 1.0) ** 1.3
    # Add perspective floor grid
    floor = np.zeros((h, w), dtype=np.float32)
    horizon = int(h * 0.56)
    for y in range(horizon, h):
        depth = (y - horizon + 8) / (h - horizon)
        if int(depth * 14) != int(((y - 1 - horizon + 8) / (h - horizon)) * 14):
            floor[y, :] = 0.75
        for k in range(-8, 9):
            gx = int(w * 0.5 + k * 70 * depth)
            if 0 <= gx < w:
                floor[y, gx] = 0.75
    g1 = np.clip(orb * 0.92 + floor * 0.75 + 0.06 * (1 - ny), 0.0, 1.0)
    im1 = bayer_dither_blue_white(g1)
    c1 = make_coral_block(108, 34, seed=11)
    im1.paste(c1, (36, 36), c1)
    im1.save(IMAGES_DIR / "proj_01.png", optimize=True)

    # 2. Branded Game: Isometric topographical terrain waves + beacon
    wave = (
        np.sin(nx * 5.2 + ny * 2.4) * 0.35
        + np.cos(nx * 3.1 - ny * 4.8) * 0.25
        + 0.42
    )
    contour = (np.abs(np.sin(wave * 18.0)) < 0.14).astype(np.float32) * 0.65
    beacon = np.clip(1.0 - np.sqrt((nx + 0.32) ** 2 + (ny + 0.18) ** 2) * 3.2, 0, 1)
    g2 = np.clip(wave * 0.55 + contour + beacon * 0.85, 0.0, 1.0)
    im2 = bayer_dither_blue_white(g2)
    c2 = make_coral_block(48, 128, seed=22)
    im2.paste(c2, (w - 86, 44), c2)
    im2.save(IMAGES_DIR / "proj_02.png", optimize=True)

    # 3. Playable Experience: Acoustic interference ripples
    r1 = np.sqrt((nx + 0.28) ** 2 + (ny * (h / w) - 0.05) ** 2)
    r2 = np.sqrt((nx - 0.30) ** 2 + (ny * (h / w) + 0.08) ** 2)
    interf = (np.sin(r1 * 28.0) + np.sin(r2 * 24.0)) * 0.28 + 0.45
    vignette = np.clip(1.15 - (nx**2 * 0.45 + ny**2 * 0.55), 0.0, 1.0)
    g3 = np.clip(interf * vignette, 0.0, 1.0)
    im3 = bayer_dither_blue_white(g3)
    c3 = make_coral_block(76, 76, seed=33)
    im3.paste(c3, (w // 2 - 38, h // 2 - 38), c3)
    im3.save(IMAGES_DIR / "proj_03.png", optimize=True)

    # 4. Creative Prototype: Architectural halftone disc & crosshairs
    rad = np.sqrt((nx * 1.15) ** 2 + (ny * (h / w) * 1.15) ** 2)
    disc = np.clip(1.0 - rad * 1.2, 0.0, 1.0)
    diag = np.clip(0.5 + 0.45 * np.sin((nx - ny) * 3.5), 0.0, 1.0)
    g4 = np.where(rad < 0.62, disc * 0.95, diag * 0.32)
    # Crisp 1px crosshair lines
    g4[h // 2 : h // 2 + 2, :] = 0.95
    g4[:, w // 2 : w // 2 + 2] = 0.95
    im4 = bayer_dither_blue_white(g4)
    c4 = make_coral_block(136, 28, seed=44)
    im4.paste(c4, (42, h - 68), c4)
    im4.save(IMAGES_DIR / "proj_04.png", optimize=True)
    print("Generated proj_01.png .. proj_04.png (640x400)")


def generate_grain_and_bg():
    """Generate subtle risograph paper grain overlay and out-of-focus background arrow."""
    # Risograph grain & photocopy scratches (512x512)
    size = 512
    rng = np.random.default_rng(2026)
    grain = np.zeros((size, size, 4), dtype=np.uint8)

    # Fine chalky-white paper dust speckles
    white_specks = rng.random((size, size)) < 0.018
    grain[white_specks] = (245, 245, 255, 36)

    # Brighter occasional risograph flecks
    bright_specks = rng.random((size, size)) < 0.0025
    grain[bright_specks] = (255, 255, 255, 78)

    # Subtle darker blue toner grain
    dark_specks = rng.random((size, size)) < 0.015
    grain[dark_specks] = (12, 12, 160, 42)

    img = Image.fromarray(grain, "RGBA")
    draw = ImageDraw.Draw(img)
    py_rng = random.Random(2026)
    # Delicate hairline photocopy scratches
    for _ in range(28):
        x0 = py_rng.randint(0, size)
        y0 = py_rng.randint(0, size)
        angle = py_rng.uniform(0, math.pi * 2)
        length = py_rng.uniform(18, 95)
        x1 = int(x0 + math.cos(angle) * length)
        y1 = int(y0 + math.sin(angle) * length)
        draw.line([(x0, y0), (x1, y1)], fill=(245, 245, 255, 24), width=1)

    img.save(IMAGES_DIR / "grain_overlay.png", optimize=True)

    # Out-of-focus geometric arrow mark (inspired by Post3.png bottom-right)
    aw, ah = 520, 460
    arrow = Image.new("RGBA", (aw, ah), (240, 240, 255, 0))
    ad = ImageDraw.Draw(arrow)
    # Bold brutalist broken-square arrow pointing up-right
    ad.polygon(
        [(130, 390), (245, 195), (305, 230), (225, 365), (355, 365), (415, 260), (470, 295), (385, 435), (130, 435)],
        fill=(220, 224, 255, 76),
    )
    ad.polygon(
        [(265, 150), (445, 165), (465, 330), (402, 322), (390, 225), (260, 215)],
        fill=(220, 224, 255, 76),
    )
    arrow = arrow.filter(ImageFilter.GaussianBlur(radius=9.0))
    arrow.save(IMAGES_DIR / "bg_arrow.png", optimize=True)
    print("Generated grain_overlay.png and bg_arrow.png")


def main():
    IMAGES_DIR.mkdir(parents=True, exist_ok=True)
    generate_portrait()
    generate_blurred_title("Perfect", "title_perfect.png", font_size=148, max_blur=14.0, blur_start=0.35)
    generate_blurred_title("Imperfection", "title_imperfection.png", font_size=148, max_blur=20.0, blur_start=0.20)
    generate_blurred_title("Available", "title_available.png", font_size=144, max_blur=18.0, blur_start=0.22)
    generate_blurred_title("arkk.dev", "title_arkk_dev.png", font_size=132, max_blur=16.0, blur_start=0.32)
    generate_project_thumbnails()
    generate_grain_and_bg()


if __name__ == "__main__":
    main()
