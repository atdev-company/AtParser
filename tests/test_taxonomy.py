"""Merging of known readings."""
import unittest

from atparser.mopd import render
from atparser.mopd.core import merge_figure
from atparser.mopd.pipeline import merge

TYPES = frozenset("""
natural_image chart flow_chart infographic map geographical_map navigation_chart stamp signature logo icon
qr_code bar_code screenshot_from_computer screenshot_from_manual bar_chart line_chart pie_chart scatter_plot
heatmap stacked_bar_chart box_plot full_page_image page_thumbnail remote_sensing engineering_drawing
chemistry_molecular_structure chemistry_markush_structure other
""".split())


class Taxonomy(unittest.TestCase):
    def test_current_taxonomy_when_runtime_is_installed(self):
        try:
            from atocr.std1 import STD1_DATA_TYPES
        except ImportError:
            self.skipTest("optional model runtime unavailable")
        self.assertEqual(STD1_DATA_TYPES, TYPES)

    def test_all_picture_types_survive_native_placement(self):
        slot = '<figure data-kind="image" data-src="media/img.png"></figure>'
        for kind in sorted(TYPES):
            reading = (f'<figure data-type="{kind}"><picture_text>Token 702</picture_text>'
                       '<picture_description>Visual context</picture_description></figure>')
            outputs = {"image": merge_figure(slot, reading)}
            for fmt in sorted((render.FLOW | render.OFFICE | render.DOCS) - {"csv", "txt"}):
                outputs[fmt] = "\n".join(merge(fmt, [slot], [reading]))
            for fmt, md in outputs.items():
                with self.subTest(picture=kind, fmt=fmt):
                    self.assertIn(f'data-type="{kind}"', md)
                    self.assertIn('data-src="media/img.png"', md)
                    self.assertIn("<picture_text>Token 702</picture_text>", md)
                    self.assertIn("<picture_description>Visual context</picture_description>", md)
                    self.assertEqual(md.count("<figure "), 1)
