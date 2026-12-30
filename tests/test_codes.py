"""Readings of drawings with codes."""
import unittest

from atparser.mopd import codes, lettering


def chart(rows, text="", kind="chart"):
    body = "".join("<tr>" + "".join(f"<td>{c}</td>" for c in row) + "</tr>" for row in rows)
    return (f'<figure data-src="a.png" data-type="{kind}">\n' + (f"<picture_text>{text}</picture_text>\n" if text else "")
            + f"<table><tr><td>name</td><td>amount</td></tr>{body}</table>\n<picture_description>A line chart.</picture_description>\n</figure>")


FIRST = chart([("Alder Bay", "417"), ("Cork Hill", "052"), ("Elm Ford", "630")], "Harbour walk")
DRAWING = ('Harbour walk\n\n<figure data-type="flow_chart">\n<picture_text>QX-417\nAlder Bay\nQX-052\nCork Hill\nQX-630\nElm Ford</picture_text>\n'
           "<picture_description>Three points joined by a line.</picture_description>\n</figure>")


class CodesTest(unittest.TestCase):
    body = lettering.Body([])

    def test_digits_that_are_parts_of_codes(self):
        result = codes.pick(FIRST, DRAWING, self.body)
        self.assertNotIn("<table", result)
        self.assertNotIn("A line chart", result)
        for word in ("QX-417", "QX-052", "Elm Ford", "Harbour walk", 'data-src="a.png"', 'data-type="flow_chart"'):
            self.assertIn(word, result)
        self.assertEqual(1, result.count("Harbour walk"))

    def test_printed_lines_of_the_first_reading_stay(self):
        result = codes.pick(chart([("Alder Bay", "417"), ("Cork Hill", "052")], "Low tide only"), DRAWING, self.body)
        self.assertIn("Low tide only", result)

    def test_a_real_chart_stays(self):
        second = chart([("Alder Bay", "417"), ("Cork Hill", "052"), ("Elm Ford", "630")])
        self.assertEqual(FIRST, codes.pick(FIRST, second, self.body))

    def test_numbers_that_also_stand_on_their_own_stay(self):
        second = DRAWING.replace("Elm Ford</picture_text>", "Elm Ford\n417\n052\n630</picture_text>")
        self.assertEqual(FIRST, codes.pick(FIRST, second, self.body))

    def test_units_behind_a_number_are_no_code(self):
        second = DRAWING.replace("QX-417", "417km").replace("QX-052", "052km").replace("QX-630", "630km")
        self.assertEqual(FIRST, codes.pick(FIRST, second, self.body))

    def test_the_second_look_has_to_name_the_same_places(self):
        second = DRAWING.replace("Alder Bay", "x").replace("Cork Hill", "y").replace("Elm Ford", "z")
        self.assertEqual(FIRST, codes.pick(FIRST, second, self.body))

    def test_a_table_made_up_altogether(self):
        first = chart([("Alder Bay", "0"), ("Cork Hill", "1"), ("Elm Ford", "0")], "Harbour walk")
        self.assertIn("QX-052", codes.pick(first, DRAWING, self.body))
        self.assertEqual(first, codes.pick(first, DRAWING.replace("QX-", "QX "), self.body))

    def test_codes_and_no_amounts(self):
        first = chart([("Alder Bay", "2019"), ("QX-052", "2020"), ("QX-630", "2021")], "Harbour walk 2030")
        titled = DRAWING.replace("Harbour walk", "Harbour walk 2030")
        self.assertTrue(codes.disproved(first, titled))
        self.assertFalse(codes.disproved(first, titled.replace("Elm Ford", "Elm Ford\n44")))
        self.assertFalse(codes.disproved(first.replace("2020", "052"), titled.replace("Elm Ford", "Elm Ford\n052")))

    def test_doubt(self):
        again = chart([("a", "41"), ("b", "52"), ("c", "63")])
        self.assertTrue(codes.doubted(FIRST, FIRST))
        self.assertFalse(codes.doubted(again, again))
        self.assertTrue(codes.doubted(again, chart([("a", "10"), ("b", "20"), ("c", "30")])))
        self.assertTrue(codes.doubted(again, ""))
        self.assertFalse(codes.doubted(chart([("a", "417"), ("b", "520")]), ""))
        self.assertFalse(codes.doubted("plain words", ""))


if __name__ == "__main__":
    unittest.main()
