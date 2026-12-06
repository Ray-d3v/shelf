import math
import os
import subprocess
import tempfile
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
W, H = 960, 580
FPS = 24
DURATION = 10.0
TOTAL_FRAMES = int(FPS * DURATION)


def ease_in_out(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def ease_out_back(t: float) -> float:
    t = max(0.0, min(1.0, t))
    c1 = 1.70158
    c3 = c1 + 1.0
    return 1.0 + c3 * ((t - 1.0) ** 3) + c1 * ((t - 1.0) ** 2)


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def load_font(size: int, bold: bool = False):
    candidates = [
        r"C:\Windows\Fonts\seguisb.ttf" if bold else r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arialbd.ttf" if bold else r"C:\Windows\Fonts\arial.ttf",
    ]
    for p in candidates:
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


FONT_TITLE = load_font(13, bold=True)
FONT_BODY = load_font(12, bold=False)
FONT_SMALL = load_font(11, bold=False)
FONT_BADGE = load_font(12, bold=True)
FONT_CAPTION = load_font(13, bold=True)


def make_rounded_mask(size, radius):
    mask = Image.new("L", size, 0)
    d = ImageDraw.Draw(mask)
    d.rounded_rectangle([0, 0, size[0] - 1, size[1] - 1], radius=radius, fill=255)
    return mask


def load_shelf_frame(rel_path: str, target_w: int, target_h: int) -> Image.Image:
    img = Image.open(os.path.join(ROOT, rel_path)).convert("RGBA")
    img = img.resize((target_w, target_h), Image.Resampling.LANCZOS)
    mask = make_rounded_mask((target_w, target_h), 16)
    out = Image.new("RGBA", (target_w, target_h), (0, 0, 0, 0))
    out.paste(img, (0, 0), mask)
    # Crisp 1px specular border
    d = ImageDraw.Draw(out)
    d.rounded_rectangle(
        [0, 0, target_w - 1, target_h - 1],
        radius=16,
        outline=(255, 255, 255, 42),
        width=1,
    )
    return out


def make_desktop_base() -> Image.Image:
    # Deep ambient gradient wallpaper
    bg = Image.new("RGBA", (W, H), (14, 16, 24, 255))
    px = bg.load()
    for y in range(H):
        fy = y / H
        for x in range(W):
            fx = x / W
            # Soft ambient blue/violet glow from top-right & bottom-left
            d1 = math.hypot((fx - 0.78) * 1.1, (fy - 0.25) * 1.4)
            d2 = math.hypot((fx - 0.18) * 1.1, (fy - 0.80) * 1.4)
            g1 = max(0.0, 1.0 - d1 * 1.15) ** 2
            g2 = max(0.0, 1.0 - d2 * 1.25) ** 2
            r = int(min(255, 14 + 28 * g1 + 22 * g2))
            g = int(min(255, 17 + 36 * g1 + 18 * g2))
            b = int(min(255, 28 + 68 * g1 + 44 * g2))
            px[x, y] = (r, g, b, 255)

    draw = ImageDraw.Draw(bg)

    # Top OS menu bar
    draw.rectangle([0, 0, W, 28], fill=(10, 12, 18, 210))
    draw.line([0, 28, W, 28], fill=(255, 255, 255, 18), width=1)
    draw.text((16, 7), "Finder   File   Edit   View", fill=(210, 216, 228, 220), font=FONT_SMALL)
    draw.text((W - 110, 7), "Sun 15:24", fill=(210, 216, 228, 220), font=FONT_SMALL)
    # Mini Shelf tray icon in top menu bar
    draw.rounded_rectangle([W - 142, 7, W - 126, 21], radius=3, outline=(120, 185, 255, 240), width=2)
    draw.line([W - 140, 16, W - 128, 16], fill=(120, 185, 255, 240), width=1)

    # Background Window 1: Finder / Files (left)
    fx0, fy0, fx1, fy1 = 36, 56, 470, 326
    shadow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.rounded_rectangle([fx0, fy0 + 8, fx1, fy1 + 8], radius=14, fill=(0, 0, 0, 110))
    shadow = shadow.filter(ImageFilter.GaussianBlur(14))
    bg = Image.alpha_composite(bg, shadow)
    draw = ImageDraw.Draw(bg)

    draw.rounded_rectangle([fx0, fy0, fx1, fy1], radius=14, fill=(28, 31, 41, 245), outline=(255, 255, 255, 24), width=1)
    # Window traffic lights & title
    for i, col in enumerate([(255, 95, 87), (254, 188, 46), (40, 200, 64)]):
        cx = fx0 + 18 + i * 18
        draw.ellipse([cx - 5, fy0 + 13, cx + 5, fy0 + 23], fill=col)
    draw.text((fx0 + 76, fy0 + 11), "Files — Project Assets", fill=(205, 212, 226, 230), font=FONT_TITLE)
    draw.line([fx0 + 1, fy0 + 36, fx1 - 1, fy0 + 36], fill=(255, 255, 255, 16), width=1)

    # File rows inside Finder window
    files = [
        ("Q4-Deck.pdf", "8.4 MB", (235, 92, 82)),
        ("Budget-2026.xlsx", "3.2 MB", (62, 186, 128)),
        ("Notes.md", "14 KB", (92, 152, 245)),
        ("AppIcon-Final.png", "2.4 MB", (175, 112, 242)),
    ]
    for idx, (name, sz, tint) in enumerate(files):
        ry = fy0 + 50 + idx * 50
        fill_row = (42, 48, 64, 220) if idx < 3 else (34, 38, 50, 180)
        draw.rounded_rectangle([fx0 + 16, ry, fx1 - 16, ry + 40], radius=9, fill=fill_row)
        draw.rounded_rectangle([fx0 + 26, ry + 8, fx0 + 50, ry + 32], radius=6, fill=tint)
        draw.text((fx0 + 62, ry + 12), name, fill=(235, 240, 248, 240), font=FONT_BODY)
        draw.text((fx1 - 78, ry + 13), sz, fill=(145, 154, 172, 220), font=FONT_SMALL)

    return bg


def draw_browser_window(frame: Image.Image, drop_hover: bool, uploaded: bool) -> Image.Image:
    bx0, by0, bx1, by1 = 88, 306, 560, 522
    shadow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.rounded_rectangle([bx0, by0 + 8, bx1, by1 + 8], radius=14, fill=(0, 0, 0, 120))
    shadow = shadow.filter(ImageFilter.GaussianBlur(14))
    frame = Image.alpha_composite(frame, shadow)
    draw = ImageDraw.Draw(frame)

    draw.rounded_rectangle([bx0, by0, bx1, by1], radius=14, fill=(24, 27, 36, 248), outline=(255, 255, 255, 26), width=1)
    for i, col in enumerate([(255, 95, 87), (254, 188, 46), (40, 200, 64)]):
        cx = bx0 + 18 + i * 18
        draw.ellipse([cx - 5, by0 + 13, cx + 5, by0 + 23], fill=col)
    draw.rounded_rectangle([bx0 + 76, by0 + 8, bx1 - 18, by0 + 28], radius=7, fill=(38, 42, 54, 220))
    draw.text((bx0 + 88, by0 + 11), "app.workspace.io / upload", fill=(165, 174, 192, 220), font=FONT_SMALL)

    # Drop area inside browser
    dx0, dy0, dx1, dy1 = bx0 + 20, by0 + 46, bx1 - 20, by1 - 20
    if uploaded:
        fill = (28, 84, 58, 180)
        outline = (64, 212, 138, 240)
        label = "Uploaded: AppIcon-Final.png (2.4 MB)"
        label_col = (140, 245, 190, 255)
    elif drop_hover:
        fill = (32, 68, 126, 180)
        outline = (92, 168, 255, 255)
        label = "Release to upload AppIcon-Final.png"
        label_col = (175, 215, 255, 255)
    else:
        fill = (32, 36, 48, 200)
        outline = (255, 255, 255, 36)
        label = "Drop files here to upload"
        label_col = (145, 154, 172, 220)

    draw.rounded_rectangle([dx0, dy0, dx1, dy1], radius=12, fill=fill, outline=outline, width=2)
    bbox = draw.textbbox((0, 0), label, font=FONT_TITLE)
    tw = bbox[2] - bbox[0]
    draw.text(((dx0 + dx1 - tw) // 2, (dy0 + dy1) // 2 - 8), label, fill=label_col, font=FONT_TITLE)
    return frame


def draw_cursor(draw: ImageDraw.ImageDraw, x: float, y: float, ghost: str | None = None, ripple: float = 0.0):
    if ripple > 0.0:
        r = int(6 + 18 * ripple)
        a = int(200 * (1.0 - ripple))
        draw.ellipse([x - r, y - r, x + r, y + r], outline=(96, 175, 255, a), width=2)

    if ghost:
        gx, gy = int(x + 14), int(y + 12)
        bbox = draw.textbbox((0, 0), ghost, font=FONT_BADGE)
        tw = bbox[2] - bbox[0]
        draw.rounded_rectangle(
            [gx, gy, gx + tw + 22, gy + 28],
            radius=9,
            fill=(42, 118, 245, 235),
            outline=(255, 255, 255, 110),
            width=1,
        )
        draw.text((gx + 11, gy + 7), ghost, fill=(255, 255, 255, 255), font=FONT_BADGE)

    # Clean macOS-style pointer arrow
    pts = [
        (x, y),
        (x, y + 19),
        (x + 5, y + 14.5),
        (x + 8.5, y + 21),
        (x + 11.5, y + 19.5),
        (x + 8, y + 13),
        (x + 14, y + 13),
    ]
    draw.polygon(pts, fill=(255, 255, 255, 255), outline=(15, 18, 26, 255))


def draw_caption(draw: ImageDraw.ImageDraw, text: str):
    bbox = draw.textbbox((0, 0), text, font=FONT_CAPTION)
    tw = bbox[2] - bbox[0]
    px0, py0 = 36, H - 44
    draw.rounded_rectangle(
        [px0, py0, px0 + tw + 26, py0 + 30],
        radius=15,
        fill=(14, 17, 26, 225),
        outline=(255, 255, 255, 34),
        width=1,
    )
    draw.text((px0 + 13, py0 + 7), text, fill=(235, 240, 250, 245), font=FONT_CAPTION)


def main():
    shelf_w, shelf_h = 312, 474
    shelf_x, shelf_y = W - shelf_w - 28, 52

    img_empty = load_shelf_frame("assets/preview-empty.png", shelf_w, shelf_h)
    img_drag = load_shelf_frame("snaps/dragging.png", shelf_w, shelf_h)
    img_dark = load_shelf_frame("assets/preview-dark.png", shelf_w, shelf_h)
    img_grid = load_shelf_frame("assets/preview-grid.png", shelf_w, shelf_h)
    img_light = load_shelf_frame("assets/preview-light.png", shelf_w, shelf_h)

    desktop_base = make_desktop_base()

    # Precompute deep floating shadow for Shelf window
    shelf_shadow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shelf_shadow)
    sd.rounded_rectangle(
        [shelf_x - 2, shelf_y + 14, shelf_x + shelf_w + 2, shelf_y + shelf_h + 14],
        radius=18,
        fill=(0, 0, 0, 175),
    )
    shelf_shadow = shelf_shadow.filter(ImageFilter.GaussianBlur(22))

    # Key coordinates
    p_finder_files = (220.0, 170.0)
    p_shelf_center = (shelf_x + shelf_w * 0.5, shelf_y + shelf_h * 0.44)
    p_grid_btn = (shelf_x + 178.0, shelf_y + 22.0)
    p_grid_first = (shelf_x + 86.0, shelf_y + 150.0)
    p_browser_drop = (324.0, 425.0)

    with tempfile.TemporaryDirectory() as tmp:
        for i in range(TOTAL_FRAMES):
            t = i / FPS
            frame = desktop_base.copy()

            # Determine scene state
            browser_hover = False
            browser_uploaded = False
            ghost = None
            ripple = 0.0
            cx, cy = p_finder_files

            if t < 1.3:
                # 1. Floating empty Shelf over desktop
                shelf_img = img_empty
                caption = "Floating above any window  ·  Alt+Shift+Y"
                cx, cy = p_finder_files
            elif t < 3.1:
                # 2. Dragging 3 files from Finder -> Floating Shelf
                u = ease_in_out((t - 1.3) / 1.8)
                cx = lerp(p_finder_files[0], p_shelf_center[0], u)
                cy = lerp(p_finder_files[1], p_shelf_center[1], u) - math.sin(u * math.pi) * 28.0
                ghost = "3 files"
                shelf_img = img_drag if u > 0.55 else img_empty
                caption = "1. Drag files from anywhere onto Shelf"
            elif t < 4.7:
                # 3. Dropped -> Auto-stacked List View
                shelf_img = img_dark
                u = ease_in_out((t - 3.4) / 1.0)
                cx = lerp(p_shelf_center[0], p_grid_btn[0], u)
                cy = lerp(p_shelf_center[1], p_grid_btn[1], u)
                caption = "2. Auto-stacked & always on top"
            elif t < 6.4:
                # 4. Click Grid toggle -> Visual Grid View
                if t < 5.05:
                    ripple = (t - 4.7) / 0.35
                shelf_img = img_grid
                u = ease_in_out((t - 5.1) / 1.0)
                cx = lerp(p_grid_btn[0], p_grid_first[0], u)
                cy = lerp(p_grid_btn[1], p_grid_first[1], u)
                caption = "3. Switch between List & Visual Grid"
            elif t < 8.3:
                # 5. Drag AppIcon-Final.png out of Shelf -> Browser upload zone
                u = ease_in_out((t - 6.4) / 1.7)
                cx = lerp(p_grid_first[0], p_browser_drop[0], u)
                cy = lerp(p_grid_first[1], p_browser_drop[1], u) - math.sin(u * math.pi) * 32.0
                ghost = "AppIcon-Final.png"
                browser_hover = u > 0.65
                shelf_img = img_grid
                caption = "4. Drag straight out into any app"
            else:
                # 6. Dropped & Uploaded + Light Mode preview flash
                browser_uploaded = True
                cx, cy = p_browser_drop
                shelf_img = img_light if t > 9.0 else img_dark
                caption = "Light & Dark modes  ·  Zero CPU at rest"

            frame = draw_browser_window(frame, browser_hover, browser_uploaded)

            # Composite floating Shelf window on top of background windows
            frame = Image.alpha_composite(frame, shelf_shadow)
            frame.paste(shelf_img, (shelf_x, shelf_y), shelf_img)

            # Subtle "FLOATING SHELF" indicator pill above Shelf
            draw = ImageDraw.Draw(frame)
            tag = "FLOATING SHELF  (ALWAYS ON TOP)"
            tb = draw.textbbox((0, 0), tag, font=FONT_SMALL)
            tw = tb[2] - tb[0]
            tx = shelf_x + (shelf_w - tw) // 2
            draw.text((tx, shelf_y - 18), tag, fill=(138, 192, 255, 220), font=FONT_SMALL)

            draw_caption(draw, caption)
            draw_cursor(draw, cx, cy, ghost=ghost, ripple=ripple)

            frame.convert("RGB").save(os.path.join(tmp, f"frame_{i:04d}.png"))

        out_gif = os.path.join(ROOT, "assets", "demo.gif")
        palette = os.path.join(tmp, "palette.png")
        subprocess.run(
            [
                "ffmpeg", "-y", "-framerate", str(FPS),
                "-i", os.path.join(tmp, "frame_%04d.png"),
                "-vf", "palettegen=max_colors=192:stats_mode=diff",
                palette,
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        subprocess.run(
            [
                "ffmpeg", "-y", "-framerate", str(FPS),
                "-i", os.path.join(tmp, "frame_%04d.png"),
                "-i", palette,
                "-lavfi", "paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle",
                out_gif,
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        # Also save a crisp hero still frame for inspection
        hero_src = os.path.join(tmp, f"frame_{int(2.6 * FPS):04d}.png")
        Image.open(hero_src).save(os.path.join(ROOT, "snaps", "demo-still.png"))
        size_kb = os.path.getsize(out_gif) / 1024.0
        print(f"Generated {out_gif} ({size_kb:.1f} KB, {TOTAL_FRAMES} frames @ {FPS}fps)")


if __name__ == "__main__":
    main()
