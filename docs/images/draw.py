"""Draws the pictures of the README: python draw.py

Needs fonttools with brotli, and uharfbuzz. The fonts are the ones of the brand, in brand/fonts. Text becomes outlines, so it
looks the same everywhere. One file has the colours for light and for dark. The numbers of the charts are in FIELD and STORAGE,
from docs/comparison.md and bench/storage/README.md.
"""

import io
import json
import math
from pathlib import Path

import uharfbuzz as hb
from fontTools.ttLib import TTFont

HERE = Path(__file__).parent
BRAND = HERE / "../../brand"
OPERATIONS = sum(len(area) for area in json.loads((HERE / "../../site/public/operations.json").read_text())["areas"].values())
TOOLS = 403  # what GET /mcp lists, docs/features.md has the same number
# Light and dark, from brand/tokens.css.
COLOURS = {
    "field": ("#ff8a4c", "#3b1748"),
    "sea": ("#ff7230", "#2a0f35"),
    "edge": ("#2b1033", "#ff8a4c"),
    "onfield": ("#2b1033", "#fff1e8"),
    "quiet": ("#4f2340", "#e9cbdb"),
    "stop": ("#ffffff", "#3b1748"),
    "ground": ("#fbf7f3", "#1a111f"),
    "card": ("#ffffff", "#2d2034"),
    "text": ("#26132f", "#f7eff5"),
    "soft": ("#5a4a60", "#c9bacb"),
    "ours": ("#ff7230", "#ff8a4c"),
    "theirs": ("#b9a9b8", "#7d6a86"),
    "more": ("#e2d6d6", "#443349"),
    "ink": ("#26132f", "#f7eff5"),
    "paper": ("#ffffff", "#5f3470"),
}


def face(name):
    font, whole = TTFont(BRAND / f"fonts/{name}.woff2"), io.BytesIO()
    font.flavor = None
    font.save(whole)
    return hb.Face(whole.getvalue())


FACES = {"head": face("gabarito"), "body": face("reddit-sans"), "mono": face("reddit-mono")}


def text(words, x, y, size, colour, weight=600, kind="body", anchor="start"):
    font = hb.Font(FACES[kind])
    font.set_variations({"wght": weight})
    line = hb.Buffer()
    line.add_str(words)
    line.guess_segment_properties()
    hb.shape(font, line, {"kern": True, "liga": True, "tnum": True})
    scale, at, shapes = size / FACES[kind].upem, 0, []
    for info, pos in zip(line.glyph_infos, line.glyph_positions):
        assert info.codepoint, f"the font has no letter for part of: {words}"
        pen = []
        put = lambda c: lambda *p: pen.append(
            c + " ".join(f"{(v + (at if i % 2 == 0 else 0)) * scale * (1 if i % 2 == 0 else -1):.1f}" for i, v in enumerate(p))
        )
        draw = hb.DrawFuncs()
        draw.set_move_to_func(lambda px, py, _: put("M")(px, py))
        draw.set_line_to_func(lambda px, py, _: put("L")(px, py))
        draw.set_quadratic_to_func(lambda a, b, px, py, _: put("Q")(a, b, px, py))
        draw.set_cubic_to_func(lambda a, b, d, e, px, py, _: put("C")(a, b, d, e, px, py))
        draw.set_close_path_func(lambda _: pen.append("Z"))
        font.draw_glyph(info.codepoint, draw, None)
        shapes.append("".join(pen))
        at += pos.x_advance
    width = at * scale
    x -= {"start": 0, "middle": width / 2, "end": width}[anchor]
    return f'<path transform="translate({x:.1f} {y:.1f})" class="{colour}" d="{"".join(shapes)}"/>'


def svg(name, w, h, body, title, css=""):
    used = {c: v for c, v in COLOURS.items() if f'"{c}"' in body or f'"{c}-line"' in body}
    rules = lambda i: "".join(f".{c}{{fill:{v[i]}}}.{c}-line{{stroke:{v[i]};fill:none}}" for c, v in used.items())
    calm = "@media(prefers-reduced-motion:reduce){.live{display:none}.calm{display:inline}}"
    style = f"<style>{rules(0)}.calm{{display:none}}{css}@media(prefers-color-scheme:dark){{{rules(1)}}}{calm}</style>"
    (HERE / name).write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" aria-label="{title}"><title>{title}</title>{style}{body}</svg>\n'
    )


def wave(stops, start, end):
    """A soft line through every stop, level at each one."""
    points = [start, *stops, end]
    path = f"M{points[0][0]} {points[0][1]}"
    for (x, y), (to, down) in zip(points, points[1:]):
        half = (to - x) / 2
        path += f"C{x + half:.0f} {y} {to - half:.0f} {down} {to} {down}"
    return path


BOLT = "M10 -42L-22 8H-2L-10 44L24 -10H4z"
STATES = [("Queued", "on disk first"), ("Sending", "handed to WhatsApp"), ("Accepted", "WhatsApp answered"), ("Delivered", "on their phone"), ("Read", "they opened it")]
JOURNEY = "A message goes from queued to sending, accepted, delivered and read. After a power cut it goes on with the same id"


def journey():
    """One message from the disk to the reader, with a power cut on the way."""
    w, h, total = 1280, 360, 11
    stops = [(130, 178), (385, 206), (640, 158), (895, 180), (1150, 126)]
    line = wave(stops, (-60, 214), (1340, 112))
    body = f'<clipPath id="card"><rect width="{w}" height="{h}" rx="22"/></clipPath><g clip-path="url(#card)"><rect width="{w}" height="{h}" class="field"/>'
    body += f'<path d="{line}V{h}H-60z" class="sea"/><path d="{line}" class="edge-line" stroke-width="6"/>'
    for (name, about), (x, y) in zip(STATES, stops):
        body += f'<circle cx="{x}" cy="{y}" r="12" class="stop"/><circle cx="{x}" cy="{y}" r="12" class="edge-line" stroke-width="6"/>'
        body += text(name, x, y + 56, 28, "onfield", 700, "head", "middle") + text(about, x, y + 84, 19, "quiet", 500, anchor="middle")
    # The message waits at each stop. Between sending and accepted the light goes out, and it goes on from the last stop.
    share = [(-60 - -60) / 1400] + [(x + 60) / 1400 for x, _ in stops]
    dark = (stops[1][0] + 128 + 60) / 1400
    steps = [(0, share[1]), (1.0, share[1]), (1.9, share[2]), (2.6, share[2]), (3.3, dark), (4.9, dark), (5.0, share[2]), (5.4, share[2]), (6.4, share[3])]
    steps += [(7.0, share[3]), (7.8, share[4]), (8.4, share[4]), (9.2, share[5]), (total, share[5])]
    seen = [(0, 0), (0.4, 1), (3.3, 1), (3.35, 0), (5.0, 0), (5.2, 1), (10.4, 1), (10.8, 0), (total, 0)]
    beat = f'dur="{total}s" repeatCount="indefinite"'
    times = lambda list_: ";".join(f"{t / total:.4f}" for t, _ in list_)
    fade = lambda list_: f'<animate attributeName="opacity" {beat} keyTimes="{times(list_)}" values="{";".join(str(v) for _, v in list_)}"/>'
    # keyPoints count along the length of the line, which is nearly level, so the share of the width is the share of the length.
    body += (
        f'<g class="live" opacity="0">{fade(seen)}<g><animateMotion {beat} calcMode="linear" keyTimes="{times(steps)}" keyPoints="{";".join(f"{v:.4f}" for _, v in steps)}" path="{line}"/>'
        f'<circle cy="-24" r="11" class="edge"/></g></g>'
    )
    out = [(0, 0), (3.3, 0), (3.36, 0.55), (4.7, 0.55), (4.95, 0), (total, 0)]
    bolt = [(0, 0), (3.3, 0), (3.36, 1), (4.7, 1), (4.95, 0), (total, 0)]
    back = [(0, 0), (4.95, 0), (5.2, 1), (7.0, 1), (7.3, 0), (total, 0)]
    body += f'<g class="live"><rect width="{w}" height="{h}" fill="#1a0a20" opacity="0">{fade(out)}</rect><g opacity="0">{fade(bolt)}'
    body += f'<path d="{BOLT}" transform="translate(513 118)" fill="#ffd566"/><g fill="#ffd566">{text("Power cut", 513, 58, 24, "", 700, "head", "middle")}</g></g>'
    body += f'<g opacity="0">{fade(back)}{text("Back on. The same id, so it arrives once.", 60, 62, 24, "onfield", 700, "head")}</g></g>'
    body += f'<g class="calm">{text("After a power cut it goes on with the same id, so it arrives once.", 60, 62, 24, "onfield", 700, "head")}</g></g>'
    svg("journey.svg", w, h, body, JOURNEY)


def journey_narrow():
    """The same story for a phone, from top to bottom and standing still."""
    w, h, ys = 390, 520, [54, 138, 292, 376, 460]
    line = f"M58 0C58 20 58 34 58 {ys[0]}"
    for i, (y, to) in enumerate(zip(ys, ys[1:])):
        lean = 26 if i % 2 == 0 else -26
        line += f"C{58 + lean} {y + (to - y) * 0.35:.0f} {58 + lean} {y + (to - y) * 0.65:.0f} 58 {to}"
    line += f"V{h}"
    body = f'<clipPath id="card"><rect width="{w}" height="{h}" rx="20"/></clipPath><g clip-path="url(#card)"><rect width="{w}" height="{h}" class="field"/><path d="{line}" class="edge-line" stroke-width="5"/>'
    for (name, about), y in zip(STATES, ys):
        body += f'<circle cx="58" cy="{y}" r="10" class="stop"/><circle cx="58" cy="{y}" r="10" class="edge-line" stroke-width="5"/>'
        body += text(name, 112, y + 2, 25, "onfield", 700, "head") + text(about, 112, y + 25, 17, "quiet", 500)
    body += f'<circle cx="66" cy="215" r="30" class="field"/><path d="{BOLT}" transform="translate(66 215) scale(.55)" class="onfield"/>'
    body += text("Power cut", 112, 202, 20, "onfield", 700, "head") + text("It goes on with the same id,", 112, 224, 16.5, "onfield", 500) + text("so the message arrives once.", 112, 244, 16.5, "onfield", 500)
    svg("journey-narrow.svg", w, h, body + "</g>", JOURNEY)


# Name, MB at rest, MB with one browser open. From bench/gateways/field.json.
FIELD = [
    ("WavePost", 28, 0),
    ("WuzAPI", 27, 0),
    ("waxum", 31.2, 0),
    ("GOWA", 33.9, 0),
    ("Evolution Go, PostgreSQL", 90.2, 0),
    ("WPPConnect Server", 148.1, 488.8),
    ("OpenWA", 182.6, 0),
    ("Evolution API, PostgreSQL, Redis", 309.5, 0),
    ("WAHA, engine GOWS", 528, 0),
    ("WAHA as it comes", 574.1, 939.1),
]
STORAGE = [("WavePost journal", 27043), ("fjall 3.1", 10463), ("redb 5.0", 9592), ("SQLite, tuned", 8859), ("LMDB", 7893)]


def bar(x, y, width, height, colour):
    r = min(5, width / 2)
    return f'<path class="{colour}" d="M{x} {y}h{width - r:.1f}q{r} 0 {r} {r}v{height - 2 * r}q0 {r} {-r} {r}h{-(width - r):.1f}z"/>'


def field(name, w, row, left, top, size):
    """Memory of every gateway. On a phone the name stands above its bar, on a wide screen in front of it."""
    phone, most, h = left == 0, max(max(rest, full) for _, rest, full in FIELD), top + row * len(FIELD) + 22
    reach = w - left - (150 if phone else 330)
    body = f'<rect width="{w}" height="{h}" rx="20" class="ground"/><g transform="translate({22 if phone else 40} 0)">'
    body += text("Memory before a number is linked", 0, top - 34, size + (4 if phone else 7), "text", 700, "head")
    for i, (gateway, rest, full) in enumerate(FIELD):
        y, own = top + i * row, i == 0
        at = y + (26 if phone else 0)
        body += text(gateway, 0, y + (17 if phone else 19), size, "text", 700 if own else 500)
        if full:
            body += bar(left, at, reach * full / most, 26, "more")
        body += bar(left, at, max(5, reach * rest / most), 26, "ours" if own else "theirs")
        end = left + reach * max(rest, full) / most + 12
        body += text(f"{rest:.0f} MB", end, at + (12 if full and phone else 19), size, "text" if own else "soft", 700 if own else 600)
        if full:
            body += text(f"{full:.0f} with a browser", end + (0 if phone else 76), at + (28 if phone else 19), size - (3 if phone else 1), "soft", 500)
    svg(name, w, h, body + "</g>", "Memory before a number is linked: " + ", ".join(f"{n} {r:.0f} MB" + (f", {f:.0f} MB with one browser open" if f else "") for n, r, f in FIELD))


def charts():
    field("numbers.svg", 960, 42, 300, 84, 18)
    field("numbers-narrow.svg", 390, 66, 0, 74, 16)
    body = '<rect width="960" height="282" rx="20" class="ground"/><g transform="translate(40 28)">'
    for i, (name, value) in enumerate(STORAGE):
        y, width = 6 + i * 44, 560 * value / STORAGE[0][1]
        body += text(name, 0, y + 20, 19, "text", 700 if i == 0 else 500) + bar(200, y, width, 28, "ours" if i == 0 else "theirs")
        body += text(f"{value:,}", 212 + width, y + 20, 18, "text" if i == 0 else "soft", 700)
    svg("../../bench/storage/writes.svg", 960, 282, body + "</g>", "Confirmed writes per second for 64 callers: " + ", ".join(f"{n} {v:,}" for n, v in STORAGE))


def mark(x, y, size):
    """The sign of the brand, as it stands in brand/logo/mark-light.svg."""
    inside = (BRAND / "logo/mark-light.svg").read_text().split(">", 1)[1].replace("</svg>", "").strip()
    return f'<g transform="translate({x} {y}) scale({size / 64:.3f})">{inside}</g>'


OVERVIEW = "Apps, clients of other gateways, AI agents, live events and webhooks connect to one WavePost program, which talks to WhatsApp as a linked device"
INSIDE = [
    ("Keys and limits", "what each key may do, new chats paced", "new chats are paced"),
    ("Queue on disk", "stored first, sent once", "stored first, sent once"),
    ("Rules, blasts, schedules", "with opt-outs and a result per person", "with opt-outs"),
    ("Media and calls", "files converted once, calls recorded", "converted, recorded"),
]


def overview():
    """What connects to the one program, and what sits inside it."""
    w, h = 1280, 560
    left = [
        ("Your app", f"HTTP: {OPERATIONS} operations under /v1"),
        ("Your old client", "the paths of GOWA, others follow"),
        ("Your AI agent", f"MCP: {TOOLS} of them as tools"),
        ("Your screen", "live events, continued where you left"),
        ("Your server", "signed webhooks, repeated for hours"),
    ]
    body = f'<rect width="{w}" height="{h}" rx="22" class="ground"/>'

    def way(x, y, width, back, begin, seconds=2.6):
        """A short wave, and a message that rides on it."""
        there = f"M{x} {y}c{width * 0.17:.0f} -14 {width * 0.33:.0f} -14 {width / 2:.0f} 0s{width * 0.33:.0f} 14 {width / 2:.0f} 0"
        points = "1;0" if back else "0;1"
        return (
            f'<path d="{there}" class="theirs-line" stroke-width="3" stroke-linecap="round"/><g class="live"><circle r="8" class="ours"><animateMotion dur="{seconds}s" begin="{begin:.2f}s" repeatCount="indefinite" '
            f'keyPoints="{points}" keyTimes="0;1" calcMode="linear" path="{there}"/></circle></g>'
        )

    for i, (name, about) in enumerate(left):
        y = 40 + i * 98
        body += f'<rect x="36" y="{y}" width="392" height="82" rx="14" class="card"/>' + text(name, 60, y + 36, 25, "text", 700, "head") + text(about, 60, y + 62, 17.5, "soft", 500)
        body += way(440, y + 41, 96, i > 2, -i * 0.55)
    body += '<rect x="548" y="40" width="424" height="474" rx="20" class="field"/>' + mark(572, 66, 72)
    body += text("WavePost", 660, 104, 44, "onfield", 700, "head") + text("one program, one folder", 661, 132, 18, "quiet", 500)
    for i, (name, about, _) in enumerate(INSIDE):
        y = 172 + i * 82
        body += f'<rect x="572" y="{y}" width="376" height="70" rx="12" class="card"/>' + text(name, 592, y + 31, 22, "text", 700, "head") + text(about, 592, y + 55, 16.5, "soft", 500)
    body += way(984, 277, 92, False, 0) + way(984, 317, 92, True, -1.2)
    body += '<rect x="1090" y="154" width="152" height="246" rx="26" class="card"/><rect x="1090" y="154" width="152" height="246" rx="26" class="text-line" stroke-width="6"/><rect x="1142" y="167" width="48" height="7" rx="3.5" class="text"/>'
    for y, x, width, colour in ((196, 1106, 84, "more"), (232, 1130, 96, "ours"), (268, 1106, 68, "more"), (304, 1146, 80, "ours")):
        body += f'<rect x="{x}" y="{y}" width="{width}" height="26" rx="9" class="{colour}"/>'
    body += text("their phone", 1166, 370, 17, "soft", 500, anchor="middle") + text("linked device", 1030, 248, 16, "soft", 500, anchor="middle")
    svg("overview.svg", w, h, body, OVERVIEW)


def overview_narrow():
    w, h = 390, 742
    rows = [("Your app", f"{OPERATIONS} operations over HTTP"), ("Your old client", "same paths, same fields"), ("Your AI agent", f"{TOOLS} tools over MCP"), ("Your screen", "live events"), ("Your server", "signed webhooks")]
    down = lambda y: f'<path d="M195 {y}c-8 7 -8 11 0 18s8 11 0 18" class="ours-line" stroke-width="4" stroke-linecap="round"/>'
    body = f'<rect width="{w}" height="{h}" rx="20" class="ground"/>'
    for i, (name, about) in enumerate(rows):
        y = 20 + i * 54
        body += f'<rect x="20" y="{y}" width="350" height="46" rx="11" class="card"/>' + text(name, 34, y + 29, 18, "text", 700, "head") + text(about, 356, y + 29, 15, "soft", 500, anchor="end")
    body += down(286) + '<rect x="20" y="326" width="350" height="326" rx="18" class="field"/>' + mark(36, 343, 54)
    body += text("WavePost", 102, 372, 32, "onfield", 700, "head") + text("one program, one folder", 102, 394, 15.5, "quiet", 500)
    for i, (name, _, about) in enumerate(INSIDE):
        y = 414 + i * 57
        body += f'<rect x="34" y="{y}" width="322" height="50" rx="10" class="card"/>' + text(name, 46, y + 22, 17.5, "text", 700, "head") + text(about, 46, y + 41, 15, "soft", 500)
    body += down(653) + '<rect x="20" y="692" width="350" height="38" rx="11" class="card"/>' + text("WhatsApp, as a linked device", 195, 717, 17, "text", 700, "head", "middle")
    svg("overview-narrow.svg", w, h, body, OVERVIEW)


# Every strong feature has a name of one to three words and one picture. README.md, docs/features.md and the site use the same ones.
# The art fills the upper 200 of 300, so the site can show it without the words.
def dots(*places, size=9, colour="edge"):
    return "".join(f'<circle cx="{x}" cy="{y}" r="{size}" class="{colour}"/>' for x, y in places)


def box(x, y, w, h, colour="card", r=12):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" class="{colour}"/>'


def line(path, colour="edge", width=5):
    return f'<path d="{path}" class="{colour}-line" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"/>'


def person(x, y, r, letter, colour="ours"):
    return f'<circle cx="{x}" cy="{y}" r="{r}" class="{colour}"/>' + text(letter, x, y + r * 0.36, r * 1.05, "ink", 700, "head", "middle")


def robot(x, y):
    return box(x, y, 60, 46, "edge", 13) + dots((x + 20, y + 23), (x + 40, y + 23), size=5.5, colour="stop") + line(f"M{x + 30} {y}v-11") + dots((x + 30, y - 14), size=6)


def tile(name, words, about, art):
    body = '<clipPath id="tile"><rect width="440" height="300" rx="20"/></clipPath><g clip-path="url(#tile)">' + box(0, 0, 440, 300, "card", 0) + box(0, 0, 440, 200, "field", 0) + art + "</g>"
    body += text(words, 26, 246, 35, "text", 700, "head") + text(about, 26, 278, 20, "soft", 500)
    # The last 8 are air, so that rows of tiles do not touch.
    svg(f"features/{name}.svg", 440, 308, body, f"{words}: {about}")


def tiles():
    way = [(62, 118), (141, 142), (220, 98), (299, 122), (378, 78)]
    path = wave(way, (-30, 140), (470, 62))
    stop = lambda x, y: f'<circle cx="{x}" cy="{y}" r="11" class="stop"/><circle cx="{x}" cy="{y}" r="11" class="edge-line" stroke-width="5"/>'
    sea = f'<path d="{path}V200H-30z" class="sea"/>'

    art = sea + f'<path d="{path}" class="edge-line" stroke-width="5" stroke-dasharray="176 62 400"/>' + f'<path d="{BOLT}" transform="translate(180 96) scale(1.25)" class="edge"/>' + dots((62, 92), (92, 98), (299, 96), (329, 90), (359, 80))
    tile("crash-proof-queue", "Crash-Proof Queue", "100 crashes, 0 messages lost", art)

    art = sea + line(path) + "".join(stop(x, y) for x, y in way)
    for (x, y), when in zip(way, ("13 ms", "16 ms", "0.5 s", "1.2 s", "2.3 s")):
        art += text(when, x, y - 26, 18, "onfield", 600, "mono", "middle")
    tile("message-tracking", "Message Tracking", "every stop with its time", art)

    crowd = [(40 + c * 27, 58 + r * 28) for r in range(4) for c in range(5)]
    art = dots(*crowd) + box(190, 34, 14, 48, "edge", 7) + box(190, 118, 14, 48, "edge", 7) + dots((236, 100), (306, 100), (376, 100)) + line("M258 100h26M328 100h26", "quiet", 3)
    tile("number-guard", "Number Guard", "paces new chats to avoid a ban", art)

    cell = lambda x, y: box(x, y, 40, 40, "edge", 9) + box(x + 10, y + 10, 20, 20, "field", 4)
    art = cell(52, 50) + cell(110, 50) + cell(52, 108) + "".join(box(x, y, 13, 13, "edge", 3) for x, y in ((110, 108), (137, 108), (123, 122), (110, 135), (137, 135))) + line("M36 164L166 34", "card", 18) + line("M36 164L166 34", "edge", 6)
    art += line("M200 99h56M238 80l19 19l-19 19") + mark(294, 50, 98)
    tile("no-scan-move", "No-Scan Move", "from Evolution API, GOWA and WuzAPI", art)

    art = "".join(person(x, y, 31, l, c) for x, y, l, c in ((78, 62, "A", "paper"), (166, 62, "B", "paper"), (254, 62, "C", "paper"), (78, 140, "D", "more"), (166, 140, "E", "more"), (254, 140, "D", "more")))
    art += box(306, 40, 104, 44, "paper", 15) + box(322, 58, 62, 8, "ours", 4) + box(306, 120, 104, 40, "edge", 15) + dots((338, 140), (358, 140), (378, 140), size=5, colour="stop")
    tile("practice-people", "Practice People", "test everything without a phone", art)

    cloud = "M60 158a25 25 0 0 1 3 -50a34 34 0 0 1 65 -7a29 29 0 0 1 5 57z"
    art = '<rect x="76" y="16" width="42" height="64" rx="10" class="paper"/><rect x="76" y="16" width="42" height="64" rx="10" class="edge-line" stroke-width="5"/>' + f'<g transform="translate(18 56) scale(.8)"><path d="{cloud}" class="paper"/>' + line(cloud, width=6) + "</g>"
    art += line("M138 48c70 0 60 52 130 52M152 152c60 0 50 -52 116 -52") + mark(286, 52, 96)
    tile("phone-and-cloud", "Phone and Cloud", "a linked phone or Meta's official API", art)

    art = mark(36, 54, 92) + line("M148 100h92", "edge") + line("M262 66l-34 68M228 66l34 68", "edge", 7) + line("M245 158c-40 26 -96 18 -112 -10M133 148l-4 22M133 148l22 3", "quiet", 4) + line("M276 100h30M292 86l14 14l-14 14")
    art += box(326, 56, 84, 38, "edge", 10) + box(326, 104, 84, 38, "edge", 10) + dots((344, 75), (344, 123), size=5, colour="ours")
    tile("zero-loss-webhooks", "Zero-Loss Webhooks", "6,422 failed tries, 0 events lost", art)

    art = robot(48, 60) + box(126, 48, 122, 48, "paper", 16) + box(144, 68, 80, 8, "ours", 4) + line("M150 128h92M224 112l18 16l-18 16", "quiet", 4) + person(368, 128, 34, "R", "paper") + box(268, 60, 62, 0, "paper", 0) + box(264, 108, 60, 40, "edge", 14) + box(278, 124, 32, 7, "paper", 3)
    tile("bot-handover", "Bot Handover", "the bot steps aside for a person", art)

    art = ""
    for i, (letter, long, own) in enumerate((("A", 150, "R"), ("B", 190, "S"), ("C", 120, "T"))):
        y = 24 + i * 54
        art += box(40, y, 360, 46, "paper", 12) + person(66, y + 23, 15, letter, "more") + box(94, y + 13, 70, 8, "ink", 4) + box(94, y + 27, long, 7, "more", 3) + person(372, y + 23, 15, own)
    tile("team-inbox", "Team Inbox", "the whole team on one number", art)

    art = robot(42, 88) + box(122, 40, 278, 122, "paper", 18) + box(144, 64, 190, 9, "more", 4) + box(144, 84, 140, 9, "more", 4) + box(144, 112, 104, 34, "ours", 10) + line("M184 129l9 9l17 -18", "ink", 5) + box(260, 112, 104, 34, "more", 10) + line("M304 121l16 16M320 121l-16 16", "ink", 5)
    tile("ask-first-ai", "Ask-First AI", "agents wait for your yes", art)

    sheet = "M70 26h72l40 40v104a10 10 0 0 1 -10 10h-102a10 10 0 0 1 -10 -10v-134a10 10 0 0 1 10 -10z"
    art = f'<path d="{sheet}" class="paper"/>' + line(sheet) + line("M142 28v38h38") + mark(88, 92, 64) + text("28", 226, 118, 84, "onfield", 700, "head") + text("MB", 330, 118, 34, "onfield", 700, "head") + text("of memory", 228, 154, 22, "quiet", 600)
    tile("one-file-server", "One-File Server", "no database, no Redis, no browser", art)

    art = box(52, 74, 104, 54, "paper", 14) + text("1.3", 104, 111, 30, "ink", 700, "head", "middle") + box(284, 74, 104, 54, "edge", 14) + text("1.4", 336, 111, 30, "paper", 700, "head", "middle")
    art += line("M118 58c40 -34 150 -34 196 -4M314 54l-8 -22M314 54l-23 3") + line("M320 146c-46 34 -156 34 -200 4M120 150l8 22M120 150l23 -3", "quiet")
    tile("safe-update", "Safe Update", "goes back by itself if it fails", art)


journey()
journey_narrow()
tiles()
overview()
overview_narrow()
charts()
