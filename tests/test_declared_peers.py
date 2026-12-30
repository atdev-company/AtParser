"""Undeclared titles beside declared ones."""
import unittest

from test_declared_formats import BODY, heads, odt, oh, op, rp, rtf, run  # noqa: E402

LONG = BODY + " " + BODY
STYLES = ('<style:style style:name="H1" style:family="paragraph" style:default-outline-level="1"><style:text-properties fo:font-weight="bold" fo:font-size="14pt"/></style:style>'
          '<style:style style:name="H2" style:family="paragraph" style:default-outline-level="2"><style:text-properties fo:font-weight="bold" fo:font-size="12pt"/></style:style>'
          '<style:style style:name="L1" style:family="paragraph"><style:text-properties fo:font-weight="bold" fo:font-size="14pt"/></style:style>'
          '<style:style style:name="L2" style:family="paragraph"><style:text-properties fo:font-weight="bold" fo:font-size="12pt"/></style:style>'
          '<style:style style:name="T0" style:family="paragraph"><style:text-properties fo:font-weight="bold" fo:font-size="22pt"/></style:style>'
          '<style:style style:name="P0" style:family="paragraph"><style:text-properties fo:font-weight="bold" fo:font-size="18pt"/></style:style>'
          '<style:style style:name="C0" style:family="paragraph"><style:text-properties fo:font-size="16pt"/></style:style>')
b = lambda: op(LONG)  # noqa: E731


def doc(*items, styles=STYLES):
    return heads(run(odt(*items, styles=styles), "odt"))


class TestPeers(unittest.TestCase):
    def test_same_look_same_level(self):
        h = doc(op("1. Purpose", "H1"), b(), op("Who should read this", "H2"), b(), op("2. Business case", "L1"), b(), op("Costs and savings", "L2"), b(), op("3. Next steps", "H1"), b(), op("Timetable", "H2"), b())
        self.assertEqual(h, [(1, "1. Purpose"), (2, "Who should read this"), (1, "2. Business case"), (2, "Costs and savings"), (1, "3. Next steps"), (2, "Timetable")])

    def test_space_before_a_title(self):
        md = run(odt(oh("<text:s/>Purpose", 1), b(), oh("Next steps<text:s/>", 1), b(), styles=STYLES), "odt")
        self.assertRegex(md, r"(?m)^# Purpose$")
        self.assertRegex(md, r"(?m)^# Next steps$")

    def test_rtf_too(self):
        h = heads(run(rtf(rp("Purpose", 1), rp(LONG), rp("Business case", bold=True, size=36), rp(LONG), rp("Next steps", 1), rp(LONG), rp("Annex", 1), rp(LONG)), "rtf"))
        self.assertEqual(h, [(1, "Purpose"), (1, "Business case"), (1, "Next steps"), (1, "Annex")])

    def test_lines_that_are_no_titles(self):
        h = [t for _, t in doc(op("Purpose", "H1"), b(), op("Remarks:", "L1"), b(), op("Table 1 Costs by year", "L1"), b(), op("Next steps", "H1"), b(), op("Timetable", "H1"), b(), op("Costs", "H1"), b(), op("Contacts", "H1"), b(),
                               op("Jane Roe", "L1"), op("Head of Unit", "L1"), op("Harbour Street 1", "L1"), op("jane.roe@example.org", "L1"))]
        self.assertEqual(h, ["Purpose", "Next steps", "Timetable", "Costs", "Contacts"])

    def test_typed_contents_list(self):
        h = doc(op("Purpose 2", "L1"), op("Business case 3", "L1"), op("Next steps 5", "L1"), op("Purpose", "H1"), b(), op("Business case", "H1"), b(), op("Next steps", "H1"), b())
        self.assertEqual(h, [(1, "Purpose"), (1, "Business case"), (1, "Next steps")])

    def test_numbered_list_in_heading_look(self):
        h = [t for _, t in doc(op("Purpose", "H1"), b(), op("1. Fill in the form", "L2"), op("2. Send it to the office", "L2"), op("3. Wait for the answer", "L2"), b(), op("Next steps", "H1"), b(), op("Contacts", "H1"), b())]
        self.assertEqual(h, ["Purpose", "Next steps", "Contacts"])

    def test_declared_titles_that_look_like_text(self):
        h = [t for _, t in heads(run(odt(oh("Purpose", 1), b(), op("Rates of the year 2015"), b(), oh("Next steps", 1), b(), oh("Contacts", 1), b()), "odt"))]
        self.assertEqual(h, ["Purpose", "Next steps", "Contacts"])


class TestListedTitles(unittest.TestCase):
    STYLES = STYLES + ('<style:style style:name="K1" style:family="paragraph" style:default-outline-level="2"/>'
                       '<text:list-style style:name="N1"><text:list-level-style-number text:level="1" style:num-format="1" style:num-suffix="."/></text:list-style>'
                       '<text:list-style style:name="N2"><text:list-level-style-number text:level="1" style:num-format="1" style:num-suffix="."/></text:list-style>')

    def item(self, text, style, ls="N1"):
        return '<text:list text:style-name="%s" text:continue-numbering="true"><text:list-item>%s</text:list-item></text:list>' % (ls, op(text, style))

    def test_wording_is_no_reason_against_the_look(self):
        far = "Shifting along the pier with or without a rope, a deck pole or another tool if such a tool is usually, or might sensibly be, found on board of a barge of that type"
        t = ["Purpose", "Boats of the harbour office.", "Contacts", far, "Next steps"]
        h = doc(*[x for y in t for x in (self.item(y, "H1"), b())], styles=self.STYLES)
        self.assertEqual(h, [(1, "%d. %s" % (n + 1, y)) for n, y in enumerate(t)])

    def test_clauses_stay_in_the_list(self):
        t = ["The master pays the fee for the quay before the ship leaves the harbour.", "The office gives notice of works on the quay:", "The pilot is on board before the ship enters the inner harbour;"]
        md = run(odt(op("Purpose", "H1"), b(), op("Fees", "H1"), b(), *[self.item(y, "K1", "N2") for y in t], op("Contacts", "H1"), b(), styles=self.STYLES), "odt")
        self.assertEqual([y for _, y in heads(md)], ["Purpose", "Fees", "Contacts"])


class TestTitleOverAll(unittest.TestCase):
    def test_larger_title(self):
        h = doc(op("Handbook for harbour pilots", "T0"), b(), op("Purpose", "H1"), b(), op("Who should read this", "H2"), b(), op("Next steps", "H1"), b(), op("Contacts", "H1"), b())
        self.assertEqual(h, [(1, "Handbook for harbour pilots"), (2, "Purpose"), (3, "Who should read this"), (2, "Next steps"), (2, "Contacts")])

    def test_title_in_capitals(self):
        h = doc(op("HANDBOOK FOR HARBOUR PILOTS", "H1"), b(), op("Purpose", "H1"), b(), op("Next steps", "H1"), b(), op("Contacts", "H1"), b())
        self.assertEqual(h, [(1, "HANDBOOK FOR HARBOUR PILOTS"), (2, "Purpose"), (2, "Next steps"), (2, "Contacts")])

    def test_cover_lines(self):
        h = [t for _, t in doc(op("Handbook for harbour pilots", "T0"), op("Harbour Office", "C0"), op("Spring edition", "L1"), op("Purpose", "H1"), b(), op("Next steps", "H1"), b(), op("Contacts", "H1"), b())]
        self.assertEqual(h, ["Handbook for harbour pilots", "Purpose", "Next steps", "Contacts"])

    def test_parts_over_the_sections(self):
        h = doc(op("Handbook for harbour pilots", "T0"), b(), op("Part A", "P0"), b(), op("Purpose", "H1"), b(), op("Next steps", "H1"), b(), op("Part B", "P0"), b(), op("Contacts", "H1"), b(), op("Annex", "H1"), b())
        self.assertEqual(h, [(1, "Handbook for harbour pilots"), (2, "Part A"), (3, "Purpose"), (3, "Next steps"), (2, "Part B"), (3, "Contacts"), (3, "Annex")])

    def test_one_part_over_the_sections(self):
        h = doc(op("Handbook for harbour pilots", "T0"), b(), op("Part A", "P0"), b(), op("Purpose", "H1"), b(), op("Next steps", "H1"), b(), op("Contacts", "H1"), b())
        self.assertEqual(h, [(1, "Handbook for harbour pilots"), (2, "Part A"), (3, "Purpose"), (3, "Next steps"), (3, "Contacts")])

    def test_front_matter_beside_the_sections(self):
        h = doc(op("Handbook for harbour pilots", "T0"), b(), op("Foreword", "P0"), b(), op("Document control", "P0"), b(), op("Purpose", "H1"), b(), op("Next steps", "H1"), b(), op("Contacts", "H1"), b())
        self.assertEqual(h, [(1, "Handbook for harbour pilots"), (2, "Foreword"), (2, "Document control"), (2, "Purpose"), (2, "Next steps"), (2, "Contacts")])

    def test_no_title(self):
        h = doc(op("Purpose", "H1"), b(), op("Next steps", "H1"), b(), op("Contacts", "H1"), b(), op("Annex", "H1"), b())
        self.assertEqual({lv for lv, _ in h}, {1})


if __name__ == "__main__":
    unittest.main()
