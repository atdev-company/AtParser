"""Data tables of charts drawn from shapes."""
import unittest
from unittest import mock

from atparser.mopd import drawn, pairs


def spot(text, x, y, w=20, h=10):
    return text, x - w / 2, y - h / 2, x + w / 2, y + h / 2


NAMES, VALUES = ("North", "South", "East"), ("83", "41", "4.5")
UPRIGHT = [spot(n, 100 + 60 * i, 300) for i, n in enumerate(NAMES)] + [spot(v, 100 + 60 * i, 100 + 40 * i) for i, v in enumerate(VALUES)] + [spot("Visits", 160, 60)]
LYING = [spot(n, 50, 100 + 30 * i) for i, n in enumerate(NAMES)] + [spot(v, 300 - 50 * i, 100 + 30 * i) for i, v in enumerate(VALUES)]


def read(rows, head=("Area", "Visits"), typ="bar_chart"):
    cells = lambda r: "<tr>" + "".join(f"<td>{c}</td>" for c in r) + "</tr>"
    return (f'<figure data-type="{typ}">\n<table>' + (cells(head) if head else "") + "".join(map(cells, rows))
            + "</table>\n<picture_description>North leads.</picture_description>\n</figure>")


GOOD = read(zip(NAMES, VALUES))


class ChartPairs(unittest.TestCase):
    def test_upright_and_lying_bars(self):
        for spots, head in ((UPRIGHT, "<tr><td>Area</td><td>Visits</td></tr>"), (LYING, "<tr><td>Area</td><td>Visits</td></tr>")):
            self.assertEqual(pairs.table(GOOD, spots, []), f"<table>{head}<tr><td>North</td><td>83</td></tr><tr><td>South</td><td>41</td></tr><tr><td>East</td><td>4.5</td></tr></table>")

    def test_right_words_in_wrong_pairs_are_refused(self):
        self.assertEqual(pairs.table(read(zip(NAMES, ("41", "83", "4.5"))), UPRIGHT, []), "")
        self.assertEqual(pairs.table(read(zip(NAMES, ("41", "83", "4.5"))), LYING, []), "")

    def test_a_name_broken_by_a_narrow_label_is_the_parsers_word(self):
        broken = [spot("Nort", *((s[1] + s[3]) / 2 for _ in "1"), 295) if s[0] == "North" else s for s in UPRIGHT] + [spot("h", 100, 306)]
        body = ["North\n\nSouth\n\nEast"]
        for name in ("North", "Nort"):
            self.assertIn("<tr><td>North</td><td>83</td></tr>", pairs.table(read(zip((name, "South", "East"), VALUES)), broken, body))
        self.assertEqual(pairs.table(read(zip(NAMES, VALUES)), broken, ["Another text"]), "")

    def test_a_number_or_name_that_is_not_printed_is_refused(self):
        for rows in (zip(NAMES, ("83", "41", "45")), zip(("North", "South", "West"), VALUES)):
            self.assertEqual(pairs.table(read(rows), UPRIGHT, []), "")

    def test_one_printed_number_serves_one_row(self):
        self.assertEqual(pairs.table(read(zip(NAMES, ("83", "83", "4.5"))), UPRIGHT, []), "")
        twice = [s for s in UPRIGHT if s[0] != "41"] + [spot("83", 160, 140)]
        self.assertTrue(pairs.table(read(zip(NAMES, ("83", "83", "4.5"))), twice, []))

    def test_name_and_number_in_one_printed_line(self):
        pie = [spot("North 83", 80, 50), spot("South 41", 220, 90), spot("East 4.5", 90, 200)] + [spot(w, 0, 0) for w in (*NAMES, *VALUES)]
        self.assertTrue(pairs.table(GOOD, pie, []))

    def test_no_second_copy_of_a_table_in_the_body(self):
        body = "Text\n\n<table><tr><td>Area</td><td>n</td></tr>" + "".join(f"<tr><td>{n}</td><td>{v}</td></tr>" for n, v in zip(NAMES, VALUES)) + "</table>"
        self.assertEqual(pairs.table(GOOD, UPRIGHT, [body]), "")

    def test_shape_of_the_table(self):
        self.assertEqual(pairs.table(read([("North", "83")]), UPRIGHT, []), "")
        self.assertEqual(pairs.table(read(zip(NAMES, ("big", "small", "none"))), UPRIGHT, []), "")
        self.assertIsNone(pairs.table("<figure data-type=\"bar_chart\"><picture_text>North 83</picture_text></figure>", UPRIGHT, []))
        self.assertEqual(pairs.table(read([(n, v, v) for n, v in zip(NAMES, VALUES)], ("", "First", "Second")), UPRIGHT, []), "")

    def test_a_table_without_names_of_columns_keeps_an_empty_head_row(self):
        self.assertTrue(pairs.table(read(zip(NAMES, VALUES), head=None), UPRIGHT, []).startswith("<table><tr><td></td><td></td></tr><tr><td>North</td><td>83</td></tr>"))
        self.assertTrue(pairs.table(read(zip(NAMES, VALUES), head=("", "")), UPRIGHT, []).startswith("<table><tr><td></td><td></td></tr><tr><td>North</td><td>83</td></tr>"))

    def test_bars_of_boxes_read_as_a_list(self):
        listed = lambda values, typ="infographic": (f'<figure data-type="{typ}">\n<picture_text>' + "\n".join(f"- {n} {v}" for n, v in zip(NAMES, values))
                                                    + "</picture_text>\n<picture_description>North leads.</picture_description>\n</figure>")
        page = "# Report\n\n83\n\n41\n\n4.5\n\nNorth\n\nSouth\n\nEast\n\nEnd"
        inside = [*NAMES, *VALUES, "Visits"]
        for typ in ("infographic", "bar_chart"):
            out = drawn._place([page], listed(VALUES, typ), inside, None, UPRIGHT)[0][0]
            self.assertIn("<tr><td>North</td><td>83</td></tr><tr><td>South</td><td>41</td></tr>", out)
            self.assertIn("North leads.", out)
            self.assertNotIn("- North", out)
        for figure in (listed(("41", "83", "4.5")), listed(VALUES, "flow_chart")):
            self.assertEqual(drawn._data(figure, UPRIGHT, [page]), (figure, "", False))

    def test_a_price_list_in_a_box_is_no_chart(self):
        names = ("Coffee", "Tea", "Cake")
        figure = '<figure data-type="infographic">\n<picture_text>' + "\n".join(f"- {n} {v}" for n, v in zip(names, VALUES)) + "</picture_text>\n</figure>"
        spots = [s for i, (n, v) in enumerate(zip(names, VALUES)) for s in (spot(n, 80, 100 + 20 * i, 40), spot(v, 130, 100 + 20 * i), spot(f"{n} {v}", 100, 100 + 20 * i, 80))]
        page = "# Bar\n\n" + "\n\n".join(f"{n} {v}" for n, v in zip(names, VALUES))
        self.assertEqual(drawn._data(figure, spots, [page]), (figure, "", False))
        self.assertIn("<tr><td>Coffee</td><td>83</td></tr>", drawn._data(figure, spots, ["# Bar"])[1])
        self.assertIn("<tr><td>Coffee</td><td>83</td></tr>", pairs.table(read(zip(names, VALUES)), spots, [page]))

    def test_bars_whose_numbers_the_body_has_as_a_table_keep_what_is_said_of_them(self):
        figure = ('<figure data-type="infographic">\n<picture_text>Visits by area\n' + "\n".join(f"- {n} {v}" for n, v in zip(NAMES, VALUES))
                  + "</picture_text>\n<picture_description>North leads.</picture_description>\n</figure>")
        body = "# Report\n\n<table><tr><td>Area</td><td>n</td></tr>" + "".join(f"<tr><td>{n}</td><td>{v}</td></tr>" for n, v in zip(NAMES, VALUES)) + "</table>"
        page = body + "\n\n83\n\n41\n\n4.5\n\nNorth\n\nSouth\n\nEast\n\nEnd"
        out = drawn._place([page], figure, [*NAMES, *VALUES, "Visits"], None, UPRIGHT)[0][0]
        self.assertEqual((out.count("<table"), out.count("<figure")), (1, 1))
        self.assertIn("Visits by area", out)
        self.assertIn("North leads.", out)

    def test_a_name_of_two_letters_broken_into_single_ones(self):
        names = ("企画", "営業", "総務")
        spots = [spot(n[0], 100 + 60 * i, 295) for i, n in enumerate(names)] + [spot(n[1], 100 + 60 * i, 306) for i, n in enumerate(names)] + UPRIGHT[3:]
        self.assertIn("<tr><td>企画</td><td>83</td></tr>", pairs.table(read(zip(names, VALUES)), spots, ["企画\n\n営業\n\n総務"]))
        self.assertEqual(pairs.table(read(zip(names, VALUES)), spots, ["企業"]), "")

    def test_a_name_whose_letters_come_from_two_fonts(self):
        names = ("市场", "设计", "质检")
        def spots(gap):
            two = [("市", 90, 290, 100, 300), ("场", 100 + gap, 280, 110 + gap, 304)]
            return two + [spot(n, 100 + 60 * i, 295) for i, n in enumerate(names) if i] + UPRIGHT[3:]
        self.assertIn("<tr><td>市场</td><td>83</td></tr>", pairs.table(read(zip(names, VALUES)), spots(0), []))
        self.assertEqual(pairs.table(read(zip(names, VALUES)), spots(30), []), "")

    def test_letters_that_are_printed_twice(self):
        name = "Regional distribution centre"
        at = lambda dx: [(c, 100 + 6 * i + dx, 290, 106 + 6 * i + dx, 300) for i, c in enumerate(name.replace(" ", ""))]
        found = pairs._touching(pairs.norm(name), [(pairs.norm(s[0]), None, s) for s in at(0) + at(.3)])
        self.assertTrue(found and all(round(s[3]) == 256 for s in found), found)

    def test_a_drawing_beside_a_chart_of_the_file(self):
        native = lambda names: ('<figure data-kind="chart" data-src="c1"><picture_description>Two years.</picture_description></figure>\n\n'
                                + "<table>" + "".join(f"<tr><td>{n}</td><td>0.{v}</td></tr>" for n, v in zip(names, VALUES)) + "</table>")
        lines = "83\n\n41\n\n4.5\n\nNorth\n\nSouth\n\nEast"
        other = drawn._place([f"# Report\n\n{lines}\n\n{native(('West', 'South', 'Centre'))}"], GOOD, [*NAMES, *VALUES, "Visits"], None, UPRIGHT)[0][0]
        self.assertIn("<tr><td>North</td><td>83</td></tr>", other)
        self.assertIn("North leads.", other)
        self.assertIsNone(drawn._place([f"# Report\n\n{lines}\n\n{native(NAMES)}"], GOOD, [*NAMES, *VALUES, "Visits"], None, UPRIGHT))
        flow = '<figure data-type="flow_chart">\n<picture_text>Apply\nCheck</picture_text>\n<picture_description>Two steps.</picture_description>\n</figure>'
        out = drawn._place([f"# Report\n\nApply\n\nCheck\n\n{native(NAMES)}"], flow, ["Apply", "Check"], None)[0][0]
        self.assertIn('Check\n\n<figure data-type="flow_chart">\n<picture_description>Two steps.</picture_description>\n</figure>\n\n<figure data-kind="chart"', out)

    def test_series_with_the_unit_of_the_axis_in_their_names(self):
        spots = [spot(n, 100 + 60 * i, 300) for i, n in enumerate(NAMES)] + [spot("Plan", 40, 20), spot("Actual", 90, 20), spot("Visits (h)", 160, 60)]
        spots += [spot(v, 90 + 60 * i, 100 + 40 * i) for i, v in enumerate(VALUES)] + [spot(v, 110 + 60 * i, 110 + 40 * i) for i, v in enumerate(("7", "9", "12"))]
        out = drawn._data(read(zip(NAMES, VALUES, ("7", "9", "12")), ("Area", "Plan (h)", "Actual (h)")), spots, [])
        self.assertIn("<tr><td>Area</td><td>Plan</td><td>Actual</td></tr><tr><td>North</td><td>83</td><td>7</td></tr>", out[1])
        self.assertIn("<picture_text>(h)</picture_text>", out[0])
        printed = [(s[0] + "(h)", *s[1:]) if s[0] in ("Plan", "Actual") else s for s in spots]
        self.assertIn("<tr><td>Area</td><td>Plan(h)</td><td>Actual(h)</td></tr>",
                      drawn._data(read(zip(NAMES, VALUES, ("7", "9", "12")), ("Area", "Plan(h)", "Actual(h)")), printed, [])[1])

    def test_the_table_stands_in_the_figure_and_the_lines_stay(self):
        page = "# Report\n\n83\n\n41\n\n4.5\n\nNorth\n\nSouth\n\nEast\n\nEnd"
        inside = [*NAMES, *VALUES, "Visits"]
        out = drawn._place([page], GOOD, inside, None, UPRIGHT)[0][0]
        self.assertIn("<tr><td>North</td><td>83</td></tr>", out)
        self.assertTrue(out.startswith("# Report\n\n83\n\n41\n\n4.5\n\nNorth\n\nSouth\n\nEast\n\n<figure"))
        scrambled = read(zip(NAMES, ("41", "83", "4.5")))
        self.assertNotIn("<table", drawn._place([page], scrambled, inside, None, UPRIGHT)[0][0])
        with mock.patch.object(pairs, "ON", "0"):
            self.assertNotIn("<table", drawn._place([page], read(zip(NAMES, VALUES), head=None), inside, None, UPRIGHT)[0][0])
        self.assertNotIn("<table", drawn._place([page], read(zip(NAMES, VALUES), head=None, typ="flow_chart"), inside, None, UPRIGHT)[0][0])


if __name__ == "__main__":
    unittest.main()
