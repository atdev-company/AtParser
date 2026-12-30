"""Test doubles for the picture resolver."""
class FakeResolver:
    def __init__(self, fmt="pdf", images=None):
        self.fmt = fmt
        self.duplicates = set()
        self.images = images or {}
        self.calls = []

    def __call__(self, tag, page):
        self.calls.append((tag, page))
        for key, raw in self.images.items():
            if key in tag:
                return raw
        return None

    def close(self):
        pass
