from functools import lru_cache
from pathlib import Path
import json
import shutil

from PIL import Image, ImageColor, ImageDraw, ImageFilter, ImageFont
from PIL.TiffImagePlugin import IFDRational


DEMO = Path(__file__).resolve().parent
ASSETS = DEMO / "assets"
FONT_DIRS = (
    Path("/System/Library/Fonts"),
    Path("/System/Library/Fonts/Supplemental"),
    Path("/usr/share/fonts/truetype/liberation2"),
    Path("/usr/share/fonts/truetype/dejavu"),
)
FONT_FILES = {
    "sans": ("Arial.ttf", "LiberationSans-Regular.ttf", "DejaVuSans.ttf"),
    "bold": ("Arial Bold.ttf", "LiberationSans-Bold.ttf", "DejaVuSans-Bold.ttf"),
    "serif": ("Baskerville.ttc", "LiberationSerif-Regular.ttf", "DejaVuSerif.ttf"),
    "mono": ("Menlo.ttc", "LiberationMono-Regular.ttf", "DejaVuSansMono.ttf"),
}


@lru_cache
def font(role, size):
    for name in FONT_FILES[role]:
        for root in FONT_DIRS:
            candidate = root / name
            if candidate.is_file():
                return ImageFont.truetype(str(candidate), size)
    return ImageFont.load_default(size=size)


class Card:
    def __init__(self, width, height, background, scale=2):
        self.width = width
        self.height = height
        self.scale = scale
        self.image = Image.new("RGB", (width * scale, height * scale), background)
        self.draw = ImageDraw.Draw(self.image)

    def coords(self, values):
        return tuple(round(value * self.scale) for value in values)

    def rect(self, bounds, fill, radius=0, border=None):
        self.draw.rounded_rectangle(self.coords(bounds), radius * self.scale, fill, border, self.scale)

    def ellipse(self, bounds, fill=None, outline=None, width=1):
        self.draw.ellipse(self.coords(bounds), fill, outline, width * self.scale)

    def line(self, points, fill, width=1):
        self.draw.line(self.coords(points), fill, width * self.scale, joint="curve")

    def poly(self, points, fill):
        self.draw.polygon(self.coords(points), fill)

    def text(self, x, y, value, size, fill, role="sans", anchor="lt", spacing=5):
        face = font(role, size * self.scale)
        for index, line in enumerate(value.splitlines()):
            self.draw.text(self.coords((x, y + index * (size + spacing))), line, fill, face, anchor=anchor)

    def shadow(self, outline, blur, offset=(9, 13)):
        mask = Image.new("L", self.image.size)
        shifted = tuple(value + offset[i % 2] for i, value in enumerate(outline))
        ImageDraw.Draw(mask).polygon(self.coords(shifted), fill=104)
        self.image.paste("#100D0B", mask=mask.filter(ImageFilter.GaussianBlur(blur * self.scale)))

    def shade(self, bounds, stops, shape="rect", shadow=0):
        x1, y1, x2, y2 = self.coords(bounds)
        width, height = x2 - x1, y2 - y1
        mask = Image.new("L", (width, height))
        draw = ImageDraw.Draw(mask)
        if shape == "ellipse":
            draw.ellipse((0, 0, width - 1, height - 1), fill=255)
        elif shape == "arch":
            draw.ellipse((0, 0, width - 1, width - 1), fill=255)
            draw.rectangle((0, width // 2, width - 1, height - 1), fill=255)
        else:
            mask.paste(255, (0, 0, width, height))
        if shadow:
            shadow_mask = Image.new("L", self.image.size)
            shadow_mask.paste(95, (x1 + 9 * self.scale, y1 + 13 * self.scale), mask)
            self.image.paste("#100D0B", mask=shadow_mask.filter(ImageFilter.GaussianBlur(shadow * self.scale)))
        strip = Image.new("RGB", (1, height))
        stops = [(position, ImageColor.getrgb(color)) for position, color in stops]
        pixels = []
        index = 0
        for row in range(height):
            position = row / max(1, height - 1)
            while index + 1 < len(stops) - 1 and position > stops[index + 1][0]:
                index += 1
            start, low = stops[index]
            end, high = stops[index + 1]
            mix = max(0, min(1, (position - start) / (end - start)))
            pixels.append(tuple(round(a + (b - a) * mix) for a, b in zip(low, high)))
        strip.putdata(pixels)
        self.image.paste(strip.resize((width, height)), (x1, y1), mask)

    def save(self, board, filename, palette=False):
        target = ASSETS / board / filename
        target.parent.mkdir(parents=True, exist_ok=True)
        image = self.image.resize((self.width, self.height), Image.Resampling.LANCZOS)
        if palette:
            image = image.quantize(colors=224, dither=Image.Dither.NONE)
        image.save(target, optimize=True)


EDITORIAL = "editorial-objects"


def material_card(title, medium, palette, ink, height):
    c = Card(640, height, palette)
    c.text(42, 43, "ATELIER / MATERIAL STUDIES", 12, ink, "mono")
    c.text(598, 43, medium, 12, ink, "mono", "rt")
    c.line((42, 70, 598, 70), ink)
    c.line((42, height - 128, 598, height - 128), ink)
    c.text(42, height - 101, title, 57, ink, "serif")
    return c


def editorial_pngs():
    c = material_card("Paper weight", "PULP / FOLD", "#E3C9A5", "#42281B", 770)
    c.shadow((112, 191, 406, 148, 512, 214, 512, 463, 222, 519, 112, 451), 23)
    c.poly((112, 191, 406, 148, 512, 214, 512, 463, 222, 519, 112, 451), "#F7E7CB")
    c.poly((113, 191, 220, 263, 221, 518, 113, 450), "#C49A70")
    c.poly((220, 263, 513, 213, 513, 463, 221, 519), "#EED5AE")
    for i in range(1, 13):
        c.line((222, 481 + 3 * i, 512, 426 + 3 * i), "#CAA982")
    c.line((113, 191, 220, 263, 512, 214), "#FEF1D8", 2)
    c.save(EDITORIAL, "paper-weight.png", palette=True)

    c = material_card("Blue hour", "GLASS / OPTIC", "#2349DC", "#F6F1E8", 840)
    c.shade((108, 208, 522, 622), [(0, "#ABBEFF"), (.16, "#5277FE"), (.43, "#2536A9"), (.78, "#0A1757"), (1, "#6585FF")], "ellipse", 18)
    c.shade((159, 258, 472, 571), [(0, "#101D7C"), (.40, "#1E3EB9"), (.82, "#517FFF"), (1, "#B1CEFF")], "ellipse")
    c.shade((198, 298, 431, 531), [(0, "#94A9FF"), (.37, "#4669F2"), (.68, "#253DBF"), (1, "#10194F")], "ellipse")
    for radius in (82, 89, 96, 103):
        c.ellipse((314 - radius, 415 - radius, 314 + radius, 415 + radius), outline="#607DF7")
    c.draw.arc(c.coords((116, 215, 514, 613)), 193, 309, "#DBE4FF", c.scale * 3)
    c.draw.arc(c.coords((165, 264, 466, 565)), 22, 147, "#B5CEFF", c.scale * 2)
    c.save(EDITORIAL, "blue-hour.png", palette=True)

    c = material_card("Clay study", "STONEWARE / RIB", "#B3654F", "#2B160F", 760)
    c.shade((160, 190, 481, 535), [(0, "#D38A67"), (.56, "#8A4837"), (1, "#5B2B23")], "arch", 20)
    for i in range(7):
        x = 166 + i * 44
        inset = abs(i - 3) * 11
        c.shade((x, 194 + inset, x + 42, 529), [(0, "#D89172"), (.52, "#C17459"), (1, "#713729")], "arch")
        c.line((x + 9, 244 + inset, x + 9, 523), "#D88769")
    c.line((160, 537, 481, 537), "#DC9779")
    c.save(EDITORIAL, "clay-study.png", palette=True)

    c = material_card("Night seam", "BASALT / CUT", "#15171B", "#DFDDD6", 820)
    c.shadow((135, 263, 311, 176, 497, 250, 497, 505, 323, 599, 135, 511), 21)
    c.poly((135, 263, 311, 176, 497, 250, 323, 340), "#62676A")
    c.poly((135, 263, 323, 340, 323, 599, 135, 511), "#32363D")
    c.poly((323, 340, 497, 250, 497, 505, 323, 599), "#22252A")
    c.line((135, 263, 323, 340, 497, 250), "#878983", 2)
    c.line((323, 340, 323, 599), "#A0A299")
    c.poly((135, 347, 323, 432, 497, 344, 497, 371, 323, 462, 135, 373), "#181A1E")
    c.line((135, 347, 323, 432, 497, 344), "#B7B9AD")
    c.save(EDITORIAL, "night-seam.png", palette=True)

    c = material_card("Kiln signal", "ENAMEL / DIAL", "#E4482C", "#31170E", 790)
    c.shade((121, 182, 510, 571), [(0, "#FF9A69"), (.34, "#F86A42"), (.73, "#A62616"), (1, "#771B14")], "ellipse", 20)
    c.shade((148, 209, 483, 544), [(0, "#822319"), (.21, "#CA3924"), (.72, "#F9744B"), (1, "#FFA574")], "ellipse")
    c.ellipse((174, 235, 456, 517), "#EB5435")
    c.ellipse((209, 270, 421, 482), outline="#662013", width=2)
    c.draw.arc(c.coords((198, 259, 432, 493)), 68, 318, "#FAB190", c.scale * 7)
    c.line((315, 376, 385, 315), "#391A13", 12)
    c.ellipse((301, 362, 329, 390), "#391A13")
    c.save(EDITORIAL, "kiln-signal.png", palette=True)

    c = material_card("Chalk cast", "PLASTER / FOLD", "#EEECE5", "#45443D", 780)
    c.shadow((125, 204, 407, 157, 515, 234, 515, 480, 230, 533, 125, 459), 22)
    c.poly((125, 204, 407, 157, 515, 234, 515, 480, 230, 533, 125, 459), "#F5F4EE")
    c.poly((125, 204, 230, 278, 230, 533, 125, 459), "#ACA89C")
    c.poly((230, 278, 515, 234, 515, 480, 230, 533), "#D5D2C8")
    c.poly((230, 278, 515, 234, 515, 278, 230, 328), "#E8E6DF")
    c.line((125, 204, 230, 278, 515, 234), "#FFFFFF", 2)
    for i in range(7):
        c.line((230, 491 + 5 * i, 515, 439 + 5 * i), "#C2BEB2")
    c.save(EDITORIAL, "chalk-cast.png", palette=True)


def svg_lettering(value, x, y, size, role, align="left"):
    scale = 2
    face = font(role, size * scale)
    left, top, right, bottom = face.getbbox(value, anchor="lt")
    mask = Image.new("1", (right - left, bottom - top))
    ImageDraw.Draw(mask).text((-left, -top), value, font=face, fill=1, anchor="lt")
    width, height = mask.size
    if align == "right":
        x -= width / scale
    segments = []
    pixels = mask.load()
    for row in range(height):
        start = 0
        while start < width:
            if not pixels[start, row]:
                start += 1
                continue
            end = start + 1
            while end < width and pixels[end, row]:
                end += 1
            length = (end - start) / scale
            segments.append(f"M{x + start / scale:g} {y + row / scale:g}h{length:g}v.5h-{length:g}Z")
            start = end
    return "".join(segments)


def editorial_svg(filename, height, title, medium, paper, ink, illustration):
    target = ASSETS / EDITORIAL / filename
    lettering = (
        svg_lettering("ATELIER / MATERIAL STUDIES", 42, 43, 12, "mono"),
        svg_lettering(medium, 598, 43, 12, "mono", "right"),
        svg_lettering(title, 42, height - 101, 57, "serif"),
    )
    paths = "".join(f'<path d="{path}"/>' for path in lettering)
    target.write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" width="640" height="{height}" viewBox="0 0 640 {height}" role="img">\n'
        f'<title>{title}</title><desc>Atelier Material Studies. {medium}.</desc>\n'
        f'<rect width="640" height="{height}" fill="{paper}"/>\n'
        f'<path d="M42 70H598M42 {height - 128}H598" stroke="{ink}"/>\n'
        f'{illustration}\n'
        f'<g fill="{ink}">{paths}</g>\n'
        '</svg>\n',
        encoding="utf-8",
    )


def editorial_svgs():
    editorial_svg("reed-panel.svg", 800, "Reed panel", "FIBER / WEAVE", "#889782", "#252F28", """
<defs>
  <linearGradient id="reed" x1="0" x2="1" y1="0" y2="1" gradientUnits="objectBoundingBox">
    <stop stop-color="#D5D9AE"/><stop offset=".46" stop-color="#A6AE83"/><stop offset="1" stop-color="#505E4A"/>
  </linearGradient>
</defs>
<path d="M144 249l275-63 103 92v242l-266 66-113-86Z" fill="#596A58"/>
<path d="M120 222l278-63 101 89v241l-272 65-107-86Z" fill="#334C42"/>
<path d="M120 222l278-63 101 89-272 65Z" fill="#BCC6A1"/>
<path d="M227 313l272-65v241l-272 65Z" fill="url(#reed)"/>
<path d="M120 222l107 91v241l-107-86Z" fill="#596C56"/>
<path d="M227 331l272-65m-272 89 272-65m-272 89 272-65m-272 89 272-65m-272 89 272-65m-272 89 272-65m-272 89 272-65m-272 89 272-65m-272 89 272-65" stroke="#485D4C" stroke-width="3"/>
<path d="M253 309v234m30-241v234m30-241v234m30-241v234m30-241v234m30-241v234m30-241v234m30-241v234" stroke="#D8E0B5" stroke-width="9" opacity=".65"/>
<path d="M120 222l107 91 272-65" fill="none" stroke="#E2E5C0" stroke-width="2"/>
""".strip())

    editorial_svg("silver-gel.svg", 748, "Silver gel", "ALLOY / STRIP", "#B9C2C9", "#222A35", """
<defs>
  <linearGradient id="metal" x1="105" x2="505" y1="210" y2="484" gradientUnits="userSpaceOnUse">
    <stop stop-color="#566773"/><stop offset=".2" stop-color="#EDF7FB"/><stop offset=".33" stop-color="#8898A7"/>
    <stop offset=".48" stop-color="#383F4B"/><stop offset=".67" stop-color="#C6D6E1"/><stop offset=".81" stop-color="#F7F7F0"/>
    <stop offset="1" stop-color="#515F6E"/>
  </linearGradient>
</defs>
<path d="M139 464c0-73 129-78 129-141s-57-63-57-106c0-64 97-89 169-55 89 42 139 154 123 246-18 105-214 139-313 99-31-12-51-23-51-43Z" fill="#85939E"/>
<path d="M123 446c0-73 129-78 129-141s-57-63-57-106c0-64 97-89 169-55 89 42 139 154 123 246-18 105-214 139-313 99-31-12-51-23-51-43Z" fill="url(#metal)" stroke="#F2F6F8" stroke-width="2"/>
<path d="M151 446c18-38 130-57 135-132 4-52-55-81-49-116 6-38 59-54 108-29 73 37 111 130 101 206-12 83-195 113-272 81" fill="none" stroke="#F8F9F3" stroke-width="2" opacity=".73"/>
<path d="M167 455c69 26 216 6 246-65 32-75-15-175-78-200" fill="none" stroke="#2C3946" stroke-width="2"/>
""".strip())


MOBILE = "mobile-onboarding-flow"
PAPER = "#F4F1E8"
GREEN = "#233931"
MUTED = "#575F52"
RULE = "#D4D4C5"
TINT = "#DCE7C9"


def fieldnote_mark(c, x, y, color, size=18):
    c.ellipse((x, y, x + size, y + size), outline=color, width=2)
    c.line((x + size * .22, y + size * .77, x + size * .76, y + size * .23), color, 2)
    c.line((x + size * .51, y + size * .49, x + size * .51, y + size * .18), color, 2)


def phone(step, heading, description, action, secondary=""):
    c = Card(390, 790, PAPER)
    c.text(27, 22, "9:41", 12, GREEN, "bold")
    for i in range(4):
        c.rect((313 + i * 4, 30 - 2 * i, 315 + i * 4, 31), GREEN, 1)
    c.rect((341, 23, 360, 32), PAPER, 3, GREEN)
    c.rect((343, 25, 357, 30), GREEN, 1)
    c.rect((165, 776, 225, 780), GREEN, 2)
    fieldnote_mark(c, 27, 61, GREEN)
    c.text(52, 62, "Fieldnote", 19, GREEN, "bold")
    for i in range(5):
        x = 301 + i * 13
        c.rect((x, 69, x + 8, 72), GREEN if i <= step else RULE, 2)
    c.text(27, 116, heading, 46, GREEN, "serif", spacing=0)
    c.text(29, 232, description, 15, MUTED, spacing=5)
    c.rect((27, 677, 363, 731), GREEN, 27)
    c.text(195, 705, action, 15, PAPER, "bold", "mm")
    if secondary:
        c.text(195, 749, secondary, 12, MUTED, "sans", "mt")
    return c


def miniature(c, x, y, width, height, paper, earth, detail):
    c.rect((x, y, x + width, y + height), paper, 10)
    c.poly((x + 3, y + height * .55, x + width * .40, y + height * .25,
            x + width - 3, y + height * .77, x + width - 3, y + height - 8,
            x + 3, y + height - 8), earth)
    c.ellipse((x + width * .62, y + height * .18, x + width * .81, y + height * .18 + width * .19), detail)


def onboarding():
    c = phone(0, "A place for\nwhat you notice.", "Collect the things you want to come back to.", "Get started")
    c.rect((27, 292, 363, 639), GREEN, 18)
    for inset in (0, 12, 24, 36, 48):
        c.ellipse((64 + inset, 319 + inset, 327 - inset, 582 - inset), outline="#607760")
    c.poly((83, 530, 222, 384, 300, 433, 161, 579), "#CCD7B1")
    c.poly((83, 530, 161, 579, 161, 600, 83, 552), "#838E74")
    c.poly((161, 579, 300, 433, 300, 453, 161, 600), "#A7B68D")
    c.line((134, 537, 247, 419), "#233931", 2)
    c.line((151, 549, 265, 430), "#233931", 2)
    fieldnote_mark(c, 174, 461, GREEN, 29)
    c.save(MOBILE, "welcome.png")

    c = phone(1, "Make it\nyours.", "Choose the handle people will use to find you.", "Claim handle", "Change it later in Settings")
    c.text(29, 310, "Your handle", 14, GREEN, "bold")
    c.rect((27, 340, 363, 406), "#FFFEF7", 13, GREEN)
    c.text(44, 361, "@", 23, MUTED, "mono")
    c.text(68, 361, "fern", 23, GREEN, "mono")
    c.line((127, 355, 127, 388), GREEN)
    c.ellipse((329, 367, 347, 385), TINT)
    c.line((333, 376, 337, 380, 343, 372), GREEN, 2)
    c.text(30, 420, "Available", 14, GREEN, "bold")
    c.text(30, 461, "PROFILE LINK", 10, MUTED, "mono")
    c.text(30, 487, "fieldnote.example/fern", 15, GREEN, "mono")
    c.save(MOBILE, "handle-claim.png")

    c = phone(2, "Set the\nmood.", "Pick how your library feels when you open it.", "Continue")
    for x, label, selected in ((27, "Paper", True), (201, "Night", False)):
        c.rect((x, 316, x + 162, 574), "#FFFEF7" if selected else "#EAE9E0", 14, GREEN if selected else RULE)
        c.rect((x + 12, 328, x + 150, 525), PAPER if selected else GREEN, 9)
        miniature(c, x + 24, 345, 60, 70, "#CBD2B5", "#778B64", "#F6DAA0")
        miniature(c, x + 89, 345, 47, 100, "#D9AD94", "#9C6853", "#F3D2A5")
        miniature(c, x + 24, 422, 60, 88, "#DACBA7", "#8B7E60", "#F4E7C9")
        miniature(c, x + 89, 452, 47, 58, "#ADBCB1", "#677C74", "#E3E9D9")
        c.text(x + 14, 546, label, 14, GREEN, "bold")
        c.ellipse((x + 131, 543, x + 144, 556), GREEN if selected else None, GREEN)
        if selected:
            c.ellipse((x + 135, 547, x + 140, 552), PAPER)
    c.save(MOBILE, "theme-pick.png")

    c = phone(3, "Bring your\nsaves.", "Start with a few things you’ve already kept.", "Import saves", "Skip for now")
    entries = (("Photos", "Select images from your device"), ("Web links", "Paste links to things you saved"), ("Files", "Choose an exported folder"))
    for index, (label, caption) in enumerate(entries):
        y = 304 + index * 100
        c.rect((27, y, 363, y + 83), "#FFFEF7", 12, RULE)
        c.rect((40, y + 20, 82, y + 62), TINT, 9)
        if index == 0:
            c.rect((50, y + 31, 72, y + 51), None, 3, GREEN)
            c.line((52, y + 48, 58, y + 40, 63, y + 44, 70, y + 37), GREEN)
        elif index == 1:
            c.rect((50, y + 37, 66, y + 46), None, 4, GREEN)
            c.rect((57, y + 34, 73, y + 43), None, 4, GREEN)
        else:
            c.line((48, y + 48, 48, y + 34, 58, y + 34, 62, y + 39, 73, y + 39, 73, y + 48, 48, y + 48), GREEN)
        c.text(95, y + 22, label, 16, GREEN, "bold")
        c.text(95, y + 46, caption, 12, MUTED)
        c.line((333, y + 36, 339, y + 42, 333, y + 48), GREEN)
    c.save(MOBILE, "import-saves.png")

    c = phone(4, "You’re ready\nto collect.", "Your first board is ready to make your own.", "Open my library")
    c.rect((27, 294, 363, 638), "#E5E9D7", 18, RULE)
    c.text(45, 316, "First finds", 19, GREEN, "bold")
    c.text(344, 319, "3 SAVES", 10, MUTED, "mono", "rt")
    miniature(c, 45, 356, 139, 143, "#C5CCAB", "#728360", "#F3D69A")
    miniature(c, 194, 356, 151, 223, "#DDB49D", "#A06B50", "#F3D2AA")
    miniature(c, 45, 509, 139, 110, "#ADBDB4", "#667F74", "#D9E5DB")
    c.save(MOBILE, "ready.png")


MONO = "mono-design-system"


def specimen(title, description, height, colors, dark=False):
    paper = colors["ink"] if dark else colors["paper"]
    ink = colors["paper"] if dark else colors["ink"]
    muted = "#ADAEB3" if dark else colors["muted"]
    edge = "#414247" if dark else colors["hairline"]
    c = Card(640, height, paper)
    c.text(35, 33, "MONO / COMPONENT LIBRARY", 11, muted, "mono")
    c.line((35, 62, 605, 62), edge)
    c.text(34, 92, title, 47, ink, "bold")
    c.text(37, 157, description, 15, muted)
    c.line((35, 195, 605, 195), edge)
    return c


def specimens():
    tokens = json.loads((DEMO / "styleguides" / "mono.json").read_text(encoding="utf-8"))
    color = tokens["colors"]
    c = specimen("Typography Scale", "A compact hierarchy for dense working surfaces.", 705, color)
    for (name, token), phrase, y in zip(
        tokens["type_scale"].items(), ("The workbench", "Open a project", "Changes saved just now.", "build complete / 04:36"), (236, 363, 466, 555),
    ):
        label = f"{name.upper()} / {token['size']}–{token['line_height']}"
        c.text(38, y, label, 11, color["muted"], "mono")
        face = "mono" if name == "code" else "bold" if token["weight"] >= 600 else "sans"
        c.text(37, y + 29, phrase, token["size"], color["ink"], face)
        c.line((37, y + token["size"] + 44, 603, y + token["size"] + 44), color["hairline"])
    c.save(MONO, "typography-scale.png")

    c = specimen("Surface Tokens", "Neutral layers with a single high-visibility action color.", 693, color)
    for i, (role, hex_value) in enumerate(color.items()):
        x, y = 36 + (i % 3) * 193, 231 + (i // 3) * 193
        c.rect((x, y, x + 182, y + 116), hex_value, tokens["radii"]["control"], color["hairline"])
        c.text(x, y + 132, role.title(), 17, color["ink"], "bold")
        c.text(x, y + 159, hex_value.upper(), 12, color["muted"], "mono")
    c.save(MONO, "surface-tokens.png")

    c = specimen("Command Bar", "Find a command and act without leaving the workbench.", 690, color, dark=True)
    c.rect((35, 239, 605, 601), "#25262A", tokens["radii"]["panel"], "#414247")
    c.ellipse((58, 269, 75, 286), outline="#BFC2CA", width=2)
    c.line((72, 284, 81, 293), "#BFC2CA", 2)
    c.text(97, 270, "Search commands…", 23, "#EAEAE9")
    c.rect((545, 265, 576, 290), "#303136", 5, "#4D4E54")
    c.text(561, 278, "ESC", 9, "#D6D9DC", "mono", "mm")
    c.line((53, 314, 588, 314), "#414247")
    c.text(59, 339, "RECENT", 11, "#C0C1C5", "mono")
    for i, (label, key) in enumerate((("New board", "⌘ N"), ("Open library", "⌘ L"), ("Switch theme", "⌘ T"))):
        y = 369 + i * 62
        if i == 0:
            c.rect((51, y, 589, y + 49), "#3D3F38", 9)
            c.rect((51, y + 10, 54, y + 39), color["primary"], 1)
        c.text(66, y + 17, label, 17, "#F2F2EF", "bold" if i == 0 else "sans")
        c.text(572, y + 18, key, 13, "#D6D7CC", "mono", "rt")
    c.line((53, 557, 588, 557), "#414247")
    c.text(62, 575, "↑ ↓  Move", 11, "#BFC2CA", "mono")
    c.text(571, 575, "↵  Run", 11, "#BFC2CA", "mono", "rt")
    c.save(MONO, "command-bar.png")

    c = specimen("Masonry Card", "The image leads. Metadata sits below the media.", 794, color)
    c.rect((48, 241, 592, 703), color["surface"], tokens["radii"]["panel"], color["hairline"])
    c.rect((63, 256, 577, 610), "#D5DACE", tokens["radii"]["control"])
    for i in range(10):
        x = 111 + i * 33
        c.poly((x, 536, x + 115, 316, x + 144, 329, x + 29, 550), "#6E7F6D")
        c.line((x, 536, x + 115, 316), "#E8EAE1", 2)
    c.text(69, 637, "Alpine louvers", 22, color["ink"], "bold")
    c.text(70, 673, "EXTERIOR STUDIES", 11, color["muted"], "mono")
    for i, swatch in enumerate(("#354639", "#6E7F6D", "#A8B1A1", "#D5DACE")):
        x = 493 + i * 19
        c.ellipse((x, 643, x + 12, 655), swatch)
    c.save(MONO, "masonry-card.png")


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def migration_fixtures():
    migrations = DEMO / "migrations"
    library = migrations / "sample.library"
    material_id = "LYQ7M1ATELIER"
    glass_id = "LYQ7M2OPTICSX"
    print_id = "LYQ7M3PRINTXX"
    timestamp = 1751328000000
    write_json(library / "metadata.json", {
        "folders": [
            {"id": material_id, "name": "Material Studies", "children": [
                {"id": glass_id, "name": "Glass", "children": []},
            ]},
            {"id": print_id, "name": "Print References", "children": []},
        ],
        "smartFolders": [],
        "tagsGroups": [{"id": "LYQ7M4FINISHX", "name": "Finish", "tags": ["translucent", "matte"]}],
        "modificationTime": timestamp,
    })
    studies = (
        ("LYQ7M5BLUEHRX", "blue-hour.png", "Blue Hour", [glass_id], ["cobalt", "translucent"],
         "The rim holds the light after the center has gone dark."),
        ("LYQ7M6PAPERWX", "paper-weight.png", "Paper Weight", [print_id, material_id], ["paper", "matte"],
         "The folded edge gives this small volume its weight."),
        ("LYQ7M7CLAYSX", "clay-study.png", "Clay Study", [material_id], ["terracotta", "matte"],
         "A repeated rib catches a narrow line of afternoon light."),
    )
    for item_id, filename, name, folders, tags, annotation in studies:
        source = ASSETS / EDITORIAL / filename
        item_dir = library / "images" / f"{item_id}.info"
        with Image.open(source) as image:
            width, height = image.size
        write_json(item_dir / "metadata.json", {
            "id": item_id, "name": name, "ext": "png", "size": source.stat().st_size,
            "width": width, "height": height, "folders": folders, "tags": tags,
            "annotation": annotation, "url": f"https://atelier.example/studies/{source.stem}",
            "isDeleted": False, "modificationTime": timestamp, "lastModified": timestamp,
        })
        shutil.copyfile(source, item_dir / f"{name}.png")

    (migrations / "bookmarks.html").write_text("""<!DOCTYPE NETSCAPE-Bookmark-file-1>
<META HTTP-EQUIV="Content-Type" CONTENT="text/html; charset=UTF-8">
<TITLE>Studio Bookmarks</TITLE>
<H1>Studio Bookmarks</H1>
<DL><p>
    <DT><H3 ADD_DATE="1751328000">Studio References</H3>
    <DL><p>
        <DT><H3 ADD_DATE="1751328000">Architecture</H3>
        <DL><p>
            <DT><A HREF="https://fieldnotes.example/rooms?light=north&amp;season=winter" ADD_DATE="1751328000" TAGS="daylight,interiors">Rooms &amp; Light</A>
            <DT><A HREF="https://fieldnotes.example/courtyards" ADD_DATE="1751328000">Courtyard Studies</A>
        </DL><p>
        <DT><H3 ADD_DATE="1751328000">Typography</H3>
        <DL><p>
            <DT><A HREF="https://type.example/specimens" ADD_DATE="1751328000" TAGS="type">Quiet Specimens</A>
        </DL><p>
    </DL><p>
</DL><p>
""", encoding="utf-8")


def camera_migrations():
    migrations = DEMO / "migrations"
    assets = "sample.library/images"
    blue = f"{assets}/LYQ7M5BLUEHRX.info/Blue Hour.png"
    paper = f"{assets}/LYQ7M6PAPERWX.info/Paper Weight.png"
    clay = f"{assets}/LYQ7M7CLAYSX.info/Clay Study.png"
    editor = {"id": 10281, "slug": "atelier-notebook", "full_name": "Atelier Notebook"}
    write_json(migrations / "arena-channel.json", {
        "id": 540128,
        "slug": "edges-of-daylight",
        "title": "Edges of Daylight",
        "status": "public",
        "length": 4,
        "user": editor,
        "contents": [
            {
                "id": 824701, "class": "Image", "position": 1, "title": "Blue Hour",
                "description": "The last light settles at the rim of a cobalt lens.",
                "image": {"original": {"url": blue, "content_type": "image/png"}},
                "source": {"url": "https://atelier.example/studies/blue-hour"},
                "user": editor,
            },
            {
                "id": 824702, "class": "Image", "position": 2, "title": "Paper Weight",
                "image": {"original": {"url": paper, "content_type": "image/png"}},
                "user": editor,
            },
            {
                "id": 824703, "class": "Text", "position": 3, "title": "Working note",
                "content": "Place the translucent and opaque studies side by side. Compare where their edges disappear.",
                "user": editor,
            },
            {
                "id": 824704, "class": "Link", "position": 4, "title": "Courtyard Studies",
                "description": "A reference for the way full sun breaks along the sides of a courtyard.",
                "source": {"url": "https://fieldnotes.example/courtyards", "title": "Courtyard Studies"},
                "user": editor,
            },
        ],
    })
    (migrations / "moodboard.md").write_text(f"""# Material and Light

## Folded Surfaces

![Paper Weight](<{paper}>)

> The folded edge gives the paper its weight.
> — Atelier Notebook

## Fired Surfaces

![Clay Study](<{clay}>)

> A repeated rib catches a narrow line of afternoon light. — Materials Desk
""", encoding="utf-8")

    exif = Image.Exif()
    exif[0x010F] = "Leica Camera AG"
    exif[0x0110] = "Leica Q3"
    exif[0x8769] = {
        0x829D: IFDRational(2, 1),
        0x8827: 200,
        0x9003: "2025:07:01 12:00:00",
        0x920A: IFDRational(28, 1),
        0xA434: "Summilux 28mm f/1.7",
    }
    zero = (IFDRational(0, 1),) * 3
    exif[0x8825] = {0: b"\x02\x03\x00\x00", 1: "N", 2: zero, 3: "E", 4: zero}
    with Image.open(ASSETS / EDITORIAL / "paper-weight.png") as original:
        image = original.convert("RGB").crop((40, 148, 600, 568)).resize((320, 240), Image.Resampling.LANCZOS)
        image.save(migrations / "camera-study.jpg", quality=84, subsampling=0, exif=exif)


def quote_fixtures():
    quotes = (
        (EDITORIAL, "Atelier Notebook", "A room gathers its character at the edges of the light.", "architecture"),
        (EDITORIAL, "Atelier Notebook", "Follow the fold and you can read how the paper was made.", "materials"),
        (MONO, "Mono Notebook", "A little space around a word gives it time to be read.", "typography"),
        (MONO, "Mono Notebook", "The measure of a line sets the pace of the page.", "typography"),
    )
    write_json(DEMO / "notes" / "quotes.json", [
        {"board": board, "text": quote, "author": author, "section": "Notebook", "tags": ["editorial", tag]}
        for board, author, quote, tag in quotes
    ])


def feed_fixture():
    migrations = DEMO / "migrations"
    image = migrations / "camera-study.jpg"
    (migrations / "feed.xml").write_text(f"""<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <id>https://atelier.example/notebook/feed.xml</id>
  <title>Atelier Notebook</title>
  <updated>2025-07-01T12:00:00Z</updated>
  <author><name>Atelier Notebook</name></author>
  <link rel="self" href="https://atelier.example/notebook/feed.xml"/>
  <entry>
    <id>https://atelier.example/notebook/contact-sheet</id>
    <title>Paper Weight Contact Sheet</title>
    <updated>2025-07-01T12:00:00Z</updated>
    <author><name>Materials Desk</name></author>
    <link rel="alternate" href="https://atelier.example/notebook/contact-sheet"/>
    <link rel="enclosure" href="{image.name}" type="image/jpeg" length="{image.stat().st_size}"/>
    <summary>Compare the grain at the fold &amp; the flat edge.</summary>
  </entry>
  <entry>
    <id>https://atelier.example/notebook/late-light</id>
    <title>Late Light</title>
    <updated>2025-06-30T17:30:00Z</updated>
    <link rel="alternate" href="https://atelier.example/notebook/late-light"/>
    <summary>Keep the narrow band of afternoon light in the frame.</summary>
  </entry>
</feed>
""", encoding="utf-8")


if __name__ == "__main__":
    editorial_pngs()
    editorial_svgs()
    onboarding()
    specimens()
    migration_fixtures()
    camera_migrations()
    quote_fixtures()
    feed_fixture()
