"""Measures the lettering of a picture before it is read."""
import numpy as np
from PIL import ImageFilter

FEW = 6
MANY = 20
FIRST = .4
LONG = 1800


def parts(ink):
    h, w = ink.shape
    edge = np.diff(np.pad(ink, ((0, 0), (1, 1))).astype(np.int8), axis=1)
    row, start = np.nonzero(edge == 1)
    end = np.nonzero(edge == -1)[1]
    n = len(row)
    if not n:
        none = np.zeros(0, int)
        return (none,) * 5, (none, row, start, end)
    step = w + 2
    first = np.searchsorted(row * step + end, (row + 1) * step + start, "left")
    last = np.searchsorted(row * step + start, (row + 1) * step + end, "right")
    count = np.maximum(last - first, 0)
    a = np.repeat(np.arange(n), count)
    b = np.arange(count.sum()) - np.repeat(np.cumsum(count) - count, count) + np.repeat(first, count)
    label = np.arange(n)
    while True:
        low = np.minimum(label[a], label[b])
        new = label.copy()
        np.minimum.at(new, label[a], low)
        np.minimum.at(new, label[b], low)
        while (new != new[new]).any():
            new = new[new]
        if (new == label).all():
            break
        label = new
    _, part = np.unique(label, return_inverse=True)
    k = part.max() + 1
    top, foot, left, right = np.full(k, h), np.zeros(k, int), np.full(k, w), np.zeros(k, int)
    np.minimum.at(top, part, row)
    np.maximum.at(foot, part, row + 1)
    np.minimum.at(left, part, start)
    np.maximum.at(right, part, end)
    return (top, foot, left, right, np.bincount(part, end - start, k).astype(int)), (part, row, start, end)


def _ink(gray):
    return np.abs(np.asarray(gray).astype(np.int16) - np.asarray(gray.filter(ImageFilter.BoxBlur(15))).astype(np.int16)) > 40


def _smaller(image, side):
    k = side / max(image.size)
    return image.resize([max(8, round(v * k)) for v in image.size], 4) if k < 1 else image


def _shapes(image):
    (top, foot, left, right, _), _ = parts(_ink(image.convert("L")))
    high, wide = foot - top, right - left
    some = (high >= 5) & (high <= 80) & (wide <= 2.5 * high) & (wide >= .15 * high)
    return top[some], foot[some], left[some], right[some]


def height(image):
    top, foot, _, _ = _shapes(image)
    return float(np.median(foot - top)) if len(top) >= FEW else 0.


def count(image):
    gray = image.convert("L")
    gray.thumbnail((LONG, LONG))
    return len(_shapes(gray)[0])


def below_first_line(image):
    top, foot, _, _ = _shapes(image)
    if len(top) < FEW:
        return None
    cut = int(np.sort(foot)[len(foot) // 20] + np.median(foot - top) / 2) + 2
    return image.crop((0, cut, image.width, image.height)) if cut <= FIRST * image.height else None


def _lines(middle, high):
    lines, last = [], []
    for i in np.argsort(middle, kind="stable").tolist():
        if last and middle[i] - np.mean(last[-12:]) > .45 * high:
            last = []
        if not last:
            lines.append([])
        lines[-1].append(i)
        last.append(middle[i])
    return lines


def _pieces(image):
    top, foot, left, right = _shapes(image)
    if len(top) < FEW:
        return 0., []
    high, lines = float(np.median(foot - top)), []
    for line in _lines((top + foot) / 2, high):
        found = []
        for i in sorted(line, key=left.__getitem__):
            if found and left[i] - found[-1][1] <= 1.2 * high:
                found[-1][1] = max(found[-1][1], right[i])
            else:
                found.append([left[i], right[i]])
        if sum(b - a for a, b in found) >= high:
            lines.append(found)
    return high, lines


def table_lines(image):
    high, lines = _pieces(image)
    several = sum(len(line) > 1 for line in lines)
    if several < max(2, len(lines) / 2):
        return 0
    ends = np.array([(a, b, (a + b) / 2) for line in lines for a, b in line])
    places, held, every = 0, 0, len(ends)
    while len(ends):
        most = ()
        for v in ends.T:
            order = np.argsort(v, kind="stable")
            count = np.searchsorted(v[order], v[order] + .8 * high, "right") - np.arange(len(v))
            if count.max() > len(most):
                i = count.argmax()
                most = order[i:i + count[i]]
        if len(most) < max(3, several / 2):
            break
        places, held, ends = places + 1, held + len(most), np.delete(ends, most, axis=0)
    return len(lines) if places >= 3 and held >= .6 * every else 0


def columns(image):
    found = _letters(image)
    return _columns(*found) if found else (0., 0, 0, 0)


def _letters(image):
    gray = _smaller(image.convert("L"), 1600)
    for last in (False, True):
        (top, foot, left, right, area), _ = parts(_ink(gray))
        high, wide = foot - top, right - left
        some = (high >= 5) & (high <= 80) & (wide <= 12 * high)
        if some.sum() < MANY:
            return None
        size = float(np.median(high[some]))
        if last or size <= 14:
            break
        gray = gray.resize([max(8, round(v * 12 / size)) for v in gray.size], 4)
    usual = np.median(np.repeat(high[some], wide[some]))
    letter = (high >= .5 * size) & (high <= 2.4 * size) & (wide <= 12 * size)
    large = (high > 1.8 * usual) & (high <= 12 * size) & (wide <= 12 * high) & (area >= .2 * wide * high)
    middle = ((top + foot) / 2)[letter & ~large]
    for h, t, f in zip(high[large], top[large], foot[large]):
        beside = (np.abs(foot[large] - f) <= .15 * h) & (np.abs(high[large] - h) <= .15 * h)
        if wide[large][beside].sum() >= 2 * h and ((middle > t) & (middle < f)).sum() <= 2:
            return None
    return left[letter], right[letter], top[letter], foot[letter], size


def _columns(left, right, top, foot, size):
    if len(left) < MANY:
        return 0., 0, 0, 0
    x, span = (left + right) / 2, max(1., float(right.max() - left.min()))
    slopes = np.arange(0, .03, max(.001, .5 / span))
    slopes = np.concatenate([slopes, -slopes[1:]])
    rows = [np.round(foot - s * x).astype(int) for s in slopes]
    full = np.array([(np.bincount(r - r.min()).astype(float) ** 2).sum() for r in rows])
    slope = slopes[full.argmax()] if full.max() > 1.1 * full[0] else 0.
    x, y = x + slope * (top + foot) / 2, foot - slope * x
    order = np.argsort(y)
    line = np.empty(len(y), int)
    line[order] = np.cumsum(np.diff(y[order], prepend=y[order[0]]) > .45 * size)
    letters = np.bincount(line)
    in_line, count = letters[line] >= 3, int((letters >= 3).sum())
    if in_line.sum() < MANY or count < 3:
        return 0., 0, 0, 0
    some = np.flatnonzero(in_line)[::1 + in_line.sum() // 800]
    x, wide, line = x[some], (right - left)[some], np.unique(line[some], return_inverse=True)[1]
    f = np.arange(1 / (1.75 * size), 1 / max(3., .6 * size), .25 / span)[:, None]
    place = np.exp(2j * np.pi * (f * x - (np.maximum(1, np.ceil(f * wide - .1)) - 1) / 2))
    whole = float(np.abs(place.mean(1)).max())
    for first, last in ((1, 0), (0, 1), (1, 1)) if whole < .9 else ():
        rest = (line >= first) & (line <= line.max() - last)
        if line.max() + 1 - first - last >= 3 and rest.mean() >= .6 and (fit := float(np.abs(place[:, rest].mean(1)).max())) >= max(.9, whole + .1):
            return fit, count - first - last, first, last
    return whole, count, 0, 0
