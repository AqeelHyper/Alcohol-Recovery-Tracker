"""Writes figure.svg: one group per layer, on an 800 x 1000 canvas."""
import re, sys

def mirror(path):
    """The same path reflected around x = 400."""
    n = [0]
    def f(m):
        n[0] += 1
        v = float(m.group())
        return f"{800 - v:g}" if n[0] % 2 else m.group()
    return re.sub(r"-?\d+(?:\.\d+)?", f, path)

def both(path, attrs):
    return f'<path d="{path}" {attrs}/><path d="{mirror(path)}" {attrs}/>'

# Right half of the outline, top to bottom, then the left half back up.
right = [("C", 460,56, 499,100, 500,166), ("C", 511,168, 512,204, 497,218), ("C", 493,266, 480,300, 452,322),
         ("C", 450,350, 450,374, 470,390), ("C", 508,416, 588,412, 636,448), ("C", 682,484, 690,552, 700,628),
         ("C", 710,716, 734,800, 742,900), ("C", 746,950, 748,980, 750,1010)]
inner = [("L", 672,1010), ("C", 668,920, 654,820, 636,730), ("C", 628,690, 622,650, 616,610),
         ("C", 612,690, 588,740, 584,806), ("C", 582,870, 604,930, 612,1010)]
def outline():
    pts = [(400, 56)]; cmds = right + inner; d = "M400,56 "; seq = []
    cur = (400, 56)
    for c in cmds:
        xs = list(zip(c[1::2], c[2::2])); seq.append((cur, c[0], xs)); cur = xs[-1]
        d += c[0] + " ".join(f"{x},{y}" for x, y in xs) + " "
    d += f"L{800-cur[0]},{cur[1]} "
    for start, k, xs in reversed(seq):
        back = ([*reversed(xs[:-1]), start]) if k == "C" else [start]
        d += k + " ".join(f"{800-x},{y}" for x, y in back) + " "
    return d + "Z"
BODY = outline()

def grad(id, stops, **k):
    a = " ".join(f'{x}="{y}"' for x, y in k.items())
    s = "".join(f'<stop offset="{o}" stop-color="{c}" stop-opacity="{p}"/>' for o, c, p in stops)
    return f'<radialGradient id="{id}" {a}>{s}</radialGradient>'

defs = "".join([
    grad("glass", [(0,"#3E7C8A",.55),(.6,"#24596A",.62),(1,"#174352",.75)], cx=".5", cy=".42", r=".6"),
    grad("skinfill", [(0,"#F7C7A6",.10),(.55,"#F2B48F",.20),(1,"#F6B891",.50)], cx=".5", cy=".42", r=".62"),
    grad("brain", [(0,"#FFD3DA",1),(.55,"#F79CB0",1),(1,"#C9607F",1)], cx=".4", cy=".25", r=".85"),
    grad("heart", [(0,"#FF9A8C",1),(.45,"#EC4B4F",1),(1,"#97182F",1)], cx=".36", cy=".3", r=".85"),
    grad("vein", [(0,"#9FB8FF",1),(1,"#5570C8",1)], cx=".4", cy=".2", r=".9"),
    grad("liver", [(0,"#F0946C",1),(.5,"#C95B3E",1),(1,"#7E2C25",1)], cx=".32", cy=".2", r=".95"),
    grad("stomach", [(0,"#FFDDB8",1),(.5,"#F5AE7C",1),(1,"#C46F4A",1)], cx=".35", cy=".25", r=".9"),
    grad("halo", [(0,"#FFDDA0",.55),(.6,"#FFD28A",.72),(.74,"#FFC582",.5),(.86,"#FFB278",.18),(1,"#FF9E78",0)], cx=".5", cy=".5", r=".5"),
    grad("node", [(0,"#D9FFE6",1),(.5,"#74E0A4",1),(1,"#2F9D6C",1)], cx=".36", cy=".3", r=".8"),
    '<linearGradient id="fade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff"/><stop offset=".86" stop-color="#fff"/><stop offset=".995" stop-color="#000"/></linearGradient>',
    '<mask id="cut" maskUnits="userSpaceOnUse" x="0" y="0" width="800" height="1000"><rect width="800" height="1000" fill="url(#fade)"/></mask>',
    f'<clipPath id="inside"><path d="{BODY}"/></clipPath>',
    '<filter id="b3" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3"/></filter>',
    '<filter id="b8" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="8"/></filter>',
    '<filter id="b18" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="18"/></filter>',
])

# --- body -------------------------------------------------------------------
ribs = "".join(both(f"M{406},{470+i*36} C{450+i*4},{452+i*35} {520+i*4},{470+i*38} {556-abs(i-2)*5},{528+i*36}",
               f'fill="none" stroke="#A9DCE2" stroke-opacity="{.17-.012*i:.3f}" stroke-width="9" stroke-linecap="round"') for i in range(6))
spine = "".join(f'<rect x="{391-i*.5}" y="{352+i*33}" width="{18+i}" height="22" rx="7" fill="#A9DCE2" fill-opacity=".10"/>' for i in range(18))
collar = both("M416,436 C470,420 540,440 610,446", 'fill="none" stroke="#A9DCE2" stroke-opacity=".22" stroke-width="11" stroke-linecap="round"')
body = f'''<g mask="url(#cut)"><path d="{BODY}" fill="url(#glass)"/>
<g clip-path="url(#inside)">{spine}{ribs}{collar}
<path d="M452,322 C436,338 418,346 400,346 C382,346 364,338 348,322" fill="none" stroke="#CFF3F4" stroke-opacity=".38" stroke-width="3" stroke-linecap="round" filter="url(#b3)"/>
<path d="{BODY}" fill="none" stroke="#8FD6DF" stroke-opacity=".5" stroke-width="30" filter="url(#b18)"/>
<path d="{BODY}" fill="none" stroke="#C8F1F3" stroke-opacity=".5" stroke-width="5" filter="url(#b3)"/></g>
<path d="{BODY}" fill="none" stroke="#CFF3F4" stroke-opacity=".45" stroke-width="1.6"/></g>'''

skin = f'''<g mask="url(#cut)"><path d="{BODY}" fill="none" stroke="#FFB58C" stroke-opacity=".5" stroke-width="16" filter="url(#b18)"/>
<path d="{BODY}" fill="url(#skinfill)"/><g clip-path="url(#inside)">
<path d="{BODY}" fill="none" stroke="#FFB68E" stroke-opacity=".85" stroke-width="36" filter="url(#b18)"/>
<path d="{BODY}" fill="none" stroke="#FFE3CF" stroke-opacity=".9" stroke-width="7" filter="url(#b3)"/></g>
<path d="{BODY}" fill="none" stroke="#FFE9DA" stroke-width="2.4"/></g>'''

# --- organs -----------------------------------------------------------------
HEMI = "M404,92 C420,76 446,80 454,92 C474,92 486,110 482,126 C494,140 492,162 480,170 C478,188 460,198 444,194 C432,204 412,202 404,192 Z"
folds = ["M414,104 C426,96 436,104 430,114 C424,124 440,128 448,118","M456,104 C468,106 472,118 462,124 C452,130 458,142 470,138",
         "M412,130 C424,126 430,138 420,146 C410,154 422,164 434,156","M440,140 C452,136 456,150 446,156 C438,162 446,176 458,170",
         "M412,176 C420,170 430,176 428,186","M474,150 C466,152 466,162 472,166"]
def brainlayer():
    s = both(HEMI, 'fill="#FF9DB4" opacity=".55" class="glow" filter="url(#b18)"') + both(HEMI, 'fill="url(#brain)"')
    for f in folds:
        s += both(f, 'fill="none" stroke="#A8415F" stroke-opacity=".75" stroke-width="5" stroke-linecap="round"')
        s += f'<g transform="translate(-1.4,-2.4)">{both(f, "fill=%snone%s stroke=%s#FFE6EA%s stroke-opacity=%s.65%s stroke-width=%s1.8%s stroke-linecap=%sround%s" % (("\"",)*10))}</g>'
    return s + '<path d="M400,90 V196" stroke="#8C3350" stroke-width="4" stroke-opacity=".7" stroke-linecap="round"/>'

LID = "M428,240 C438,256 462,256 474,238"
lashes = ["M436,249 L432,259","M446,253 L445,264","M457,252 L460,263","M467,246 L473,255"]
sleep = both(LID, 'fill="none" stroke="#8EA6FF" stroke-width="14" stroke-opacity=".8" stroke-linecap="round" class="glow" filter="url(#b8)"') \
      + both(LID, 'fill="none" stroke="#C9D4FF" stroke-width="5.5" stroke-linecap="round"') \
      + "".join(both(l, 'fill="none" stroke="#C9D4FF" stroke-width="3.4" stroke-linecap="round"') for l in lashes)

mood = '<circle cx="400" cy="190" r="188" fill="url(#halo)"/>'

HEART = "M398,548 C386,574 392,612 420,640 C438,658 458,668 470,664 C486,640 498,606 492,574 C486,546 462,534 444,542 C430,528 408,530 398,548 Z"
heart = f'''<path d="{HEART}" fill="#FF5A5A" opacity=".6" class="glow" filter="url(#b18)"/>
<path d="M408,560 C398,530 402,508 404,488" fill="none" stroke="url(#vein)" stroke-width="17" stroke-linecap="round"/>
<path d="M430,556 C422,512 436,492 458,498 C476,504 478,520 474,532" fill="none" stroke="#C92F42" stroke-width="19" stroke-linecap="round"/>
<path d="M427,552 C420,514 436,496 456,501" fill="none" stroke="#FF9D92" stroke-opacity=".8" stroke-width="4" stroke-linecap="round"/>
<path d="M438,500 V482 M454,498 V480" stroke="#C92F42" stroke-width="8" stroke-linecap="round"/>
<path d="M446,552 C458,538 474,536 488,526" fill="none" stroke="#6C88DD" stroke-width="13" stroke-linecap="round"/>
<path d="{HEART}" fill="url(#heart)"/>
<path d="M446,548 C440,580 452,620 468,652 M446,578 C458,588 472,590 482,584 M451,606 C440,612 430,610 420,602" fill="none" stroke="#7E1129" stroke-opacity=".6" stroke-width="3.6" stroke-linecap="round"/>
<path d="M406,560 C402,578 406,598 418,614" fill="none" stroke="#FFD2C8" stroke-opacity=".75" stroke-width="6" stroke-linecap="round" filter="url(#b3)"/>'''

LIVER = "M282,726 C278,692 304,668 344,664 C392,658 440,668 472,684 C482,690 478,700 466,706 C438,718 416,730 398,748 C376,770 344,792 314,794 C292,794 284,764 282,726 Z"
liver = f'''<path d="{LIVER}" fill="#E8704A" opacity=".55" class="glow" filter="url(#b18)"/><path d="{LIVER}" fill="url(#liver)"/>
<path d="M396,664 C392,690 396,716 402,742" fill="none" stroke="#5E1C1A" stroke-opacity=".6" stroke-width="4" stroke-linecap="round"/>
<path d="M300,708 C308,690 330,682 368,678" fill="none" stroke="#FFD9C2" stroke-opacity=".75" stroke-width="8" stroke-linecap="round" filter="url(#b3)"/>
<path d="M300,776 C326,778 356,766 382,744" fill="none" stroke="#4E1416" stroke-opacity=".45" stroke-width="8" stroke-linecap="round" filter="url(#b3)"/>'''

STOM = "M452,690 C458,676 470,674 474,688 C500,668 528,690 526,728 C524,772 490,800 450,796 C432,794 424,808 414,806 C404,802 406,784 420,778 C446,772 462,752 458,726 C456,712 450,704 452,690 Z"
colon = "M320,930 C314,890 314,860 322,836 C330,820 350,828 372,832 C410,838 440,836 470,826 C488,820 494,836 490,858 C486,890 488,910 478,934"
coil = "M352,862 C372,848 392,872 412,860 C432,848 452,858 454,872 C452,890 424,878 404,890 C384,900 354,882 350,902 C350,922 384,908 402,918 C424,928 448,904 456,922"
def tube(d, w, dark, mid, light):
    return (f'<path d="{d}" fill="none" stroke="{dark}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>'
            f'<path d="{d}" fill="none" stroke="{mid}" stroke-width="{w*.74}" stroke-linecap="round" stroke-linejoin="round"/>'
            f'<g transform="translate(-1.5,-{w*.17})"><path d="{d}" fill="none" stroke="{light}" stroke-opacity=".7" stroke-width="{w*.2}" stroke-linecap="round" filter="url(#b3)"/></g>')
gut = f'''<g opacity=".5" class="glow" filter="url(#b18)"><path d="{STOM}" fill="#FFB47F"/><path d="{colon}" fill="none" stroke="#FFB47F" stroke-width="26"/></g>
{tube(coil, 19, "#B5614A", "#F3A083", "#FFE0D0")}
<path d="{colon}" fill="none" stroke="#B4653F" stroke-width="28" stroke-linecap="round"/>
<path d="{colon}" fill="none" stroke="#F0A56F" stroke-width="24" stroke-linecap="round" stroke-dasharray="1 17"/>
{tube(colon, 24, "#C9774D", "#F2A872", "#FFE8CF")}
<path d="{colon}" fill="none" stroke="#A9552F" stroke-opacity=".5" stroke-width="22" stroke-dasharray="2.4 17"/>
<path d="{STOM}" fill="url(#stomach)"/>
<path d="M508,702 C518,722 514,752 494,770" fill="none" stroke="#A9552F" stroke-opacity=".4" stroke-width="8" stroke-linecap="round" filter="url(#b3)"/>
<path d="M480,700 C490,712 490,736 480,752" fill="none" stroke="#FFF1DF" stroke-opacity=".8" stroke-width="8" stroke-linecap="round" filter="url(#b3)"/>'''

net = ["M428,340 C434,380 440,410 470,440 C510,464 560,470 590,500", "M590,500 C604,540 610,580 640,640 C664,700 684,760 700,850",
       "M470,440 C452,470 420,470 404,500", "M590,500 C574,560 570,620 556,690 C546,760 548,820 530,900 C520,930 520,950 516,980"]
nodes = [(430,348,8),(438,384,9),(470,440,8),(560,474,8),(588,498,11),(602,530,8),(572,532,7),(648,660,7),(688,790,7),(562,640,7),(548,760,8),(528,900,10),(540,926,7)]
immune = "".join(both(p, 'fill="none" stroke="#6FE3A5" stroke-width="9" stroke-opacity=".35" class="glow" filter="url(#b8)"')+both(p, 'fill="none" stroke="#86EDB4" stroke-width="2.6" stroke-opacity=".9"') for p in net)
for x, y, r in nodes:
    for cx in (x, 800-x):
        immune += f'<circle cx="{cx}" cy="{y}" r="{r*2}" fill="#6FE3A5" opacity=".45" class="glow" filter="url(#b8)"/><ellipse cx="{cx}" cy="{y}" rx="{r}" ry="{r*1.25}" fill="url(#node)"/>'
immune = f'<g mask="url(#cut)">{immune}</g>'

layers = dict(mood=mood, body=body, skin=skin, immune=immune, gut=gut, liver=liver, heart=heart, brain=brainlayer(), sleep=sleep)
out = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 1000" width="800" height="1000"><defs>{defs}</defs>'
out += "".join(f'<g id="{k}">{v}</g>' for k, v in layers.items()) + "</svg>"
open(sys.argv[1], "w").write(out)
