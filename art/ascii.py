#!/usr/bin/env python3
# LØNEWOLF · the NØNOS shielded pool from a terminal
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Draws the splash in ASCII: the wolf with its joint.

    python3 art/ascii.py src/ui

The picture is first painted in tone at high resolution. Then, cell by
cell, the tone decides how much ink the cell carries, and among the
characters that carry about that much, the one whose shape lies closest to
the picture is taken. Characters that terminal fonts join into ligatures
are left out, so the art reads the same in every font. Needs Pillow,
numpy and cairosvg; DejaVu Sans Mono is the font the shapes are measured in.
"""
import io, math, os, sys
import numpy as np, cairosvg
from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
MONO = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf', 40)
CW, CH, GX, GY = 24, 48, 6, 12
CHARS = [chr(c) for c in range(32, 127) if chr(c) not in '`\\"=|-<>!~:']
WOLF, PAPER, EMBER, SMOKE = 1, 2, 3, 4


def glyphs():
    out = []
    for c in CHARS:
        im = Image.new('L', (CW, CH), 0)
        l, _, r, _ = MONO.getbbox('M')
        ImageDraw.Draw(im).text(((CW - (r - l)) / 2 - l, 2), c, font=MONO, fill=255)
        out.append(np.asarray(im.resize((GX, GY), Image.BOX), float).ravel() / 255)
    return np.stack(out)


G = glyphs()
INK = G.mean(1)
SHAPE = G / np.maximum(G.max(1, keepdims=True), 1e-6)


def ascii_of(img, cols, tol=0.03, rows=None):
    rows = rows or max(1, int(round(img.height / img.width * cols * CW / CH)))
    big = np.asarray(img.resize((cols * GX, rows * GY), Image.BOX), float) / 255
    lines = []
    for y in range(rows):
        cells = big[y * GY:(y + 1) * GY].reshape(GY, cols, GX).transpose(1, 0, 2).reshape(cols, -1)
        line = ''
        for p in cells:
            t = p.mean() * INK.max()
            if t < 0.012:
                line += ' '
                continue
            near = np.where(np.abs(INK - t) < tol)[0]
            near = near if len(near) else [np.abs(INK - t).argmin()]
            shape = p / max(p.max(), 1e-6)
            line += CHARS[min(near, key=lambda i: ((shape - SHAPE[i]) ** 2).sum())]
        lines.append(line)
    return lines


def tone_of(mask, light_down, light_across, rim_blur, fur, seed):
    M = np.asarray(mask, float) / 255
    H, W = M.shape
    rim = np.clip((1 - np.asarray(mask.filter(ImageFilter.GaussianBlur(rim_blur)), float) / 255) * 2, 0, 1)
    yy, xx = np.mgrid[0:H, 0:W]
    light = 1 - (light_down * yy / H + light_across * xx / W)
    rng = np.random.default_rng(seed)
    grain = Image.fromarray((rng.random((max(1, H // 10), max(1, W // 5))) * 255).astype('uint8'))
    grain = np.asarray(grain.resize((W, H), Image.BICUBIC).filter(ImageFilter.GaussianBlur(4)), float) / 255 - 0.5
    return M * np.clip(0.25 + 0.45 * light + 0.5 * rim + fur * grain, 0.05, 1), M


def wolf(cols):
    W, H = 960, 800
    k = H / 512 * 0.95
    png = cairosvg.svg2png(url=os.path.join(HERE, 'wolf-head.svg'), output_width=512, output_height=512)
    rgba = Image.open(io.BytesIO(png)).convert('RGBA')
    flat = Image.new('RGBA', rgba.size, (0, 0, 0, 255))
    flat.alpha_composite(rgba)
    mask = Image.new('L', (W, H), 0)
    top = H - int(512 * k)
    mask.paste(flat.convert('L').resize((int(512 * k),) * 2, Image.LANCZOS), (0, top))
    tone, M = tone_of(mask, 0.6, 0.4, 22, 0.4, 3)
    kind = np.where(M > 0.5, WOLF, 0)
    at = lambda x, y: (x * k, y * k + top)
    a, b = at(446, 236), at(575, 214)
    ang = math.atan2(b[1] - a[1], b[0] - a[0])
    nx, ny = -math.sin(ang), math.cos(ang)
    r0, r1 = 10 * k, 14 * k
    joint = Image.new('L', (W, H), 0)
    ImageDraw.Draw(joint).polygon([(a[0] + nx * r0, a[1] + ny * r0), (b[0] + nx * r1, b[1] + ny * r1),
                                   (b[0] - nx * r1, b[1] - ny * r1), (a[0] - nx * r0, a[1] - ny * r0)], fill=255)
    ex, ey = b[0] + math.cos(ang) * 10 * k, b[1] + math.sin(ang) * 10 * k
    ember = Image.new('L', (W, H), 0)
    ImageDraw.Draw(ember).ellipse([ex - 17 * k, ey - 17 * k, ex + 17 * k, ey + 17 * k], fill=255)
    trail = Image.new('L', (W, H), 0)
    pen = ImageDraw.Draw(trail)
    for phase, amp, width, drift, freq in [(0.0, 26, 16, 0.25, 5.0), (2.1, 18, 10, 0.45, 7.0)]:
        pts = [(ex + drift * u * 90 * k + amp * k * math.sin(phase + u * freq) * u ** 0.6, ey - 24 * k - u * (ey - 20))
               for u in np.linspace(0, 1, 300)]
        for i in range(len(pts) - 1):
            pen.line([pts[i], pts[i + 1]], fill=255, width=max(2, int(width * k * (1 - 0.6 * i / len(pts)))))
    yy = np.mgrid[0:H, 0:W][0]
    S = np.clip(np.asarray(trail.filter(ImageFilter.GaussianBlur(6 * k)), float) / 255 * 1.8, 0, 1)
    S = S * (1 - 0.75 * (1 - yy / H)) * (1 - M)
    J, E = np.asarray(joint, float) / 255, np.asarray(ember, float) / 255
    tone = np.maximum(tone, S * 0.55)
    kind = np.where((S > 0.15) & (kind == 0), SMOKE, kind)
    tone, kind = np.where(J > 0.5, 0.85, tone), np.where(J > 0.5, PAPER, kind)
    tone, kind = np.where(E > 0.5, 1.0, tone), np.where(E > 0.5, EMBER, kind)
    lines = ascii_of(Image.fromarray((tone * 255).astype('uint8')), cols)
    rows = len(lines)
    kinds = []
    for y, line in enumerate(lines):
        row = ''
        for x, c in enumerate(line):
            cell = kind[y * H // rows:(y + 1) * H // rows, x * W // cols:(x + 1) * W // cols]
            v = cell[cell > 0]
            if c == ' ' or v.size == 0:
                row += '0'
            elif (v == EMBER).sum() > v.size * 0.2:
                row += str(EMBER)
            else:
                row += str(int(np.bincount(v).argmax()))
        kinds.append(row)
    return trim(lines, kinds)


def trim(lines, kinds):
    keep = [i for i, l in enumerate(lines) if l.strip()]
    lines, kinds = lines[keep[0]:keep[-1] + 1], kinds[keep[0]:keep[-1] + 1]
    left = min(len(l) - len(l.lstrip()) for l in lines if l.strip())
    wide = max(len(l.rstrip()) for l in lines)
    return [l[left:wide] for l in lines], [k[left:wide] for k in kinds]


HEAD = '''// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! {what}, drawn in ASCII by art/ascii.py; do not edit by hand.
'''


def rust(s):
    assert '"' not in s and '\\' not in s
    return '"%s"' % s.replace('\n', '\\n')


def write(path, text):
    with open(path, 'w', encoding='utf-8') as f:
        f.write(text)


def main(out):
    lines, kinds = wolf(78)
    body = HEAD.format(what='The wolf with its joint') + (
        '//! KIND names what each character is: 1 the wolf, 2 the paper, 3 the\n'
        '//! ember, 4 the smoke, 0 nothing.\n\n')
    body += 'pub const WOLF: [&str; %d] = [\n%s];\n\n' % (len(lines), ''.join('    %s,\n' % rust(l) for l in lines))
    body += 'pub const KIND: [&str; %d] = [\n%s];\n' % (len(kinds), ''.join('    %s,\n' % rust(k) for k in kinds))
    write(os.path.join(out, 'wolf_art.rs'), body)


if __name__ == '__main__':
    main(sys.argv[1])
