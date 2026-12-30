"""Screens with side menus."""
import unittest

from PIL import Image, ImageDraw

from atparser.mopd import panes


def _screen(side="left", fill=(236, 236, 240)):
    im = Image.new("RGB", (800, 500), "white")
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 799, 49), fill=(40, 40, 80))
    x = 0 if side == "left" else 600
    d.rectangle((x, 50, x + 199, 499), fill=fill)
    d.text((x + 20, 90), "General", fill="black")
    d.text((260, 90), "Retry limit", fill="black")
    return im


def test_side_pane_is_found_and_cut_off():
    assert panes.find(_screen()) == (200, 50)
    assert panes.view(_screen()).size == (600, 500)
    assert panes.view(_screen("right")).size == (600, 500)
    assert panes.view(_screen(fill=(30, 30, 34))).size == (600, 500)


def test_thin_rule_between_equal_backgrounds():
    im = _screen(fill=(255, 255, 255))
    assert panes.find(im) is None
    ImageDraw.Draw(im).line((200, 50, 200, 499), fill=(180, 180, 190))
    assert panes.find(im)[0] == 200
    for y in (150, 250, 350):
        ImageDraw.Draw(im).line((100, y, 700, y), fill=(180, 180, 190))
    assert panes.find(im) is None


def test_no_pane_in_a_blank_or_half_picture():
    assert panes.find(Image.new("RGB", (800, 500), "white")) is None
    im = Image.new("RGB", (800, 500), "white")
    ImageDraw.Draw(im).rectangle((0, 0, 399, 499), fill="black")
    assert panes.find(im) is None


def _figure(text):
    return f'<figure data-type="other">\n<picture_text>{text}</picture_text>\n</figure>'


def test_join_keeps_every_word():
    first = _figure("Setup of the warehouse system\nGeneral Retry limit 45\nAccounts Proxy 09:30")
    seen = _figure("Setup of the warehouse system\nRetry limit 45\nProxy address 09:30")
    joined = panes.join(first, seen)
    assert "Retry limit 45" in joined and "General\nAccounts" in joined and "General Retry" not in joined


def test_join_refuses_a_view_that_lost_a_number_or_most_words():
    first = _figure("General Retry limit 45")
    assert panes.join(first, _figure("Retry limit")) == first
    assert panes.join(first, _figure("45")) == first
    assert not panes.asks(first.replace("</figure>", "<table><tr><td>a</td></tr></table></figure>"))


def test_join_takes_rows_that_the_view_reads_as_a_table():
    first = _figure("Setup of the warehouse system\nGeneral Retry limit 45\nAccounts Proxy address 09:30")
    seen = _figure("Setup of the warehouse system") + "\n\n<table><tr><td>Retry limit</td><td>45</td></tr><tr><td>Proxy address</td><td>09:30</td></tr></table>"
    joined = panes.join(first, seen)
    assert joined.count("<figure") == 1 and "<td>Retry limit</td><td>45</td>" in joined and "General\nAccounts</picture_text>\n</figure>" in joined


def test_join_refuses_a_view_that_lost_a_label():
    first = _figure("Setup of the warehouse system and its stores\nRetry limit 45\nProxy address 09:30\nBackup window 7")
    seen = _figure("Setup of the warehouse system and its stores\n1 45\nProxy address 09:30\nBackup window 7")
    assert panes.join(first, seen) == first

def test_a_tilted_screen_is_found_too():
    for turn in (-2, 1.5):
        tilted = _screen().rotate(turn, 3, expand=True, fillcolor="white")
        assert panes.find(tilted) is None
        assert abs(panes.view(tilted).width - 600) < 40


def test_labels_and_values_of_numbered_rows_come_together():
    first = _figure("Console 2 - Setup\nGeneral\nRetry limit 1\nProxy address 2\nBackup window 3")
    seen = _figure("Console 2 - Setup\n- 1 45 days\n- 2 09:30\n- 3 Rosa Lind")
    joined = panes.join(first, seen)
    assert "Retry limit 1 45 days\nProxy address 2 09:30\nBackup window 3 Rosa Lind" in joined
    assert "Console 2 - Setup" in joined and "General" in joined
    assert panes.pair(first, first) is None
    assert panes.pair(first, _figure("Console 2 - Setup\n- 1 45 days\n- 2 09:30")) is None


def load_tests(loader, tests, pattern):
    return unittest.TestSuite(unittest.FunctionTestCase(f) for name, f in sorted(globals().items()) if name.startswith("test_"))


if __name__ == "__main__":
    unittest.main()
