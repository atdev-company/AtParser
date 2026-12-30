"""Separates the menu and the content of screenshots."""
import os
import re

import numpy as np

from . import core, lettering

_ON = os.environ.get("ATPARSER_PIC_PANES", "1")
LEFT = .35
SMALL = 480
TURNS = [t / 2 for t in range(-6, 7) if t]


def _run(mask):
    e=np.flatnonzero(np.diff(np.concatenate(([0],mask.view(np.int8),[0]))))
    if not len(e): return 0,0,0
    s,t=e[0::2],e[1::2]; k=int(np.argmax(t-s))
    return int(t[k]-s[k]),int(s[k]),int(t[k])

def find(im):
    a=np.asarray(im.convert('RGB'),dtype=np.int16); h,w=a.shape[:2]
    if w<300 or h<150: return None
    d=(np.abs(a[:,4:]-a[:,:-4]).max(2)>5)
    lo,hi=int(.08*w),int(.92*w)
    share=d.mean(0); out=[]
    for i in np.flatnonzero(share[lo:hi]>.6)+lo:
        n,y0,y1=_run(d[:,i])
        if n<.65*h or y1<h-max(3,h//100): continue
        L,R=a[y0:y1,i],a[y0:y1,i+4]
        cl,cr=np.median(L,0),np.median(R,0)
        fl=(np.abs(L-cl).max(1)<=5).mean(); fr=(np.abs(R-cr).max(1)<=5).mean()
        if fl<.93 or fr<.93 or np.abs(cl-cr).max()<=5: continue
        out.append((n,i+2,y0))
    if not out: return _rule(a)
    xs=sorted(x for _,x,_ in out)
    groups=[[xs[0]]]
    for x in xs[1:]:
        if x-groups[-1][-1]<=4: groups[-1].append(x)
        else: groups.append([x])
    if len(groups)!=1: return None
    n,x,top=max(out)
    x=int(np.median(groups[0])+.5)
    side=min(x,w-x)
    if not .1*w<=side<=.4*w: return None
    return x,int(top)

def _rule(a):
    h,w=a.shape[:2]
    l,m,r=a[:,:-6],a[:,3:-3],a[:,6:]
    d=(np.abs(m-l).max(2)>5)&(np.abs(m-r).max(2)>5)&(np.abs(l-r).max(2)<=5)
    lo,hi=int(.1*w),int(.9*w); out=[]
    for i in np.flatnonzero(d.mean(0)[lo:hi]>.6)+lo:
        n,y0,y1=_run(d[:,i])
        if n<.65*h or y1<h-max(3,h//100): continue
        L,R=a[y0+3:y1-3,i],a[y0+3:y1-3,i+6]
        cl,cr=np.median(L,0),np.median(R,0)
        if ((np.abs(L-cl).max(1)>5)&(np.abs(R-cr).max(1)>5)).any(): continue
        out.append((i+3,y0))
    if not out or out[-1][0]-out[0][0]>3: return None
    x,top=out[0]
    if not .1*w<=min(x,w-x)<=.4*w: return None
    return int(x),int(top)


def _level(im):
    im = im.convert("RGB")
    small = im if im.width <= SMALL else im.resize((SMALL, round(im.height * SMALL / im.width)))
    if small.width < 300 or small.height < 150:
        return None
    edge = lambda size, turn: round(size * abs(np.sin(np.radians(turn)))) + 2
    good = []
    for turn in TURNS:
        dx, dy = edge(small.height, turn), edge(small.width, turn)
        turned = small.rotate(turn, 3).crop((dx, dy, small.width - dx, small.height - dy))
        if find(turned):
            good.append(turn)
    if not good or max(good) - min(good) > 1.5:
        return None
    turn = good[len(good) // 2]
    dx, dy = edge(im.height, turn), edge(im.width, turn)
    return im.rotate(turn, 3).crop((dx, max(dy // 2, 1), im.width - dx, im.height - max(dy // 2, 1)))


def view(im):
    found = find(im)
    if not found and ((im := _level(im)) is None or not (found := find(im))):
        return None
    x, top = found
    im = im.convert("RGB")
    if x >= im.width / 2:
        return im.crop((0, 0, x, im.height))
    out = im.crop((x, 0, im.width, im.height))
    if top > 4:
        out.paste(im.crop((0, 0, out.width, top)), (0, 0))
    return out


def asks(value):
    return "<picture_text" in value and "<table" not in value.lower()


def _words(value):
    value = re.sub(r"<picture_description>.*?</picture_description>", "", value, flags=re.S | re.I)
    value = re.sub(r"</t[dh]>|<br\s*/?>|</(?:picture_text|figcaption)>", "\n", value, flags=re.I)
    return [words for line in core._TAG.sub("", value).splitlines() if (words := [w for w in line.split() if core.norm(w)])]


def _one(value):
    parts = core.blocks(value)
    if len(parts) < 2 or not lettering.whole(parts[0]) or any(core.kind(b) != "table" or core._FIG.search(b) for b in parts[1:]):
        return value
    return "\n".join([parts[0][:parts[0].rindex("</figure")].rstrip(), *parts[1:], "</figure>"])


def _numbered(value):
    out = {}
    for words in _words(value)[1:]:
        spots = [n for n in {0, len(words) - 1} if re.fullmatch(r"\d{1,2}[.)]?", words[n])]
        if len(spots) == 1 and len(words) > 1:
            number = int(re.sub(r"\D", "", words[spots[0]]))
            if number in out:
                return {}
            out[number] = [w for n, w in enumerate(words) if n != spots[0] and w not in "-*•"]
    return out if len(out) > 2 and sorted(out) == list(range(1, len(out) + 1)) and all(out.values()) else {}


def pair(first, seen):
    a, b = _numbered(first), _numbered(seen)
    if not a or set(a) != set(b):
        return None
    if any({core.norm(w) for w in a[n]} & {core.norm(w) for w in b[n]} for n in a):
        return None
    if not all(len({tuple(row) for row in rows.values()}) == len(rows) for rows in (a, b)):
        return None
    digits = lambda rows: sum(bool(re.search(r"\d", " ".join(row))) for row in rows.values())
    label, held = (a, b) if digits(a) <= digits(b) else (b, a)
    if digits(label) or not digits(held):
        return None
    lines = [" ".join([*label[n], str(n), *held[n]]) for n in sorted(a)]
    every = {core.norm(w) for n in a for w in (*a[n], *b[n], str(n), f"{n}.", f"{n})")}
    rest = [" ".join(words) for words in _words(first) if not all(core.norm(w) in every or not core.norm(w) for w in words)]
    held = re.search(r"(?s)<picture_text>(.*?)</picture_text>", first)
    if not held:
        return None
    title = [held[1].strip().split("\n")[0].strip()]
    if rest and core.norm(rest[0]) == core.norm(title[0]):
        rest = rest[1:]
    return re.sub(r"(?s)<picture_text>.*?</picture_text>", lambda m: "<picture_text>" + "\n".join([*title, *lines, *rest]) + "</picture_text>", first, count=1)


def join(first, seen):
    if not asks(first) or "<picture_text" not in seen:
        return first
    if both := pair(first, seen):
        return both
    held = "".join(core.norm(w) for line in _words(seen) for w in line)
    every = [w for line in _words(first) for w in line]
    if any(core.norm(w) not in held for w in every if len(re.findall(r"\d", w)) >= 2):
        return first
    rest = [words for line in _words(first) if (words := [w for w in line if core.norm(w) not in held])]
    if any(sum(not re.search(r"\d", w) for w in line) >= 2 for line in rest):
        return first
    if sum(len(core.norm(w)) for line in rest for w in line) > LEFT * sum(len(core.norm(w)) for w in every):
        return first
    lines = list(dict.fromkeys(" ".join(line) for line in rest))
    seen = _one(seen)
    if not lines or lettering.whole(seen):
        return lettering._with(seen, lines)
    return seen.replace("</picture_text>", "\n" + "\n".join(lines) + "</picture_text>", 1)
