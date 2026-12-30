"""Text encoding detection."""
import os
import random
import sys
import tempfile
import unittest
from pathlib import Path

os.environ.setdefault("ATPARSER_HEADING_MODEL", "off")
os.environ.setdefault("ATPARSER_HEADING_MODEL_KO", "off")
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from atparser import textenc  # noqa: E402
from atparser.convert import _txt_head, convert, detect  # noqa: E402
from atparser.docmeta import _text_decode  # noqa: E402
from atparser.formats.html import decode  # noqa: E402

KO = "우편함 열쇠를 잃어버린 세대는 경비실에서 새 열쇠를 받으세요.\n승강기 공사는 다음 달 둘째 주에 끝납니다.\n번호,품목,수량\n1,화분 받침,12\n2,빨래 건조대,7\n"
ZH = "丢失信箱钥匙的住户请到门卫室领取新钥匙。\n电梯维修将在下个月第二周结束。\n编号,名称,数量\n1,花盆托,12\n2,晾衣架,7\n"
TW = "遺失信箱鑰匙的住戶請到警衛室領取新鑰匙。\n電梯維修將在下個月第二週結束。\n編號,名稱,數量\n1,花盆托,12\n2,曬衣架,7\n"
JA = "郵便受けの鍵をなくした方は、守衛室で新しい鍵を受け取ってください。\nエレベーターの工事は来月の第二週に終わります。\n番号,品名,数量\n1,植木鉢の受け皿,12\n2,物干し台,7\n"
DE = "Wer den Schlüssel für den Briefkasten verloren hat, erhält beim Pförtner einen neuen.\nNr.,Größe,Stück\n1,Blumentöpfe,12\n2,Wäscheständer – klein,7\n"
FR = "Les locataires ayant égaré leur clé s’adressent à la loge.\nN°,Désignation,Quantité\n1,Soucoupe à fleurs,12\n2,Séchoir d’appartement,7 €\n"
EN = "“Lost keys” – ask at the porter’s lodge…\nItem,Price\nFlower pot,£12\nClothes horse,€7\nKeep below 25 °C,\n"
OLD = {"cp949": KO, "gb18030": ZH, "gbk": ZH, "big5": TW, "cp932": JA, "euc_jp": JA}
WIDE = ("utf-16-le", "utf-16-be")
ALL = [(t, e) for e, t in OLD.items()] + [(t, "cp1252") for t in (DE, FR, EN)] + [(t, e) for t in (KO, ZH, TW, JA, DE, FR, EN) for e in WIDE]


def setUpModule():
    global _OLD
    _OLD = os.environ.get("ATPARSER_HCONV")
    os.environ["ATPARSER_HCONV"] = "+enccp1252"


def tearDownModule():
    os.environ.pop("ATPARSER_HCONV")
    if _OLD is not None:
        os.environ["ATPARSER_HCONV"] = _OLD


def run(data, name, mode="parser"):
    with tempfile.TemporaryDirectory() as t:
        p = Path(t, name)
        p.write_bytes(data)
        convert(str(p), t, page_md=str(Path(t, "o.md")), mode=mode, log=None)
        return Path(t, "o.md").read_text(encoding="utf-8")


def head(data):
    with tempfile.TemporaryDirectory() as t:
        p = Path(t, "x.txt")
        p.write_bytes(data)
        return _txt_head(str(p)), detect(str(p))


class Reads(unittest.TestCase):
    def test_every_encoding(self):
        for t, e in ALL:
            self.assertEqual(decode(t.encode(e)), t, e)
            self.assertEqual(head(t.encode(e))[1], "txt", e)

    def test_long(self):
        for t, e in ALL:
            self.assertEqual(decode((t * 3000).encode(e)), t * 3000, e)

    def test_two_words(self):
        for t, e in (("화분 받침,12", "cp949"), ("빨래\n", "cp949"), ("花盆托,晾衣架", "gb18030"), ("钥匙\n电梯,12", "gb18030"), ("鑰匙,電梯維修", "big5"), ("エレベーター", "cp932"), ("植木鉢の受け皿", "euc_jp"),
                     ("Größe", "cp1252"), ("clé", "cp1252"), ("£5", "cp1252"), ("25 °C", "cp1252"), ("d’eau", "cp1252"), ("화분,받침", "utf-16-le"), ("花盆托,晾衣架", "utf-16-be"), ("Größe", "utf-16-le")):
            self.assertEqual(decode(t.encode(e)), t, (t, e))

    def test_few_letters_among_numbers(self):
        rows = "\n".join(f"{i},{i * 7},{i * 13 % 97}" for i in range(400))
        for w, e in (("합계,금액,비고", "cp949"), ("合计,金额,备注", "gb18030"), ("合計,金額,備註", "big5"), ("合計,金額,備考です", "cp932"), ("合計,金額,メモ", "euc_jp"), ("Größe,Stück,Prüfung", "cp1252")):
            for wide in ("", "utf-16-le"):
                t = w + "\n" + rows
                self.assertEqual(decode(t.encode(wide or e)), t, (w, wide or e))

    def test_utf8_and_marks_are_not_guessed(self):
        for t in (KO, ZH, TW, JA, DE, FR, EN, "é", "°C", "при", "Дата;Сумма", "Ελλάδα", "שלום", "ไทย", "plain", "Lamp lit the rooms", ""):
            for e in ("utf-8", "utf-8-sig", "utf-16"):
                self.assertEqual(decode(t.encode(e)), t, (t[:10], e))
            self.assertEqual(decode(b"\xfe\xff" + t.encode("utf-16-be")), t)

    def test_iso_2022(self):
        self.assertEqual(decode(JA.encode("iso2022_jp")), JA)
        self.assertEqual(decode("경비실에서 받으세요".encode("iso2022_kr")), "경비실에서 받으세요")

    def test_metadata_names_the_encoding(self):
        self.assertEqual([_text_decode(t.encode(e))[1] for t, e in ((KO, "cp949"), (ZH, "gbk"), (TW, "big5"), (JA, "euc_jp"), (FR, "cp1252"), (ZH, "utf-16-le"))],
                         ["cp949", "gb18030", "big5hkscs", "euc_jp", "cp1252", "utf-16-le"])


class switched:
    def __init__(self, value):
        self.value = value

    def __enter__(self):
        self.old = os.environ.get("ATPARSER_HCONV")
        os.environ["ATPARSER_HCONV"] = self.value

    def __exit__(self, *e):
        if self.old is None:
            del os.environ["ATPARSER_HCONV"]
        else:
            os.environ["ATPARSER_HCONV"] = self.old


class Korean(unittest.TestCase):
    WORDS = ("현관 비밀번호 변경 안내 난방비 정산 화단 가꾸기 회원 모집 음식물 쓰레기 배출 요일 놀이터 모래 소독 택배 보관함 사용법 층간 소음 민원 접수 헬스장 운영 시간 승강기 교체 투표 결과 "
             "박하늘 김서준 최유나 정다운 한별 윤슬기 뛰어 쌓인 꽃밭 넓은 앉아 읽는 값싼 흙길 닭장 젊은 끓는 몫 괜찮습니다 됐습니다 뵙겠습니다 쐐기 훼손 웹사이트").split()

    def test_words_and_lines(self):
        r = random.Random(4)
        texts = self.WORDS + [r.choice((" ", ",", "\n")).join(r.choice(self.WORDS) for _ in range(n)) for n in (2, 3, 5, 20, 300) for _ in range(30)]
        for t in texts:
            self.assertEqual(decode(t.encode("cp949")), t)
        with switched("-enccompare"):
            self.assertEqual({t for t in texts if decode(t.encode("cp949")) != t}, {"몫"})

    def test_signs_and_hanja(self):
        for t in ("□ 추진 배경\n ○ 난방비(원/㎡) ※ 부가세 별도\n", "靑松書院 회칙 序文\n제1조 ① 書庫는 會員에게 연다.\n", "담당　　홍길동　(044-000-0001)", "「화단법」 제2조·제3조", "ㅇ 일시: ’26. 1. 5.(월) ～ 1. 9.(금)"):
            self.assertEqual(decode(t.encode("cp949")), t)


class Damaged(unittest.TestCase):
    def test_a_field_cut_inside_a_character(self):
        for e, t in OLD.items():
            good = t.encode(e)
            i = good.index("\n1,".encode(e))
            b = good[:i - 1] + good[i:]
            got = decode(b)
            self.assertEqual([x for x in got.split("\n") if x in t.split("\n")], [x for x in t.split("\n") if x != t[:t.index("\n1,")].split("\n")[-1]], e)
            self.assertEqual(head(b)[1], "txt")

    def test_two_sources_in_one_file(self):
        a, b = KO.split("\n")[:2]
        self.assertEqual(decode(a.encode("cp949") + b"\n" + b.encode("utf-8")), a + "\n" + b)
        self.assertEqual(decode(a.encode("utf-8") + b"\n" + b.encode("cp949")), a + "\n" + b)
        self.assertEqual(decode((ZH * 4).encode("utf-8") + ZH.encode("gb18030")), ZH * 5)

    def test_zero_bytes_and_end_mark(self):
        for t, e in ((KO, "cp949"), (ZH, "gb18030"), (FR, "cp1252"), (KO, "utf-8")):
            for b in (t.encode(e) + bytes(900), t.encode(e) + b"\x1a", t.encode(e)[:0] + b"\0" + t.encode(e)):
                self.assertEqual(decode(b), t, e)
                self.assertEqual(head(b)[1], "txt")

    def test_odd_utf16(self):
        self.assertEqual(decode(KO.encode("utf-16-le") + b"\n").rstrip("\n"), KO.rstrip("\n"))

    def test_euro_of_gbk(self):
        self.assertEqual(decode("价格 ".encode("gbk") + b"\x80" + "5，数量十二，名称花盆托".encode("gbk")), "价格 €5，数量十二，名称花盆托")

    def test_binary_is_refused(self):
        r = random.Random(6)
        for b in (bytes(r.randrange(256) for _ in range(5000)), b"\x01\x02\x03" * 40, bytes(64) + b"\x07\x00\x03" * 90, b"\x1f\x8b\x08" + bytes(r.randrange(256) for _ in range(300))):
            self.assertEqual(head(b), (None, "unknown"))

    def test_encodings_outside_the_list_stay_as_they_were(self):
        ru = "Ключи от почтового ящика выдаёт вахтёр.\nНомер;Наименование;Количество\n1;Поддон для цветов;12\n"
        self.assertEqual(head(ru.encode("cp1251")), (None, "unknown"))
        self.assertEqual(decode(ru.encode("cp1251")), ru.encode("cp1251").decode("latin-1"))
        self.assertEqual(decode(ru.encode("cp1251"), "windows-1251"), ru)
        self.assertEqual(decode(b"<meta charset=koi8-r>" + ru.encode("koi8-r"))[21:], ru)


class Declared(unittest.TestCase):
    def page(self, t, e, label=""):
        return (f'<html><head><meta charset="{label}">' if label else "<html><head>").encode() + f"<title>x</title></head><body><p>{t}</p></body></html>".encode(e)

    def test_right_wrong_and_missing(self):
        for t, e, right in ((KO, "cp949", "euc-kr"), (ZH, "gb18030", "gb2312"), (TW, "big5", "big5"), (JA, "cp932", "shift_jis"), (JA, "euc_jp", "euc-jp"), (DE, "cp1252", "iso-8859-1")):
            for label in ("", right, "utf-8", "iso-8859-1", "euc-kr", "no-such-name"):
                self.assertIn(t, decode(self.page(t, e, label)), (e, label))

    def test_short_text_follows_the_declaration(self):
        for t, e, label in (("钥匙", "gb18030", "gbk"), ("胶带", "gb18030", "gb2312"), ("回覆", "big5", "big5"), ("単価", "euc_jp", "euc-jp")):
            self.assertIn(t, decode(self.page(t, e, label)))
            self.assertEqual(decode(t.encode(e), label), t)


class Thai(unittest.TestCase):
    def test_letters_of_one_byte(self):
        t = "ลำดับ,เครื่องมือ,ราคา\n1,บันได,120\n2,สว่าน,250\n3,เลื่อย,90\n"
        self.assertEqual(textenc.read(t.encode("cp874")), (t, "cp874"))

    def test_only_when_the_other_readings_make_no_sense(self):
        for t, enc in (("공구 목록과 사다리 가격", "cp949"), ("工具清单和梯子的价格", "gb18030"), ("工具の一覧とはしごの値段", "euc_jp"), ("工具清單和梯子的價格", "big5")):
            self.assertEqual(textenc.read(t.encode(enc))[0], t)
        rows = ["Größe,Stück", "Prüfung,fünf", "Séchoir,été", "Clé égarée,trois", "Käse,groß", "Señal,años"]
        for k in range(2, 6):
            self.assertEqual(textenc.read("\n".join(rows[:k]).encode("cp1252") + b"\n" + "\n".join(rows[k:]).encode("utf-8"))[0], "\n".join(rows), k)

    def test_damaged_text_never_raises(self):
        rnd = random.Random(7)
        for t, enc in ((KO, "cp949"), (ZH, "gb18030"), (TW, "big5"), (JA, "euc_jp"), (DE, "cp1252"), ("ลำดับ,เครื่องมือ\n1,บันได\n", "cp874")):
            for _ in range(60):
                b = bytearray(t.encode(enc)[:rnd.randint(4, 120)])
                for _ in range(rnd.randint(1, 5)):
                    b.insert(rnd.randrange(len(b)), rnd.choice((0x80, 0x81, 0xC0, 0xE9, 0xFE, 0xFF)))
                decode(bytes(b))
                textenc.head(bytes(b))


class PageTitle(unittest.TestCase):
    def test_metadata_in_the_reading_of_the_page(self):
        from atparser import docmeta
        for t, enc in (("社区图书馆的工具出借清单", "gb18030"), ("공구 대여 목록 안내", "cp949"), ("図書館の工具貸出一覧", "cp932"), ("Liste d’outils à prêter", "cp1252")):
            page = "<html><head><title>%s</title></head><body><p>%s</p></body></html>" % (t, t)
            self.assertIn("<title>%s</title>" % t, docmeta._html_decode(page.encode(enc)), enc)


class Signs(unittest.TestCase):
    def test_default(self):
        with switched(""):
            for t in (FR, EN, DE):
                b = t.encode("cp1252")
                self.assertEqual(decode(b), b.decode("latin-1"))
                self.assertEqual(head(b)[1], "txt")
            self.assertEqual(decode("d’eau".encode("cp1252")), "d\x92eau")
            self.assertEqual(head("d’eau".encode("cp1252"))[1], "txt")
            mixed = "Séchoir d’appartement\n".encode("cp1252") * 4 + "Clé égarée\n".encode("utf-8")
            self.assertIn("Clé égarée", decode(mixed))
        self.assertEqual(decode("d’eau".encode("cp1252")), "d’eau")


class Files(unittest.TestCase):
    def test_all_text_formats(self):
        for t, e in ((KO, "cp949"), (ZH, "gb18030"), (TW, "big5"), (JA, "euc_jp"), (JA, "cp932"), (FR, "cp1252"), (EN, "cp1252"), (KO, "utf-16-le"), (ZH, "utf-16-be")):
            first, *_, last = t.strip().split("\n")
            table = t[t.index("\n", t.index("\n1,") - 14) + 1:] if "\n1," in t else t.split("\n", 1)[1]
            for name in ("a.csv", "a.txt", "a.md", "a.html"):
                body = table if name == "a.csv" else f"<html><body><p>{first}</p><p>{last}</p></body></html>" if name == "a.html" else t
                out = run(body.encode(e), name)
                for x in last.split(","):
                    self.assertIn(x, out, (e, name))
                if name != "a.csv":
                    self.assertIn(first, out, (e, name))

    def test_no_extension(self):
        self.assertIn("| 花盆托 |", run("编号,名称,数量\n1,花盆托,12\n2,晾衣架,7\n3,门垫,4\n".encode("gb18030"), "liste"))

    def test_switch(self):
        t = ZH.split("\n")[0]
        self.assertEqual(decode(t.encode("gb18030")), t)
        with switched("-enccompare"):
            self.assertTrue(decode(t.encode("gb18030")).startswith("땔呵斤芎"))


if __name__ == "__main__":
    unittest.main()
