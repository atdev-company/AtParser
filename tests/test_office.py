"""Office page merges."""
import unittest

from atparser.mopd.office import merge


def table(*rows):
    def row(values):
        return "<tr>" + "".join(f"<td>{c}</td>" for c in values) + "</tr>"

    return '<table border="1">' + "".join(map(row, rows)) + "</table>"


STAMP = '<figure data-type="stamp"><picture_text>검토 완료</picture_text></figure>'


class Slides(unittest.TestCase):
    def test_pptx_cached_chart_data_and_visual_details(self):
        grid = table(["Month", "Counts"], ["July", "021"])
        chart = '<figure data-kind="chart" data-src="ppt/charts/chart1.xml"></figure>'
        page = f"# Results\n\n{chart}\n\n{grid}\n\n- OK\n- Done"
        scan = (
            "# Results\n\n"
            '<figure data-type="chart"><figcaption>Figure 1 Results</figcaption>'
            "<picture_text>July</picture_text>"
            + table(["Month", "Counts"], ["July", "027"])
            + "<picture_description>A rising bar</picture_description></figure>\n\n"
            "- OK\n- Done"
        )
        [result] = merge("pptx", [page], [scan])
        self.assertIn("021", result)
        self.assertNotIn("027", result)
        self.assertEqual(result.count("<table"), 1)
        self.assertEqual(result.count("<figure"), 1)
        self.assertIn("<picture_description>A rising bar</picture_description>", result)
        self.assertEqual(result.count("Figure 1 Results"), 1)
        self.assertEqual(result.count("- Done"), 1)

    def test_ppt_preserves_legacy_text_runs(self):
        source = "# Report\n\nOrder\n\nsummary\n\n## Notes\n\nSpeaker's notes"
        [result] = merge("ppt", [source], ["# Report\n\nOrder summary\n\n" + STAMP])
        self.assertIn("Order\n\nsummary", result)
        self.assertIn("Speaker's notes", result)
        self.assertEqual(result.count("summary"), 1)
        self.assertIn("검토 완료", result)

    def test_odp_frame_order_and_new_label(self):
        source = "# Products\n\nFirst box\n\nSecond box"
        [result] = merge("odp", [source], ["# Products\n\nSecond box\nNew label\nFirst box"])
        self.assertEqual(result.count("box"), 2)
        self.assertLess(result.index("First box"), result.index("Second box"))
        self.assertIn("New label", result)

    def test_hidden_slide_does_not_shift_ocr(self):
        source = ["# Opening", "# Hidden\n\nprivate", "# Outcome"]
        scan = ["# Opening", "# Outcome\n\n" + STAMP]
        for fmt in ("ppt", "pptx", "odp"):
            with self.subTest(fmt=fmt):
                pages = merge(fmt, source, scan)
                self.assertEqual(pages[:2], source[:2])
                self.assertIn("검토 완료", pages[2])
                self.assertEqual(len(pages), 3)

    def test_repeated_slide_names_and_missing_ocr(self):
        source = ["# Agenda\n\nFirst", "# Agenda\n\nSecond"]
        scan = ["", "Agenda\n\nSecond\n\n" + STAMP]
        result = merge("pptx", source, scan)
        self.assertEqual(result[0], source[0])
        self.assertIn("검토 완료", result[1])
        self.assertEqual(result[1].count("Agenda"), 1)

    def test_extra_visual_page_is_retained(self):
        pages = merge("pptx", ["# Front", "# Back"], ["# Front", STAMP, "# Back"])
        self.assertEqual(pages, ["# Front", STAMP, "# Back"])


class Worksheets(unittest.TestCase):
    def test_xlsx_printed_fragments_return_to_sheets(self):
        source = [
            "# Orders\n\n" + table(["Ref", "Price"], ["Keyboard", "100"], ["Mouse", "020"]),
            "# Returns\n\n" + table(["Ref", "Price"], ["Monitor", "050"]),
        ]
        scan = [
            table(["Ref", "Price"], ["Keyboard", "110"]),
            table(["Ref", "Price"], ["Mouse", "20"]) + "\n\n" + STAMP,
            table(["Ref", "Price"], ["Monitor", "50"]) + "\n\n$$a=b+c$$",
        ]
        orders, returns = merge("xlsx", source, scan)
        self.assertIn("검토 완료", orders)
        self.assertNotIn("검토 완료", returns)
        self.assertIn("a=b+c", returns)
        self.assertNotIn("a=b+c", orders)
        self.assertNotIn("110", orders)
        self.assertIn("020", orders)
        self.assertIn("050", returns)
        self.assertEqual(orders.count("<table"), 1)
        self.assertEqual(returns.count("<table"), 1)

    def test_xls_identifiers_and_merged_cells_are_authoritative(self):
        source = '# Sheet A\n\n<table><tr><td rowspan="2">001234</td><td>008</td></tr></table>'
        scan = '1,234\n\n' + table(["1234", "009"]) + "\n\n" + STAMP
        [result] = merge("xls", [source], [scan])
        self.assertIn(source.split("\n\n")[1], result)
        self.assertNotIn("009", result)
        self.assertNotIn("1,234", result)
        self.assertIn("검토 완료", result)

    def test_hidden_sheet_and_split_print_area_cancel_in_page_count(self):
        first = "# Orders\n\n" + table(["Goods"], ["Keyboards"], ["Monitors"])
        hidden = "# Internal\n\n" + table(["Overhead"])
        printed = [table(["Keyboards"]), table(["Monitors"]) + "\n\n" + STAMP]
        actual = merge("xlsx", [first, hidden], printed)
        self.assertEqual(hidden, actual[1])
        self.assertIn("검토 완료", actual[0])

    def test_embedded_table_is_distinct_from_the_native_grid(self):
        grid = table(["Region", "Orders"], ["West", "001"])
        figure = '<figure data-kind="image" data-src="xl/media/image1.png"></figure>'
        signature = table(["Reviewed", "Approved"], ["Ana", "John"])
        source = "# Sales\n\n" + grid + "\n\n" + figure
        [result] = merge("xlsx", [source], [grid + "\n\n" + signature])
        self.assertEqual(result.count("<table"), 2)
        self.assertIn(grid, result)
        self.assertIn(signature, result.split("<figure")[1].split("</figure>")[0])

    def test_ods_repeated_headings_and_caption_below(self):
        source = '# Revenue\n\n<table><tr><th colspan="2">Sales</th></tr><tr><td>A</td><td>10</td></tr></table>'
        caption = '<caption data-position="below">Table 1 Totals</caption>'
        printed = "Revenue\nSales\n\n" + table(["A", "10"]).replace("<tr>", caption + "<tr>")
        [result] = merge("ods", [source], [printed, printed])
        self.assertEqual(result.count("Revenue"), 1)
        self.assertEqual(result.count("Sales"), 1)
        self.assertIn('colspan="2"', result)
        self.assertEqual(result.count(caption), 1)
        self.assertIn("<table>" + caption, result)

    def test_csv_literal_cells_take_precedence_over_printed_projection(self):
        source = ["Q1\n\n" + table(["Item", "Code"], ["Part", "0005"]) + "\n\nNotes"]
        self.assertEqual(merge("csv", source, [table(["Part", "5"]), "Sheet1"]), source)

    def test_scan_only_fallback_and_empty_scan(self):
        for fmt in ("xlsx", "xls", "ods", "csv"):
            with self.subTest(fmt=fmt):
                self.assertEqual(merge(fmt, [""], [STAMP]), [STAMP])
                self.assertEqual(merge(fmt, ["# Sheet"], [""]), ["# Sheet"])


if __name__ == "__main__":
    unittest.main()
