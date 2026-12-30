"""Mail reading."""
import html
import os
import random
import re
import shutil
import sys
import tempfile
import unittest
from email.message import EmailMessage
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mailfix as M  # noqa: E402

from atparser.convert import UnsupportedFormat, convert  # noqa: E402
from atparser.formats import mail  # noqa: E402

PNG = bytes.fromhex("89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c6360000002000001e221bc3300"
                    "00000049454e44ae426082")
RTF = (rb"{\rtf1\ansi\ansicpg1252\deff0{\fonttbl{\f0 Arial;}}\pard\b Quarterly report\b0\par Revenue grew in Q3.\par"
       rb"\trowd\cellx3000\cellx6000\intbl A1\cell B1\cell\row\intbl A2\cell B2\cell\row\pard done\par}")
RTF_HTML = (rb"{\rtf1\ansi\ansicpg1252\fromhtml1\deff0{\fonttbl{\f0 Arial;}}{\*\htmltag64 <html><body>}"
            rb"{\*\htmltag <p>}\htmlrtf {\htmlrtf0 From html body\htmlrtf }{\*\htmltag </p>}\htmlrtf0 }")


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def conv(data, ext):
    d = tempfile.mkdtemp()
    try:
        p = os.path.join(d, "x" + ext)
        with open(p, "wb") as f:
            f.write(data)
        convert(p, d, page_md=os.path.join(d, "p.md"), log=None)
        with open(os.path.join(d, "p.md"), encoding="utf-8") as f:
            return f.read()
    finally:
        shutil.rmtree(d, ignore_errors=True)


def eml(html=None, text="plain", related=(), attach=(), subject="Report", frm="Ann <user1@example.com>", to="Bob <user2@example.com>",
        date="Fri, 08 May 2026 17:06:00 +0900", cc=None):
    m = EmailMessage()
    m["Subject"], m["From"], m["To"], m["Date"] = subject, frm, to, date
    if cc:
        m["Cc"] = cc
    m.set_content(text)
    if html:
        m.add_alternative(html, subtype="html")
        h = m.get_payload()[-1]
        for cid, name in related:
            h.add_related(PNG, "image", "png", cid="<%s>" % cid, filename=name)
    for a in attach:
        if isinstance(a, EmailMessage):
            m.add_attachment(a)
        else:
            name, data, mt, st = a
            m.add_attachment(data, maintype=mt, subtype=st, filename=name)
    return m


def heads(md):
    return [(len(m.group(1)), m.group(2)) for m in re.finditer(r"^(#+) (.*)$", md, re.M)]


class RtfBody(unittest.TestCase):
    def check(self, container):
        md = conv(M.msg_bytes(subject="Report", sender="Ann", to="Bob", rtf=container, date=(2026, 5, 8, 8, 6)), ".msg")
        self.assertIn("Revenue grew in Q3.", md)
        self.assertIn("<td>B2</td>", md)
        self.assertIn("done", md)
        return md

    def test_lzfu(self):
        self.check(M.rtf_lzfu(RTF))

    def test_mela_uncompressed(self):
        self.check(M.rtf_mela(RTF))

    def test_html_encapsulated_rtf_still_uses_the_html(self):
        md = conv(M.msg_bytes(subject="S", rtf=M.rtf_lzfu(RTF_HTML)), ".msg")
        self.assertIn("From html body", md)

    def test_text_body_wins_over_plain_rtf(self):
        md = conv(M.msg_bytes(subject="S", body="the plain text body", rtf=M.rtf_lzfu(RTF)), ".msg")
        self.assertIn("the plain text body", md)
        self.assertNotIn("Revenue grew", md)

    def test_decompress_never_raises(self):
        rnd = random.Random(1)
        for good in (M.rtf_lzfu(RTF), M.rtf_mela(RTF)):
            for _ in range(400):
                b = bytearray(good)
                r = rnd.random()
                if r < .3:
                    b = b[:rnd.randrange(len(b) + 1)]
                elif r < .7:
                    for _ in range(rnd.randrange(1, 6)):
                        b[rnd.randrange(len(b))] = rnd.randrange(256)
                else:
                    b = bytearray(rnd.randbytes(rnd.randrange(0, 60)))
                mail._rtf_decompress(bytes(b))

    def test_garbage_rtf_stream_gives_a_mail_without_body(self):
        md = conv(M.msg_bytes(subject="S", sender="Ann", rtf=b"\x00" * 40), ".msg")
        self.assertIn("# S", md)


class InlinePictures(unittest.TestCase):
    def test_eml(self):
        m = eml(html='<html><body><p>Hi <img src="cid:a1"> there</p><p>bye</p></body></html>',
                related=[("a1", "logo.png"), ("a2", "extra.png")], attach=[("doc.png", PNG, "image", "png")])
        md = conv(m.as_bytes(), ".eml")
        self.assertIn('data-src="cid:a1"', md)
        self.assertNotIn("첨부: logo.png", md)
        self.assertIn("첨부: extra.png", md)
        self.assertIn("첨부: doc.png", md)

    def test_eml_cid_case_and_percent_encoding(self):
        m = eml(html='<p><img src="CID:A%401"></p>', related=[("a@1", "logo.png")])
        self.assertNotIn("첨부", conv(m.as_bytes(), ".eml"))

    def test_eml_inline_image_without_a_name(self):
        m = eml(html='<p>x</p>', related=[("n1", "z.png")])
        raw = m.as_bytes().replace(b'filename="z.png"', b"").replace(b"Content-Disposition: attachment; ", b"Content-Disposition: inline")
        self.assertIn(b"Content-ID: <n1>", raw)
        md = conv(raw, ".eml")
        self.assertIn("첨부: n1.png", md)

    def test_eml_picture_named_in_a_list_item_is_no_attachment(self):
        m = eml(html='<ul><li>point one <img src="cid:a1"></li><li>two</li></ul>', related=[("a1", "logo.png")])
        md = conv(m.as_bytes(), ".eml")
        self.assertNotIn("첨부: logo.png", md)
        self.assertEqual(md.count("<figure"), 1)

    def test_msg_by_cid_and_flags(self):
        html = '<html><body><p>Hi</p><img src="cid:i1@x"><img src="cid:i1@x"></body></html>'
        b = M.msg_bytes(subject="S", html=html, attachments=[
            dict(name="logo.png", data=PNG, cid="i1@x", flags=4, hidden=True),
            dict(name="orphan.png", data=PNG, cid="i2@x", flags=4, hidden=True),
            dict(name="real.png", data=PNG)])
        md = conv(b, ".msg")
        self.assertNotIn("첨부: logo.png", md)
        self.assertIn("첨부: orphan.png", md)
        self.assertIn("첨부: real.png", md)

    def test_msg_plain_body_cannot_render_a_flagged_picture(self):
        b = M.msg_bytes(subject="S", body="text only", attachments=[dict(name="p.png", data=PNG, cid="i1", flags=4, hidden=True)])
        self.assertIn("첨부: p.png", conv(b, ".msg"))


class HeaderBlock(unittest.TestCase):
    BODY = ('<h1>Report</h1><p>From: Ann &lt;user1@example.com&gt;</p><p>To: Bob &lt;user2@example.com&gt;</p>'
            '<p>Date: Fri, 08 May 2026 17:06:00 +0900</p><p>Body text</p>')

    def test_copy_is_dropped(self):
        md = conv(eml(html=self.BODY).as_bytes(), ".eml")
        self.assertEqual(md.count("Report"), 1)
        self.assertEqual(md.count("user1@example.com"), 1)
        self.assertNotIn("보낸 사람", md)
        self.assertEqual(heads(md), [(1, "Report")])

    def test_uncovered_field_stays(self):
        md = conv(eml(html=self.BODY, cc="Eve <user3@example.com>").as_bytes(), ".eml")
        self.assertEqual(md.count("user1@example.com"), 1)
        self.assertIn("참조: Eve", md)

    def test_localized_labels_and_near_subject(self):
        body = ('<h1>Report  </h1><p>보낸 사람: Ann &lt;user1@example.com&gt;</p><p>받는 사람: Bob &lt;user2@example.com&gt;</p><p>Body</p>')
        md = conv(eml(html=body).as_bytes(), ".eml")
        self.assertEqual(md.count("user1@example.com"), 1)

    def test_msg_dates_compare_as_instants(self):
        body = ('<h1>S</h1><p>From: Ann</p><p>Date: Fri, 08 May 2026 17:06:00 +0900</p><p>Body</p>')
        md = conv(M.msg_bytes(subject="S", sender="Ann", html=body, date=(2026, 5, 8, 8, 6)), ".msg")
        self.assertNotIn("날짜", md)
        self.assertNotIn("보낸 사람", md)

    def test_forwarded_header_of_another_mail_does_not_count(self):
        t = "From: Carl <user4@example.com>\nTo: Dana <user5@example.com>\nSubject: Re: Report\nDate: Mon, 01 Jan 2024 10:00:00 +0000\n\nold text"
        md = conv(eml(text=t).as_bytes(), ".eml")
        self.assertIn("보낸 사람: Ann", md)
        self.assertIn("user4@example.com", md)

    def test_body_starting_with_its_subject_only_keeps_the_block(self):
        md = conv(eml(html="<h1>Report</h1><p>Body</p>").as_bytes(), ".eml")
        self.assertIn("보낸 사람: Ann", md)

    def test_unit_no_false_copy_on_quoted_lists(self):
        hdr = mail._hdr_blocks("S", [("보낸 사람", "Ann"), ("날짜", "")])
        body = [{"t": "p", "text": "From: nobody", "role": "paragraph"}]
        self.assertEqual(mail._join_header(hdr, body, {"subject": "S", "from": "Ann"}), hdr + body)


class Attachments(unittest.TestCase):
    def test_pdf_attachment_keeps_table_and_shifts_headings(self):
        md_pdf = "# 개요\n\n본문 문단\n\n## 세부\n\n<table>\n<tr><th>a</th><th>b</th></tr>\n<tr><td>1</td><td>2</td></tr>\n</table>\n"
        fake = {"blocks": [{"t": "p", "text": "flat", "role": "paragraph", "page": 1}], "meta": {}, "n_pages": 1,
                "passthrough": {"json": {}, "md": md_pdf, "page_md": "", "info": {}}}
        pdf = b"%PDF-1.4\n%fake\n"
        m = eml(text="hello", attach=[("a.pdf", pdf, "application", "pdf")])
        with mock.patch("atparser.formats.pdf.read", return_value=fake):
            md = conv(m.as_bytes(), ".eml")
        self.assertIn("<td>2</td>", md)
        self.assertEqual(heads(md), [(1, "Report"), (2, "첨부: a.pdf"), (3, "개요"), (4, "세부")])

    def test_embedded_blocks_from_markdown_reader(self):
        r = {"blocks": [], "passthrough": {"md": "# A\n\ntext\n"}}
        bl = mail._embedded_blocks(r, "pdf", 2)
        self.assertEqual([(b.get("outline"), b.get("text")) for b in bl], [(3, "A"), (None, "text")])

    def test_real_pdf_goes_through_the_pdf_parser(self):
        objs = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
                b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
                None, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
        stream = b"BT /F1 12 Tf 30 150 Td (Hello attached PDF) Tj ET"
        objs[3] = b"<< /Length %d >>\nstream\n" % len(stream) + stream + b"\nendstream"
        out, offs = bytearray(b"%PDF-1.4\n"), []
        for i, o in enumerate(objs, 1):
            offs.append(len(out))
            out += b"%d 0 obj\n" % i + o + b"\nendobj\n"
        x = len(out)
        out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % o for o in offs)
        out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x)
        md = conv(eml(text="hi", attach=[("n.pdf", bytes(out), "application", "pdf")]).as_bytes(), ".eml")
        self.assertIn("첨부: n.pdf", md)
        self.assertIn("Hello attached PDF", md)

    def test_text_attachment_headings_are_shifted(self):
        m = eml(text="x", attach=[("n.md", b"# Title\n\n## Sub\n\ntext\n", "text", "markdown")])
        md = conv(m.as_bytes(), ".eml")
        self.assertEqual(heads(md)[:3], [(1, "Report"), (2, "첨부: n.md"), (3, "Title")])

    @mock.patch.dict(os.environ, {"ATPARSER_MAIL_NESTED": "1"})
    def test_nested_eml_is_read_as_a_mail(self):
        inner = eml(html="<h1>Inner mail</h1><p>inner body text</p>", subject="Inner subject")
        md = conv(eml(text="outer body", attach=[inner]).as_bytes(), ".eml")
        self.assertIn("inner body text", md)
        self.assertIn("첨부: Inner subject.eml", md)
        self.assertEqual(md.count("outer body"), 1)

    @mock.patch.dict(os.environ, {"ATPARSER_MAIL_NESTED": "1"})
    def test_nested_eml_body_is_not_the_outer_body(self):
        inner = eml(text="inner only")
        m = EmailMessage()
        m["Subject"], m["From"], m["To"] = "Fwd", "a@b.c", "d@e.f"
        m.add_attachment(inner)
        md = conv(m.as_bytes(), ".eml")
        self.assertIn("첨부", md)
        self.assertTrue(md.index("첨부") < md.index("inner only"))

    @mock.patch.dict(os.environ, {"ATPARSER_MAIL_NESTED": "1"})
    def test_embedded_msg(self):
        em = M.msg_node(subject="Embedded", sender="Eve", body="embedded text body", header=24)
        b = M.msg_bytes(subject="Outer", sender="Ann", body="outer text", attachments=[dict(name="fw.msg", embedded=em)])
        md = conv(b, ".msg")
        self.assertIn("첨부: fw.msg", md)
        self.assertIn("embedded text body", md)
        self.assertIn("(3, 'Embedded')", str(heads(md)))

    @mock.patch.dict(os.environ, {"ATPARSER_MAIL_NESTED": "0"})
    def test_nested_mails_are_only_listed_as_an_option(self):
        inner = eml(text="inner only text", subject="Inner subject")
        md = conv(eml(text="outer body", attach=[inner]).as_bytes(), ".eml")
        self.assertIn("첨부: Inner subject.eml", md)
        self.assertNotIn("inner only text", md)
        em = M.msg_node(subject="Embedded", sender="Eve", body="embedded text body", header=24)
        md = conv(M.msg_bytes(subject="Outer", body="outer text", attachments=[dict(name="fw.msg", embedded=em)]), ".msg")
        self.assertNotIn("embedded text body", md)

    def test_nested_mails_are_read_by_default(self):
        inner = eml(text="inner only text", subject="Inner subject")
        md = conv(eml(text="outer body", attach=[inner]).as_bytes(), ".eml")
        self.assertEqual(heads(md), [(1, "Report"), (2, "첨부: Inner subject.eml"), (3, "Inner subject")])
        self.assertIn("inner only text", md)
        em = M.msg_node(subject="Embedded", sender="Eve", body="embedded text body", header=24)
        md = conv(M.msg_bytes(subject="Outer", body="outer text", attachments=[dict(name="fw.msg", embedded=em)]), ".msg")
        self.assertEqual(heads(md), [(1, "Outer"), (2, "첨부: fw.msg"), (3, "Embedded")])
        self.assertIn("embedded text body", md)

    def test_a_changed_date_of_a_series_is_no_attachment(self):
        em = M.msg_node(subject="Lunch", body="moved to Thursday", header=24)
        for extra in (dict(hidden=True), dict(calendar=2)):
            md = conv(M.msg_bytes(subject="Lunch", body="every Friday", attachments=[dict(name="Untitled", embedded=em, **extra)]), ".msg")
            self.assertNotIn("moved to Thursday", md)
            self.assertNotIn("Untitled", md)

    def test_a_lost_name_of_an_attached_mail_is_its_subject(self):
        em = M.msg_node(subject="회의록", body="text", header=24)
        for name in ("???", "attachment"):
            md = conv(M.msg_bytes(subject="Outer", body="x", attachments=[dict(name=name, embedded=em)]), ".msg")
            self.assertIn("## 첨부: 회의록", md)

    def test_text_attachment_stays_plain(self):
        sig = b"-----BEGIN PGP SIGNATURE-----\nVersion: GnuPG v1\n\niD8DBQ\nV5YSPv2x=\n=T7p9\n-----END PGP SIGNATURE-----\n"
        md = conv(eml(text="x", attach=[("signature.asc", sig, "application", "pgp-signature"),
                                        ("LICENSE.txt", b"PRODUCT LICENSE\nIMPORTANT: READ CAREFULLY\n1. DEFINITIONS.\n", "text", "plain")]).as_bytes(), ".eml")
        self.assertEqual(heads(md), [(1, "Report"), (2, "첨부: signature.asc"), (2, "첨부: LICENSE.txt")])
        self.assertNotIn("\\-----", md)

    @mock.patch.dict(os.environ, {"ATPARSER_MAIL_NESTED": "1"})
    def test_depth_is_limited(self):
        e3 = eml(text="level three")
        e2 = eml(text="level two", attach=[e3])
        e1 = eml(text="level one", attach=[e2])
        md = conv(eml(text="level zero", attach=[e1]).as_bytes(), ".eml")
        self.assertIn("level one", md)
        self.assertNotIn("level three", md)

    def test_unnamed_part_and_extra_text_part(self):
        m = EmailMessage()
        m["Subject"], m["From"], m["To"] = "S", "a@b.c", "d@e.f"
        m.set_content("first part")
        m.add_attachment(b"%PDF-1.4 nothing", maintype="application", subtype="pdf")
        md = conv(m.as_bytes(), ".eml")
        self.assertIn("first part", md)
        self.assertIn("첨부", md)


class Damaged(unittest.TestCase):
    def test_truncated_msg_is_read_or_reported_never_crashes(self):
        raw = M.msg_bytes(subject="Long", sender="Ann", body="body " * 400, attachments=[dict(name="a.png", data=PNG * 80)])
        rnd = random.Random(5)
        for cut in [64, 600, 1500, len(raw) // 2, len(raw) - 100]:
            for data in (raw[:cut], bytes(b ^ (rnd.randrange(256) if rnd.random() < .002 else 0) for b in raw[:cut])):
                try:
                    conv(data, ".msg")
                except UnsupportedFormat:
                    pass

    def test_eml_garbage(self):
        for raw in (b"", b"\x00\xff" * 50, b"Subject: =?bad?x?zz?=\n\nbody\xff", b"Content-Type: multipart/mixed\n\n--x\n\n--x--"):
            try:
                conv(raw, ".eml")
            except UnsupportedFormat:
                pass

    def test_broken_attachment_does_not_lose_the_mail(self):
        m = eml(text="mail body", attach=[("bad.docx", b"PK\x03\x04 not a zip", "application", "octet-stream")])
        md = conv(m.as_bytes(), ".eml")
        self.assertIn("mail body", md)
        self.assertIn("첨부: bad.docx", md)


class BlankLineBreaks(unittest.TestCase):
    def paras(self, html):
        return [b["text"] for b in mail._body_blocks(html, None)]

    def test_double_br_ends_the_paragraph(self):
        self.assertEqual(self.paras("<b>One.</b> <br/> <br/><font color=blue>Two</font>"), ["One.", "Two"])
        self.assertEqual(self.paras("A<br><br><br>B"), ["A", "B"])

    def test_single_br_stays_a_soft_break(self):
        self.assertEqual(self.paras("<p>A<br>B</p>"), ["A\nB"])
        self.assertEqual(self.paras("<p>the report is<br>attached.</p>"), ["the report is attached."])

    def test_inside_cell_and_item_nothing_is_cut(self):
        out = mail._body_blocks("<table><tr><td>a<br><br>b</td></tr></table><ul><li>x<br><br>y</li></ul>", None)
        self.assertTrue(all("\ue000" not in str(b) for b in out))
        self.assertIn("x y", " ".join(b.get("text") or "" for b in out))

    def test_msg_html_body(self):
        raw = M.msg_bytes(subject="S", sender="Ann", html="<div>One<br><br>Two</div>")
        md = conv(raw, ".msg")
        self.assertRegex(md, r"One\n\nTwo")


class MapiAddresses(unittest.TestCase):
    def test_who(self):
        self.assertEqual(mail._who("Ann", "user1@example.com"), "Ann <user1@example.com>")
        self.assertEqual(mail._who("user1@example.com", "user1@example.com"), "user1@example.com")
        self.assertEqual(mail._who("Ann", ""), "Ann")

        self.assertEqual(mail._who("Ann <user1@example.com>", "user1@example.com"), "Ann <user1@example.com>")

    def mail_with_people(self, **more):
        kw = dict(subject="S", sender="Ann", sender_smtp="user1@example.com", to="Bob; Carl", cc="Dora", body="Hello",
                  recipients=[(1, "Bob", "user6@example.com"), (1, "Carl", "user7@example.com"), (2, "Dora", "user8@example.com")])
        return M.msg_bytes(**dict(kw, **more))

    def test_addresses_are_printed(self):
        md = conv(self.mail_with_people(), ".msg").replace("&lt;", "<").replace("&gt;", ">")
        for line in ("Ann <user1@example.com>", "Bob <user6@example.com>; Carl <user7@example.com>", "Dora <user8@example.com>"):
            self.assertIn(line, md)

    def test_recipients_without_a_display_string(self):
        md = conv(self.mail_with_people(to="", cc=""), ".msg")
        self.assertIn("user7@example.com", md)
        self.assertIn("user8@example.com", md)

    def test_nobody_gets_lost(self):
        md = conv(self.mail_with_people(to="Bob; Carl; Eve"), ".msg")
        self.assertIn("Eve", md)

    def test_a_display_string_with_all_addresses_stays(self):
        md = conv(self.mail_with_people(to="Bob <user6@example.com>, Carl <user7@example.com>"), ".msg").replace("&lt;", "<").replace("&gt;", ">")
        self.assertIn("Bob <user6@example.com>, Carl <user7@example.com>", md)

    def test_names_alone_as_an_option(self):
        with mock.patch.dict(os.environ, {"ATPARSER_MAIL_ADDR": "0"}):
            self.assertNotIn("@", conv(self.mail_with_people(), ".msg"))


class StoredValues(unittest.TestCase):
    def test_a_stored_time_has_seconds_and_its_zone(self):
        md = conv(M.msg_bytes(subject="S", sender="Ann", body="x", date=(2026, 5, 8, 8, 6)), ".msg")
        self.assertIn("날짜: 2026-05-08 08:06:00 UTC", md)

    def test_date_of_the_transport_header_when_no_time_is_stored(self):
        head = b"Received: from a\r\nDate: Fri, 08 May 2026 17:06:00 +0900\r\nSubject: S\r\n"
        md = conv(M.msg_bytes(subject="S", body="x", raw=[("007D", head)]), ".msg")
        self.assertIn("날짜: Fri, 08 May 2026 17:06:00 +0900", md)
        md = conv(M.msg_bytes(subject="S", body="x", raw=[("007D", head)], date=(2026, 5, 8, 8, 6)), ".msg")
        self.assertIn("날짜: 2026-05-08 08:06:00 UTC", md)
        self.assertNotIn("날짜", conv(M.msg_bytes(subject="S", body="x", raw=[("007D", b"Date: soon\r\n")]), ".msg"))

    def test_eight_bit_strings_by_code_page_and_language(self):
        ru, de = "Отчёт за март", "Größe für März"
        for longs in ([(0x3FFD, 1251)], [(0x3FF1, 0x419)], [(0x3FDE, 1251)]):
            md = conv(M.msg_bytes(raw=[("0037", ru.encode("cp1251")), ("1000", b"text")], longs=longs), ".msg")
            self.assertIn("# " + ru, md, longs)
        md = conv(M.msg_bytes(raw=[("0037", de.encode("cp1252")), ("1000", ru.encode("cp1251"))], longs=[(0x3FF1, 0x407), (0x3FDE, 1251)]), ".msg")
        self.assertIn("# " + de, md)
        self.assertIn(ru, md)
        for decl, enc in ((b'"koi8-r"', "koi8-r"), (b'\\"koi8-r\\"', "cp1251")):
            h = b"<html><meta charset=" + decl + b"><body><p>" + ru.encode(enc) + b"</p></body></html>"
            self.assertIn(ru, conv(M.msg_bytes(subject="S", raw=[("1013", h)], longs=[(0x3FDE, 1251)]), ".msg"), decl)

    def test_sender_that_is_stored_only_as_sent_for(self):
        rep = [("0042", b"Ann Lee"), ("5D02", b"ann@example.org")]
        self.assertIn("보낸 사람: Ann Lee <ann@example.org>", html.unescape(conv(M.msg_bytes(subject="S", body="x", raw=rep), ".msg")))
        rep = [("0042", b"Ann Lee"), ("0064", b"SMTP"), ("0065", b"ann@example.org")]
        self.assertIn("보낸 사람: Ann Lee <ann@example.org>", html.unescape(conv(M.msg_bytes(subject="S", body="x", raw=rep), ".msg")))
        rep = [("0042", b"Ann Lee"), ("0064", b"EX"), ("0065", b"/o=Org/cn=ann")]
        self.assertIn("보낸 사람: Ann Lee\n", html.unescape(conv(M.msg_bytes(subject="S", body="x", raw=rep), ".msg")) + "\n")
        md = html.unescape(conv(M.msg_bytes(subject="S", body="x", sender="Bob", raw=rep), ".msg"))
        self.assertIn("보낸 사람: Bob", md)
        self.assertNotIn("Ann", md)

    def test_a_latin_code_page_does_not_stop_the_detection(self):
        ko = "회의 일정을 알려 드립니다"
        md = conv(M.msg_bytes(raw=[("0037", ko.encode("cp949")), ("1000", b"text")], longs=[(0x3FFD, 1252)]), ".msg")
        self.assertIn("# " + ko, md)


class EmbeddedMessageName(unittest.TestCase):
    def raw(self):
        inner = M.msg_node(subject="Inner subject", sender="Zed", body="inner body", header=24)
        return M.msg_bytes(subject="Outer", sender="Ann", body="outer body", attachments=[dict(name="fwd.msg", embedded=inner)]) \
            if "embedded" in M.msg_bytes.__code__.co_names or True else b""

    def test_default_silent_option_names_it(self):
        try:
            raw = self.raw()
        except Exception:
            self.skipTest("fixture has no embedded message")
        with mock.patch.dict(os.environ, {"ATPARSER_MAIL_NESTED": "0"}):
            self.assertNotIn("첨부: fwd.msg", conv(raw, ".msg"))
        with mock.patch.dict(os.environ, {"ATPARSER_MAIL_NESTED": "0", "ATPARSER_MAIL_EMBNAME": "1"}):
            md = conv(raw, ".msg")
        self.assertIn("첨부: fwd.msg", md)
        self.assertNotIn("inner body", md)


if __name__ == "__main__":
    unittest.main()
