"""Reading-order anchors shared across documents and pages."""
from collections import defaultdict


class PageIndex:
    def __init__(self, rows):
        self.exact = {}
        self.edges = defaultdict(set)
        for page, key in rows:
            if len(key) < 4:
                continue
            if self.exact.setdefault(key, page) != page:
                self.exact[key] = None
            if len(key) >= 8 and not key.isdecimal():
                self.edges[0, key[:8]].add(key)
                self.edges[1, key[-8:]].add(key)

    def lookup(self, key):
        if key in self.exact:
            return self.exact[key]
        if len(key) < 8 or key.isdecimal():
            return None
        owners = set()
        for edge in ((0, key[:8]), (1, key[-8:])):
            bucket = self.edges.get(edge, ())
            if len(bucket) > 64:
                continue
            for other in bucket:
                small, large = sorted((key, other), key=len)
                if 2 * len(small) >= len(large) and (large.startswith(small) or large.endswith(small)):
                    owners.add(self.exact[other])
        return owners.pop() if len(owners) == 1 else None


def ordered_anchors(positions):
    pairs = sorted(positions.items())
    ceiling = float("inf")
    safe = set()
    for j, i in reversed(pairs):
        if i < ceiling:
            safe.add(j)
        ceiling = min(ceiling, i)
    floor = -1
    for j, i in pairs:
        if i > floor and j in safe:
            yield j, i
        floor = max(floor, i)
