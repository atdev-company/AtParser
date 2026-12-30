"""Chart values."""
import re
import unittest
from collections import Counter
from unittest import mock

from atparser.mopd import core, values


def figure(*children, typ="chart"):
    return f'<figure data-type="{typ}">\n' + "\n".join(children) + "\n</figure>"


def text(*lines):
    return "<picture_text>" + "\n".join(lines) + "</picture_text>"


def table(*rows, tag="table"):
    return f"<{tag}>" + "".join("<tr>" + "".join(f"<td>{c}</td>" for c in r) + "</tr>" for r in rows) + "</table>"


def says(line):
    return f"<picture_description>{line}</picture_description>"


def cells(value):
    return [[re.sub(r"<[^>]+>", "", c) for c in core._CELL.findall(row)] for row in core._ROW.findall(value)]


def letters(value):
    return Counter(re.sub(r"\s|<[^>]+>", "", value))


class Units(unittest.TestCase):
    def test_a_unit_of_all_columns_stands_once_above_the_table(self):
        read = figure(text("Output per plant"), table(("Plant", "Plan (t)", "Actual (t)"), ("North", "40", "38"), ("South", "25", "31")), says("North leads."))
        self.assertEqual(values.units(read), figure(text("Output per plant"), text("(t)"), table(("Plant", "Plan", "Actual"), ("North", "40", "38"), ("South", "25", "31")),
                                                    says("North leads.")))

    def test_the_brackets_and_the_table_tag_are_the_readings_own(self):
        read = figure(table(("구분", "올해（톤）", "작년（톤）"), ("1월", "3", "4"), tag="table border=1"))
        self.assertEqual(values.units(read), figure(text("（톤）"), table(("구분", "올해", "작년"), ("1월", "3", "4"), tag="table border=1")))

    def test_a_unit_that_the_figure_names_is_not_written_again(self):
        for line in ("Output (t)", "(단위: t)", "[Unit: t]"):
            out = values.units(figure(text(line), table(("Plant", "Plan (t)", "Actual (t)"), ("North", "40", "38"))))
            self.assertEqual(out, figure(text(line), table(("Plant", "Plan", "Actual"), ("North", "40", "38"))), line)

    def test_what_is_part_of_a_name_stays(self):
        for head in (("Plant", "Sales ($M)", "Growth (%)"),
                     ("Plant", "Output (t)"),
                     ("Plant", "Plan (t)", "Actual"),
                     ("Plant", "Plan (2025)", "Actual (2025)"),
                     ("Plant", "Men (n=30)", "Women (n=30)"),
                     ("Plant", "Plan (t)", "Plan (t)"),
                     ("Plant", "(t)", "(t)"),
                     ("Plant", "Plan", "Actual")):
            read = figure(table(head, ("North", *"12"[:len(head) - 1])))
            self.assertEqual(values.units(read), read, head)
        wide = figure('<table><tr><td>Plant</td><td colspan="2">Plan (t)</td><td>Actual (t)</td></tr><tr><td>North</td><td>1</td><td>2</td><td>3</td></tr></table>')
        self.assertEqual(values.units(wide), wide)

    def test_two_charts_with_units_of_their_own(self):
        out = values.units(figure(table(("Day", "A (h)", "B (h)"), ("Mon", "1", "2")), table(("Day", "A (km)", "B (km)"), ("Mon", "3", "4"))))
        self.assertEqual(out, figure(text("(h)"), table(("Day", "A", "B"), ("Mon", "1", "2")), text("(km)"), table(("Day", "A", "B"), ("Mon", "3", "4"))))


class Rows(unittest.TestCase):
    def test_a_list_of_names_and_numbers_is_a_table(self):
        read = figure(text("Visits by gate", "- North 83", "- South 41", "- East 4.5", "Source: gate office"), says("North leads."), typ="infographic")
        self.assertEqual(values.rows(read), figure(text("Visits by gate"), table(("", ""), ("North", "83"), ("South", "41"), ("East", "4.5")), text("Source: gate office"),
                                                   says("North leads."), typ="infographic"))

    def test_the_number_may_stand_first(self):
        read = figure(text("- 94% On-time arrivals", "- 1,250 Seats", "- $3.2M Freight"), typ="infographic")
        self.assertEqual(cells(values.rows(read)), [["", ""], ["On-time arrivals", "94%"], ["Seats", "1,250"], ["Freight", "$3.2M"]])

    def test_lines_without_a_mark(self):
        read = figure(text("Key figures 2025", "Members: 412", "Boats | 37", "Berths ..... 120", "Open all year"))
        self.assertEqual(values.rows(read), figure(text("Key figures 2025"), table(("", ""), ("Members", "412"), ("Boats", "37"), ("Berths", "120")), text("Open all year")))

    def test_units_and_changes_stay_with_the_number(self):
        read = figure(text("- 물 사용 9.2 m³ ▼ 19%", "- 전기 506 kWh (▲ 1.6%)", "- 풍속 3.1 m/s", "- Water 1,204 kL -4%"), typ="infographic")
        self.assertEqual(cells(values.rows(read))[1:], [["물 사용", "9.2 m³ ▼ 19%"], ["전기", "506 kWh (▲ 1.6%)"], ["풍속", "3.1 m/s"], ["Water", "1,204 kL -4%"]])

    def test_the_change_of_a_number_is_not_the_number_of_a_name(self):
        for line in ("- Boxes 1,204 crates -4%", "- Boxes 120 crates +4%", "- Depth 9.2 fathoms ▼ 3"):
            read = figure(text("- North 83", "- South 41", "- East 4.5", line), typ="infographic")
            self.assertEqual(values.rows(read), read, line)
        read = figure(text("- Week 1 -4.2", "- Week 2 +1.3", "- 3월 -0.8"), typ="infographic")
        self.assertEqual(cells(values.rows(read))[1:], [["Week 1", "-4.2"], ["Week 2", "+1.3"], ["3월", "-0.8"]])

    def test_a_number_in_several_parts_is_one_number(self):
        read = figure(text("- 이용객 1만 2천 명", "- 매출 3억 2천만 원", "- 평균 대기 2시간 15분", "- Trip 1 h 40 min", "- Under 5 km 83", "- Week 1 41"), typ="infographic")
        self.assertEqual(cells(values.rows(read))[1:], [["이용객", "1만 2천 명"], ["매출", "3억 2천만 원"], ["평균 대기", "2시간 15분"], ["Trip", "1 h 40 min"],
                                                         ["Under 5 km", "83"], ["Week 1", "41"]])

    def test_nothing_is_added_or_lost(self):
        for lines in (("Gates", "- North 83", "- South 41", "- East 4.5", "End"), ("- 94% On time", "- 88% Clean", "- 7% Late")):
            read = figure(text(*lines), says("Three gates."), typ="infographic")
            out = values.rows(read)
            self.assertIn("<table>", out)
            self.assertEqual(letters(out), letters(read.replace("- ", "")))
            self.assertEqual(values.rows(out), out)

    def test_lists_that_are_no_numbers_of_names(self):
        for lines in (("- North 83", "- South 41"),
                      tuple(f"- {'가' * 150} {n}" for n in (83, 41, 45)),
                      ("- Check in 09:30", "- Lunch 12:15", "- Tour 14:00"),
                      ("- Opening 5월 3일", "- Closing 6월 1일", "- Market 7월 9일"),
                      ("- Desk 02-000-0009", "- Office 02-000-0010", "- Night 02-000-0011"),
                      ("- Step 1", "- Phase 2", "- Stage 3"),
                      ("- 1 Status", "- 1 Create report", "- 2 Refresh", "- 2 Search"),
                      ("- Founded 1987", "- Merged 1999", "- Listed 2011"),
                      ("- Gate 4", "- Gate 9", "- Gate 7"),
                      ("- North 83", "- South 41", "- East is closed"),
                      ("- The harbour master of the old town pier counted boats 12", "- North 83", "- South 41"),
                      ("- 83", "- 41", "- 7")):
            read = figure(text(*lines), typ="infographic")
            self.assertEqual(values.rows(read), read, lines)

    def test_only_pictures_of_numbers_without_a_table(self):
        lines = text("- North 83", "- South 41", "- East 4.5")
        for typ in ("flow_chart", "navigation_chart", "map", "natural_image", "screenshot_from_computer", "other"):
            self.assertEqual(values.rows(figure(lines, typ=typ)), figure(lines, typ=typ), typ)
        read = figure(lines, table(("Gate", "Visits"), ("North", "83")))
        self.assertEqual(values.rows(read), read)

    def test_the_last_step_leaves_a_chart_of_the_file_with_its_numbers_behind_it(self):
        read = figure(text("- North 83", "- South 41", "- East 4.5"), typ="infographic")
        native = read.replace("<figure ", '<figure data-kind="chart" ')
        page = f"# Gates\n\n{native}\n\n" + table(("Gate", "Visits"), ("North", "83"))
        self.assertEqual(values.finish(page), page)
        self.assertEqual(values.finish(f"# Gates\n\n{read}\n\nEnd"), f"# Gates\n\n{values.rows(read)}\n\nEnd")

    def test_switches(self):
        unit, listed = figure(table(("Plant", "Plan (t)", "Actual (t)"), ("North", "40", "38"))), figure(text("- North 83", "- South 41", "- East 4.5"), typ="infographic")
        with mock.patch.object(values, "_ON", {"0"}):
            self.assertEqual((values.units(unit), values.rows(listed)), (unit, listed))


class ChartOfTheFile(unittest.TestCase):
    def page(self, said, behind="| a | b |\n|---|---|\n| Jan | 5 |"):
        return f'<figure data-kind="chart">\n{says(said)}\n</figure>\n\n{behind}'

    def test_data_behind_one_sentence(self):
        for said, kept in (("A bar chart of visits by month. Jan is the lowest at 5.", "A bar chart of visits by month."),
                           ("월별 방문을 나타낸 막대그래프다. 1월이 5로 가장 낮다.", "월별 방문을 나타낸 막대그래프다."),
                           ("棒グラフです。一月が最も低い。", "棒グラフです。")):
            self.assertEqual(values.finish(self.page(said)), self.page(kept))

    def test_one_sentence_stays_as_it_is(self):
        page = self.page("Visits by month, in units of 1.5 thousand.")
        self.assertEqual(values.finish(page), page)

    def test_without_the_data_all_stays(self):
        page = self.page("A bar chart of visits. Jan is the lowest.", behind="The text goes on.")
        self.assertEqual(values.finish(page), page)


class Inside(unittest.TestCase):
    def test_reading_order_tables_and_every_description(self):
        first = figure(text("Visits"), table(("Gate", "Visits"), ("North", "83")), says("North leads."))
        second = figure("<figcaption>Boats</figcaption>", table(("Gate", "Boats"), ("South", "7")), says("South has seven."))
        parts = ["# Harbour in numbers", "Two charts of one year.", first, "- Open data", second, table(("Year", "Staff"), ("2025", "12"))]
        self.assertEqual(values.inside(parts), "\n".join((
            text("Harbour in numbers", "Two charts of one year.", "Visits"), table(("Gate", "Visits"), ("North", "83")), text("Open data"),
            "<figcaption>Boats</figcaption>", table(("Gate", "Boats"), ("South", "7")), table(("Year", "Staff"), ("2025", "12")), says("North leads. South has seven."))))

    def test_words_only(self):
        self.assertEqual(values.inside(["# Spring fair", "- Free entry", "4 May"]), text("Spring fair", "Free entry", "4 May"))
        self.assertEqual(values.inside([figure(says("A boat."), typ="logo"), figure(says("A boat."))]), says("A boat."))


if __name__ == "__main__":
    unittest.main()
