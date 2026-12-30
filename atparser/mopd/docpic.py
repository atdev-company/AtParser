"""Decides whether the text of a picture belongs to the body or to its figure."""
import functools
import html
import os
import re
import unicodedata

import numpy as np

from . import boxes, core, letters, mocks, poster

RULES = ("table", "listed", "formula", "code", "receipt", "written", "wrapped", "screen", "drawing", "heatmap", "tiles", "month", "label", "signed", "typed", "boxes")
_SET = os.environ.get("ATPARSER_DOCPIC", ",".join(r for r in RULES if r != "listed"))
ACTIVE = frozenset(() if _SET == "0" else (r.strip() for r in _SET.split(",")))

_MARKS = {"logo", "stamp", "seal", "signature", "qr_code", "bar_code", "icon"}


def _width(text):
    return sum(2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in text.strip())


def _plain(block):
    text = re.sub(r"</t[dh]\s*>", "\t", block, flags=re.I)
    return html.unescape(core._TAG.sub("", re.sub(r"</tr\s*>|<br\s*/?>", "\n", text, flags=re.I)))


def _lines(parts):
    return [v for b in parts if core.kind(b) not in ("figure", "table", "formula") for line in core._TAG.sub("", b).splitlines()
            if (v := re.sub(r"^\s*(?:#{1,6}|[-*+])\s+", "", line).strip())]


def _printed(figures):
    return "\n".join(re.findall(r"<picture_text>(.*?)</picture_text>", "\n".join(figures), re.S | re.I))


def _sentence(line):
    letters = sum(c.isalpha() for c in line)
    return _width(line) >= 40 and letters >= .6 * len(line.replace(" ", "")) and len(line.split()) >= 4 or (
        _width(line) >= 40 and letters >= .75 * len(line) and any("\u3040" <= c <= "\u30ff" or "\u4e00" <= c <= "\u9fff" for c in line))


_CONTROLS = frozenset(w for v in (
    "file|edit|view|insert|format|tools|window|help|search|save|save as|save changes|cancel|ok|close|delete|remove|add|apply|next|back|refresh|undo|redo|copy|paste|print|export|import|settings|"
    "preferences|options|log in|login|log out|logout|sign in|sign out|sign up|register|submit|home|menu|share|send|reply|reply all|forward|inbox|sent|drafts|spam|trash|archive|compose|download|upload|"
    "new|open|run|debug|terminal|browse|start|stop|reset|dashboard|notifications|profile|account|my account|desktop|downloads|documents|< back|next >|filter|filters|sort|sort by|select all|load more|"
    "show more|read more|see all|view all|learn more|subscribe|follow|like|comment|add to cart|buy now|checkout|cart|contact us|about us|remember me|forgot password?|username|password|e-mail address|"
    "rename|move to|duplicate|allow|deny|accept|decline|retry|continue|skip|finish|confirm|create|update|install|uninstall|enable|disable|page layout|formulas|data|review|references|mailings|"
    "slide show|transitions|animations|explorer|extensions|problems|output|debug console|type a message|mute|chats|calls|contacts|today|yesterday|this pc|date modified|last modified|recycle bin|quick access|network",
    "파일|편집|보기|삽입|서식|도구|창|도움말|검색|저장|취소|확인|닫기|삭제|추가|적용|다음|이전|뒤로|새로고침|복사|붙여넣기|인쇄|내보내기|가져오기|설정|환경 설정|환경설정|옵션|로그인|로그아웃|회원가입|"
    "홈|메뉴|공유|보내기|답장|전달|받은 편지함|받은편지함|보낸 편지함|보낸편지함|임시보관함|스팸함|휴지통|메일 쓰기|메일쓰기|다운로드|업로드|새로 만들기|열기|실행|시작|중지|초기화|대시보드|알림|바탕 화면|"
    "찾아보기|등록|수정|조회|예|아니오|필터|정렬|전체 선택|전체선택|더보기|더 보기|구독|좋아요|댓글|장바구니|구매하기|바로구매|결제하기|마이페이지|고객센터|자주 묻는 질문|비밀번호 찾기|아이디 찾기|"
    "로그인 상태 유지|아이디|비밀번호|이름 바꾸기|허용|거부|동의|다시 시도|계속|건너뛰기|완료|만들기|업데이트|설치|제거|페이지 레이아웃|수식|데이터|검토|메시지를 입력하세요|메시지 입력|채팅|친구|통화|"
    "내 pc|수정한 날짜|즐겨찾기|전체메뉴|전체 메뉴|통합검색|엑셀 다운로드|신규|목록|상세보기",
    "ファイル|編集|表示|挿入|書式|ツール|ウィンドウ|ヘルプ|検索|保存|キャンセル|閉じる|削除|追加|適用|次へ|戻る|更新|コピー|貼り付け|印刷|設定|ログイン|ログアウト|ホーム|メニュー|共有|送信|開く|実行|はい|いいえ|"
    "返信|転送|受信トレイ|下書き|新規作成|もっと見る|カートに入れる|購入する|マイページ|パスワード|並べ替え|絞り込み",
    "文件|编辑|編輯|視圖|视图|查看|插入|格式|工具|窗口|帮助|說明|搜索|搜尋|保存|儲存|取消|确定|確定|关闭|關閉|删除|刪除|添加|应用|下一步|上一步|刷新|复制|粘贴|打印|导出|导入|设置|設定|登录|登入|注册|"
    "首页|首頁|菜单|分享|发送|打开|运行|开始|停止|回复|转发|收件箱|草稿箱|新建|查看更多|更多|加入购物车|立即购买|购物车|我的|密码|用户名|忘记密码|排序|筛选") for w in v.split("|"))
_COLUMNS = frozenset("name|size|type|date|status|actions|kind|modified|owner|yes|no|general|users|language|theme|privacy|security|overview|이름|크기|유형|종류|상태|작업|작성자|조회수".split("|"))
_ADDRESS = re.compile(r"^\W*(?:https?://|www\.)\S+$|^[A-Z]:\\\S*|^(?:~|/home|/Users|/usr|/etc)/\S*$", re.I)
_PROMPT = re.compile(r"^(?:\(\w[\w.-]*\)\s*)?(?:PS\s+)?(?:[\w.-]+@[\w.-]+[:\s][^\s$#%]*\s?[$#%]|[A-Za-z]:\\[^>\n]*>|root@\S+)(?:\s|$)|^PS\s+[A-Z]:\\|^(?:\$|>>>|C>)\s+[a-z./]")
_STATUS = re.compile(r"\b(?:Ln|Line|줄|行)\s*\d+,?\s*(?:Col|Column|열|列)\s*\d+|=(?:SUM|AVERAGE|IF|VLOOKUP|COUNT)\(|\bUTF-8\b|\b(?:Ctrl|Cmd|Alt)\s?\+\s?\w|\b\d+\s?[-–]\s?\d+ of \d+\b|\bShowing \d+|"
                     r"^(?:Home|홈|HOME)\s*[>›/»]\s*\S|^[◀«‹<]?\s*(?:Previous|Prev|이전)?\s*1\s+2\s+3\b.*(?:Next|다음|[>›»▶]|\.\.\.|…)|^(?:Inbox|받은 ?편지함)\s*\(?\d+|\bAll rights reserved\b|\b(?:[345]G|LTE|Wi-?Fi)\s+\d{1,3}\s?%", re.I)


def _controls(parts):
    found, other, first, linked, arrows = set(), 0, True, False, 0
    for block in parts:
        if core.kind(block) == "figure":
            words = [v.strip().lower() for v in _printed([block]).splitlines() if v.strip()]
            other += 2 * (2 <= len(words) <= 6 and all(w in _CONTROLS for w in words) and len(parts) > 1)
        inside = core.kind(block) == "table"
        rows = [line.split("\t") for line in _plain(block).splitlines()]
        if inside and any([re.sub(r"\W", "", v) for v in row if v.strip()][:3] == ["A", "B", "C"] for row in rows[:3]) and {"1", "2"} <= {row[0].strip() for row in rows}:
            other += 5
        for unit in (u for row in rows for u in row):
            arrows += bool(re.search(r"(?:^|\s)[›>]\s*$", unit))
            unit = re.sub(r"^\s*(?:#{1,6}|[-*+▸▾☰✕×•·]|[☐☑□■○●])\s*|[\s▾▼✕×…:]+$", "", unit).strip()
            low = unit.lower()
            if low in _CONTROLS or low in _COLUMNS and not inside:
                found.add(low)
                continue
            words = [w for w in re.split(r"[\s|·/]+", low) if w]
            known = [w for w in words if w in _CONTROLS]
            if len(known) >= 3 and len(known) >= .6 * len(words):
                found.update(known)
            if _ADDRESS.match(unit) and not linked:
                other, linked = other + (3 if first else 1), True
            first = first and not unit
            other += bool(_STATUS.search(unit))
    return len(found) + other + (4 if arrows >= 3 else 0)


def _screen(parts):
    lines = _lines(parts) or _plain("\n".join(parts)).splitlines()
    prompts = sum(bool(_PROMPT.match(v)) for v in lines)
    return 9 if prompts >= 2 or prompts and len(lines) <= 12 else _controls(parts)


_WORD = r"[\w$.@\[\]'\"]+"
_STATEMENT = re.compile(r"\s*(?!</?(?:page_|picture_|fig|table\b))(?:" + "|".join((
    r"(?:for|foreach|while|if|elif|else|elsif|unless|def|class|with|try|catch|except|finally|rescue|async def|switch|match|case|do|loop)\b.*[:{]",
    r"(?:(?:public|private|protected|internal|static|final|abstract|sealed|data|export|default|async|override|inline|pub|const|open)\s+)*"
    r"(?:class|interface|struct|enum|trait|impl|object|module|namespace|fn|fun|func|function|def|sub|Sub|Function)\s+[\w$<].*(?<![.!?])",
    r"(?![^=]*[⁰¹²³⁴-⁹₀-₉])(?:[\w$.\[\]'\"<>*&?]+\s+){0,4}" + _WORD + r"(?:\([^()]*\)[\w.]*)?(?:,\s*[\w$.\[\]]+)*(?::\s*[\w<>\[\], ?]+)?\s*(?:[-+*/%|&^:?.]?=|<-)(?!=)\s*"
    r"(?!\w+(?:\s+\w+)+(?:\s*\([^()]*\))?\s*$)(?!\?\s*$|[-+±~≈]?\d[\d.,]*(?:\s*°|\s+[^\W\d_][^()\[\]{};\"']*$))\S.*",
    r"(?:return|import|from|package|using|use|include|require|export|throw|raise|yield|let|const|var|val|echo|print|printf|puts|attr_\w+)\b[^!?]*[^.!?\s]",
    r".*[;{}]\s*(?:(?://|/\*|#|--).*)?", r"[{}()\[\]]+[;,)]*", r"(?:end|fi|done|esac|begin|then|else|do|try|pass|break|continue|return)\s*;?",
    r"</?[A-Za-z][\w:-]*(?:\s[^<>]*)?/?>.*", r"<[!?]\S.*>", r"(?://|#(?![#\s]*\d|#)|--|/\*)\s*\S.*", r"(?<=\s)\*(?:/|\s.*)?",
    r"\"[\w .$@/-]+\"\s*:\s*.+", r"[@#.]?[\w.:-]+(?:[ ,>+~]+[.#:]?[\w:-]+)*\s*\{.*", r"[a-z-]+:\s[^;]+;",
    r"[.\w$?!]*(?:\.|::|->|@)?[\w$!]*\([^()]*(?:\([^()]*(?:\([^()]*\)[^()]*)*\)[^()]*)*\)\s*(?:[;,{:+|]|\|>|%>%|->)?\s*(?:(?://|#).*)?",
    r".*;\s*(?:do|then)", r"[\w./]+(?:\s+\S+)?\s+--?[A-Za-z][\w-]*(?:[\s=]\S+){0,6}", r".*\$[({]\w+[)}].*", r"[a-z][\w.-]*:",
    r"(?:SELECT|FROM|WHERE|(?:LEFT |RIGHT |INNER |OUTER |FULL )*JOIN|GROUP BY|ORDER BY|HAVING|INSERT INTO|UPDATE|SET|DELETE FROM|VALUES|CREATE|ALTER|DROP|LIMIT|UNION|AND|OR|ON|WITH)\b.*",
    r"\w+\s+(?:INT|INTEGER|BIGINT|VARCHAR|CHAR|TEXT|DATE|DATETIME|TIMESTAMP|DECIMAL|NUMERIC|BOOLEAN|SERIAL)\b.*",
    r"(?:FROM|RUN|CMD|COPY|ADD|WORKDIR|EXPOSE|ENV|ENTRYPOINT|ARG|USER|VOLUME)\s+\S+.*",
    r"Dim\s+\w+.*", r"End\s+(?:Sub|Function|If|Select|With)", r"(?:For|If|ElseIf|Do While|Select Case)\b.*\b(?:To|Then|=|Case)\b.*", r"Next(?:\s+\w)?",
)) + r")\s*$")
_CODE_SIGN = re.compile(r"[{}();=<>\[\]_$@]|:\s*$|\s--?[a-z]|\"\s*:|&&|\|\||//|/\*|^\s*(?:end|else|do|def|class|try|return|import|from|puts|RUN|FROM|COPY|WORKDIR|EXPOSE|Dim|End|Next)\b")
_PROSE = re.compile(r"(?:[^\W\d_]{2,}[,;:]?\s+){5,}[^\W\d_]{2,}|\$[^$]*(?:\\[a-z]+|[\^_]\{)[^$]*\$")
_NUMBERED = re.compile(r"^\s*(\d{1,5})(?:[\s|.:│]+(.*)|)$")
_KEYED = re.compile(r"\s*(?:- )?[A-Za-z_][\w.-]*:(?:\s|$)|\s*- \S|\s*[A-Za-z_][\w.-]*\s*=\s*\S|\s*\[[\w. -]+\]$|\s*#")


def _without_numbers(lines):
    seen = [(i, m) for i, line in enumerate(lines) if line.strip() and (m := _NUMBERED.match(line))]
    if len(seen) < 3 or len(seen) < .8 * sum(bool(line.strip()) for line in lines):
        return lines
    values = [int(m[1]) for _, m in seen]
    steps = [b - a for a, b in zip(values, values[1:])]
    if sum(1 <= s <= 3 for s in steps) < .85 * len(steps):
        return lines
    rest = [lines[i][m.end(1):] for i, m in seen]
    if all(re.match(r"\s*[|.:│]|$", v) for v in rest):
        rest = [re.sub(r"^\s*[|.:│]", "", v) for v in rest]
    margin = min((len(v) - len(v.lstrip()) for v in rest if v.strip()), default=0)
    out = list(lines)
    for (i, _), v in zip(seen, rest):
        out[i] = v[margin:].rstrip()
    return out


def _running(lines):
    return sum(bool(_PROSE.search(v)) and not re.match(r"\s*(?://|#(?!#)|--|\*|/\*|\"\"\")", v) for v in lines) > .2 * len(lines)


def code_of(text):
    lines = _without_numbers([html.unescape(v) if "&" in v else v for v in re.sub(r"(?m)^ {0,3}(`{3,}|~{3,}).*$", "", text).splitlines()])
    while lines and not lines[0].strip():
        lines.pop(0)
    while lines and not lines[-1].strip():
        lines.pop()
    filled = [v for v in lines if v.strip()]
    if len(filled) < 3:
        return None
    if _running(filled):
        return None
    good = sum(bool(_STATEMENT.match(v)) for v in filled)
    signed = sum(bool(_CODE_SIGN.search(v)) for v in filled)
    if good >= .7 * len(filled) and signed >= .5 * len(filled):
        return lines
    keyed = sum(bool(_KEYED.match(v)) for v in filled)
    nested = any(v[:1] in " \t" for v in filled) or any(re.fullmatch(r"\s*[a-z_][\w.-]*:\s*", v) for v in filled)
    plain = sum(v.strip()[:1].islower() or v.strip()[:1] in "-#_[" for v in filled)
    return lines if len(filled) >= 5 and keyed >= .8 * len(filled) and nested and plain >= .7 * len(filled) else None


_EDITOR = {"", "other", "icon", "logo", "screenshot_from_computer"}
_LETTER = r"\$?[^\W\d_](?:\$?[\^_]\{?[\w+-]{1,3}\}?|[\d₀-₉⁰¹²³⁴-⁹'′]{1,3})?\$?(?:\([^\W\d_]\))?"
_DEFINED = re.compile(rf"\s*(?:[-*•]\s+)?{_LETTER}(?:\s*,\s*{_LETTER})*\s*[=:：]\s*\S")


_WORDED = re.compile(r"[^\W\d_]{2}|[^\W\d_]\d|\d[^\W\d_]|[][(){};]")
_ASKED = re.compile(r"\s*(?:[➜→❯›]\s+\S|[$➜❯›]\s*$|\[[^\[\]]*[@~/][^\[\]]*\]\s?[$#%]|[\w.:\\/()-]*[\w:\\/)]>\s*\S)")


def _typed(figures, body, pixels):
    kinds, words = _kinds(figures), [v.strip() for v in _printed(figures).splitlines() if v.strip()]
    if len(figures) == 1 and _size(body) <= .25 * _size(figures) and kinds <= {"", "other", "natural_image", "infographic", "screenshot_from_computer"}:
        beside, text = _lines(body), _printed(figures)
    elif _size(figures) <= .25 * _size(body) and kinds <= _EDITOR:
        beside, text = words, "\n".join(core._TAG.sub("", b) for b in body)
    else:
        return None
    lines = _without_numbers([html.unescape(v) for v in text.splitlines() if v.strip()])
    if (sum(bool(_WORDED.search(v)) for v in lines) <= .75 * len(lines) or any(_PROMPT.match(v) or _ASKED.match(v) for v in lines)
            or _width(text) > 1.5 * len(text) or not (found := pixels and pixels.typed())):
        return None
    printed, above, below = found
    first, last = (0, len(lines)) if beside else (above, len(lines) - below)
    joined = last - first < max(1, .6 * printed)
    if (joined or max(map(_width, lines)) <= 24) and not any(map(_CODE_SIGN.search, lines)):
        return None
    if joined or _running(lines[first:last]):
        return None if figures else body
    return [*beside, *lines[:first], _fenced(lines[first:last]), *lines[last:]]


def _kinds(figures):
    return {(core._TYPE.search(f) or (0, ""))[1].lower() for f in figures}


def _explained(figures, body):
    lines = _lines(body)
    told = sum(bool(_DEFINED.match(v)) for v in lines)
    return told >= 2 and told >= .5 * len(lines) and bool(_kinds(figures) - _EDITOR - _MARKS)


def _code(figures, body, reading, everything):
    kinds = _kinds(figures)
    if not figures:
        beside, source = [], reading
    elif _size(body) <= .25 * everything and len(figures) == 1:
        beside, source = _lines(body), _printed(figures) if kinds <= {"", "other", "natural_image", "infographic", "screenshot_from_computer"} else ""
    elif _size(figures) <= .25 * everything and kinds <= _EDITOR:
        beside, source = [v.strip() for v in _printed(figures).splitlines() if v.strip()], "\n".join(body)
    else:
        return None
    lines = code_of(source)
    return [*beside, _fenced(lines)] if lines else None


_VALUE = re.compile(r"(.*\S)[ :]+([-+−△▲▼]?[$€£¥₩]?\d[\d,.]*\s?(?:%|\S{0,3})?)")


def _listed(text):
    before, rows, after = [], [], []
    for line in filter(None, map(str.strip, text.splitlines())):
        if line.startswith("- "):
            cells = [_VALUE.fullmatch(v) for v in re.split(r",\s+", line[2:])]
            if after or len(cells) < 3 or not all(cells):
                return None
            rows.append(cells)
        else:
            (after if rows else before).append(line)
    if len(rows) < 3 or any([c[1] for c in r[1:]] != [c[1] for c in rows[0][1:]] for r in rows):
        return None
    heads = [r[0][1].split() for r in rows]
    n = 0
    while all(len(h) > n + 1 and h[-1 - n] == heads[0][-1 - n] for h in heads):
        n += 1
    if not n:
        return None
    grid = [["", " ".join(heads[0][-n:]), *(c[1] for c in rows[0][1:])], *([" ".join(h[:-n]), *(c[2] for c in r)] for h, r in zip(heads, rows))]
    return [*before, "<table border=1>" + "".join("<tr>" + "".join(f"<td>{c}</td>" for c in r) + "</tr>" for r in grid) + "</table>", *after]


_AMOUNT = re.compile(r"(?:[$€£¥₩￥]\s?)?[-+]?\d{1,3}(?:[.,]\d{3})+(?:\.\d{1,2})?(?:\s?원|\s?円|\s?元)?|(?:[$€£¥₩￥]\s?)?\d+[.,]\d{2}(?!\d)|\d+\s?(?:원|円|元)")
_TOTAL = re.compile(r"\b(?:sub\s*-?total|total|amount due|balance|cash|change|vat|tax|visa|mastercard|card)\b|합\s*계|총\s*액|총\s*금액|부가세|과세|결제|카드|현금|거스름|받을|금액|合\s*計|小\s*計|総\s*計|税|お釣|お預|总\s*计|總\s*計|合计|小计|金额|"
                    r"الاجمالي|الإجمالي|المجموع|الضريبة|نقد", re.I)
_WHEN = re.compile(r"\b\d{1,4}[-/.]\d{1,2}[-/.]\d{1,4}\b|\b\d{1,2}:\d{2}|\d{1,2}\s?[A-Z][a-z]{2}\s?'?\d{2}")


def _receipt(parts):
    rows = [v for b in parts if core.kind(b) not in ("figure", "formula") for v in re.sub(r"[\t ]+", " ", _plain(b)).splitlines() if v.strip()]
    paid = [v for v in rows if _AMOUNT.search(v)]
    sums = sum(bool(_TOTAL.search(v)) for v in rows)
    return len(rows) >= 6 and len(paid) >= 3 and (sums >= 1 and any(map(_WHEN.search, rows)) or sum(bool(_TOTAL.search(v)) for v in paid) >= 2)


HINTED = 8
TYPED = .75


class Pixels:
    def __init__(self, image):
        self._image, self._a, self._signs = image, None, None

    def _picture(self):
        if callable(self._image):
            self._image = self._image()
        return self._image

    def _array(self):
        if self._a is None:
            im = self._picture().convert("RGB")
            k = 720 / max(im.size)
            if k < 1:
                im = im.resize([max(8, round(v * k)) for v in im.size], 4)
            self._a = np.asarray(im).astype(np.int16)
        return self._a

    def __bool__(self):
        return self._image is not None

    def typed(self):
        fit, *lines = letters.columns(self._picture())
        return lines if fit >= TYPED else None

    def signs(self):
        if self._signs is None:
            self._signs = boxes.signs(self._picture())
        return self._signs

    def window_buttons(self):
        return bool(self._picture()) and mocks.window_buttons(self._picture())

    def hinted_lines(self):
        return mocks.hinted_lines(self._picture()) if self._picture() else 0

    def plain(self):
        dark, coloured = self.panels() or (1., 1.)
        return dark <= .1 and coloured <= .14

    def fills(self):
        a, t = self._array(), 6
        h, w = a.shape[0] // t, a.shape[1] // t
        if h < 3 or w < 3:
            return 0, 0., 0.
        T = np.sort(a[:h * t, :w * t].reshape(h, t, w, t, 3).swapaxes(1, 2).reshape(h, w, t * t, 3), axis=2)
        flat, mid = (T[:, :, -4] - T[:, :, 3]).max(-1) <= 22, T[:, :, t * t // 2]
        step = np.abs(mid[:, 1:] - mid[:, :-1]).max(-1)[flat[:, 1:] & flat[:, :-1]]
        soft = float(((step >= 2) & (step <= 14)).mean()) if step.size else 0.
        left, shares = mid[flat], []
        while len(left) and len(shares) < 40:
            q = left // 12
            code = q[:, 0] * 1024 + q[:, 1].astype(np.int32) * 32 + q[:, 2]
            v, n = np.unique(code, return_counts=True)
            near = np.abs(left - left[code == v[n.argmax()]].mean(0)).max(-1) <= 14
            if near.sum() < max(3, .004 * h * w):
                break
            shares.append(near.sum() / (h * w))
            left = left[~near]
        return len(shares), float(sum(shares[1:])), soft

    def text_height(self):
        g = self._array().mean(-1)
        H, W = g.shape
        runs = []
        for x in np.array_split(np.arange(W), max(6, W // 48)):
            s = g[:, x]
            d = np.abs(s - np.median(s, axis=1, keepdims=True)).max(1) > 60
            e = np.flatnonzero(np.diff(np.concatenate([[0], d.astype(np.int8), [0]])))
            runs += [r for r in (e[1::2] - e[::2]).tolist() if 4 <= r <= H / 3]
        return float(np.median(runs)) / H if runs else 0.

    def paper(self):
        a, t = self._array(), 6
        h, w = a.shape[0] // t, a.shape[1] // t
        if h < 3 or w < 3:
            return None
        m = np.median(a[:h * t, :w * t].reshape(h, t, w, t, 3).swapaxes(1, 2).reshape(h * w, t * t, 3), axis=1)
        light = (m.min(-1) >= 200) & (m.max(-1) - m.min(-1) <= 36)
        return bool(light.mean() >= .7)

    def to_sign_on(self):
        g = self._array().mean(-1).astype(np.float32)
        ink = np.abs(g - np.median(g)) > 40
        if not ink.any():
            return False
        rows, columns = np.flatnonzero(ink.any(1)), np.flatnonzero(ink.any(0))
        w, h = columns[-1] - columns[0] + 1, rows[-1] - rows[0] + 1
        level = _straight(g, max(12, .1 * w))
        beside = any(len(v) >= 2 and all(q[0] - p[1] >= .015 * w for p, q in zip(v, v[1:])) for v in level)
        return beside and not any(b - a >= .8 * w for v in level for a, b in v) and not _straight(g.T, max(12, .3 * h))

    def panels(self):
        a, t = self._array(), 6
        h, w = a.shape[0] // t, a.shape[1] // t
        if h < 3 or w < 3:
            return None
        T = np.sort(a[:h * t, :w * t].reshape(h, t, w, t, 3).swapaxes(1, 2).reshape(h, w, t * t, 3), axis=2)
        mid = T[:, :, t * t // 2]
        dark = mid.min(-1) < 200
        flat = (T[:, :, -4] - T[:, :, 3]).max(-1) <= 22
        full = dark.mean(1) >= .7
        top = next((i for i in range(h) if not full[i]), h)
        foot = next((i for i in range(h) if not full[h - 1 - i]), h)
        if top + foot > .35 * h:
            return 1., 1.
        return float((dark & flat)[top:h - foot].mean()), float((mid.max(-1) - mid.min(-1) > 40)[top:h - foot].mean())


def _straight(g, least, most=4):
    if len(g) < 3 * most:
        return []
    up, down = np.concatenate([np.repeat(g[:1], most, 0), g[:-most]]), np.concatenate([g[most:], np.repeat(g[-1:], most, 0)])
    dark, lines, last = (g < up - 30) & (g < down - 30), [], -9
    for y in np.flatnonzero(dark.sum(1) >= .3 * least).tolist():
        ends, runs = np.flatnonzero(np.diff(np.concatenate([[0], dark[y].astype(np.int8), [0]]))).tolist(), []
        for a, b in zip(ends[::2], ends[1::2]):
            if runs and a - runs[-1][-1][1] <= 5:
                runs[-1].append((a, b))
            else:
                runs.append([(a, b)])
        found = []
        for r in runs:
            size, dots, gaps = r[-1][1] - r[0][0], [b - a for a, b in r[1:-1]], [q[0] - p[1] for p, q in zip(r, r[1:])]
            solid = sum(b - a for a, b in r) >= .85 * size
            if size >= least and (solid or len(r) >= 10 and max(dots) - min(dots) <= 2 and max(gaps) - min(gaps) <= 2):
                found.append((r[0][0], r[-1][1]))
        if found and y - last <= 3:
            lines[-1] = max(found, lines[-1], key=lambda v: sum(b - a for a, b in v))
        elif found:
            lines.append(found)
        last = y if found else last
    return lines


def _heat(tables, pixels):
    cells = [c for t in tables for v in core._CELL.findall(t) if (c := core.norm(core._TAG.sub("", v)))]
    if sum(any(x.isdigit() for x in c) for c in cells) < .4 * len(cells):
        return False
    n, rest, soft = pixels.fills()
    return n >= 6 and rest >= .15 and soft < .1


def _roomy(tables, body, pixels):
    rows = sum(len(core._ROW.findall(t)) + len(re.findall(r"<br", t, re.I)) for t in tables)
    beside = sum(len(b.splitlines()) for b in body if core.kind(b) not in ("table", "figure"))
    cells = [c for t in tables for v in core._CELL.findall(t) if (c := core._TAG.sub("", v).strip())]
    if sum(any(x.isdigit() for x in c) for c in cells) > .2 * len(cells):
        return False
    height = pixels.text_height()
    if rows < 3 or not height or pixels.fills()[2] >= .02:
        return False
    h, w = pixels._array().shape[:2]
    covered = sum(map(_width, _plain("\n".join(body)).split("\n"))) * .5 * (height * h) ** 2 / (h * w)
    return rows * height / max(.2, 1 - 1.8 * beside * height) < .14 and covered < .03


def _cards(tables):
    cells = [c for t in tables for v in core._CELL.findall(t) if (c := core._TAG.sub(" ", v).strip())]
    return len(cells) >= 6 and sum(bool(_AMOUNT.search(c)) and sum(x.isalpha() for x in _AMOUNT.sub("", c)) >= 4 for c in cells) >= .8 * len(cells)


_ROOM = re.compile(r"\s*[^\d<]{2,40}(?:<br\s*/?>|\s)\s*([A-Z]{1,3}-\d{2,4})\s*")


def _plan(tables):
    if len(tables) != 1 or len(core._ROW.findall(tables[0])) < 2:
        return False
    codes = [m and m[1] for m in map(_ROOM.fullmatch, core._CELL.findall(tables[0]))]
    return len(codes) >= 4 and all(codes) and len(set(codes)) == len(codes)


def _cells(tables):
    return [v for t in tables for c in core._CELL.findall(t) if (v := core._TAG.sub(" ", c).strip())]


def _month(table):
    run, best = [], []
    for week, row in enumerate(core._ROW.findall(table)):
        days = [(int(m[1]), not v[m.end():].strip(), week) for v in _cells([row]) if (m := re.match(r"(\d{1,2})(?!\d)\s*[일日]?", v))]
        if run and len(days) > 1 and days[0][0] != run[-1][0] + 1 == days[1][0]:
            days = days[1:]
        for day in days:
            run = run + [day] if run and day[0] == run[-1][0] + 1 else [day]
            best = max(best, run, key=len)
    weeks = [sum(w == n for *_, w in best) for n in {w for *_, w in best}]
    return 27 <= len(best) <= 31 and best[0][0] == 1 and max(weeks) == 7 and weeks.count(7) >= 3 and sum(bare for _, bare, _ in best) >= .6 * len(best)


def _label(figures, body, tables):
    kinds, lines = _kinds(figures), _lines([b for b in body if core.kind(b) != "table"])
    return bool(kinds & {"bar_code", "qr_code"}) and kinds <= _MARKS and len(_cells(tables)) <= 8 and len(lines) <= 4 and not any(map(_sentence, lines))


def _signed(figures, body, tables, pixels):
    return (bool(tables) and not figures and bool(pixels) and len(_cells(tables)) <= 9 and len(_lines([b for b in body if core.kind(b) != "table"])) <= 1
            and pixels.to_sign_on())


_MATH = re.compile(r"\\(?:d?frac|sqrt|sum|int|prod|lim|partial|nabla|times|cdot|leq?|geq?|approx|pm|sigma|alpha|beta|infty|log|sin|cos|to|mathbf|hat|bar|vec|in)(?![A-Za-z])|[=<>+*/]")


def _is_math(formula):
    text = re.sub(r"\\(?:text|textcircled|mathrm|textbf|tag)\{[^{}]*\}", "", formula.replace("$", ""))
    return bool(_MATH.search(text)) and len(core.norm(text)) >= 2


def _size(blocks):
    return sum(len(core.norm(re.sub(r"<picture_description>.*?</picture_description>", "", b, flags=re.S | re.I))) for b in blocks)


def _small_marks(figures, everything):
    if not figures:
        return True
    types = [(core._TYPE.search(f) or (0, ""))[1].lower() for f in figures]
    if _size(figures) <= .15 * everything and 1 <= len(_printed(figures).split("\n")) <= 3 and _printed(figures).strip():
        return True
    return _size(figures) <= .25 * everything and all(t in _MARKS for t in types)


def _heap(figures):
    labels = [v.strip() for v in _printed(figures).splitlines() if v.strip()]
    return len(labels) >= 4 and sum(_width(v) <= 24 for v in labels) >= .8 * len(labels)


_SHEET_OF = re.compile(r"\b(?:dwg|drawing)\s*(?:no|number|title|name)?\b|\bscale\b|\bsheet (?:no|size)\b|도면\s?(?:번호|명)|도\s?번|도\s?명|[척축]\s?척|제\s?도|검\s?도|図\s?[番名]|尺\s?度|製\s?図|検\s?図|图\s?[号名]|比\s?例|制\s?图|审\s?核", re.I)
_BLOCK = re.compile(r"\b(?:drawn|checked|approved|designed|rev(?:ision)?|sheet|material|finish|tolerances?|part (?:no|name)|project|title|qty)\b|재\s?질|매\s?수|품\s?[번명]|공\s?사\s?명|승\s?인|설\s?계|수\s?량|개\s?정|材\s?[質料质]|承\s?認|批\s?准|数\s?量", re.I)


def _drawn(parts):
    labels = [u for b in parts for line in _plain(_printed([b]) if core.kind(b) == "figure" else b).splitlines() for v in line.split("\t") if 0 < _width(u := v.strip()) <= 28]
    own, more = ({re.sub(r"\W", "", m[0]).lower() for u in labels for m in rx.finditer(u)} for rx in (_SHEET_OF, _BLOCK))
    return len(own) >= 2 and len(own | more) >= 4


_FIELD = re.compile(r"^\s*[^:：]{1,24}\s?[:：]\s*\S")
_POINT = re.compile(r"^\s*(?:\(?\d{1,2}[.)]|[가-하][.)]|[①-⑳])\s*\S")
_ITEM = re.compile(r"^\s*(?:[-*+•▪■◦∙●○▸▶·ㆍ]\s+|(?=<checkbox_|[☐☑☒]))")
_DATED = re.compile(r"(?:19|20)\d\d\s*(?:[-./年년]|$)|^\D{3,9}\d{1,2},? (?:19|20)\d\d$")


def _written(body, pixels):
    lines = _lines(body)
    raw = [v for b in body if core.kind(b) not in ("table", "formula") for v in b.splitlines() if v.strip()]
    full = [v for v in lines if _sentence(v)]
    width = sum(map(_width, lines))
    items = sum(bool(_POINT.match(v) or _ITEM.match(v)) for v in raw)
    points = sum(bool(_POINT.match(v)) or v.lstrip()[:1] in "-*•" and _width(v) >= 24 for v in raw)
    fields = sum(bool(_FIELD.match(v)) for v in lines)
    paper = pixels.paper() if pixels else None
    if paper is None:
        return True if width >= 240 or len(full) >= 2 else None
    if paper:
        return bool(width >= 240 or len(full) >= 2 or full and (width >= 150 and sum(map(_width, full)) >= .8 * width or fields >= 2 or any(map(_DATED.search, lines)))
                    or full and items >= 3 or points >= 3 and points >= .5 * len(raw) or fields >= 4 and fields >= .5 * len(raw))
    if width >= 200:
        return True if width >= 600 or pixels.fills()[2] >= .15 else None
    return False


def _untyped(figures):
    return all((core._TYPE.search(f) or (0, ""))[1].lower() in ("", "other") for f in figures)


_STAMPED = re.compile(r"\W*([^\W\d_][^:]{0,30}?)\s+(?:[오上下午][전후午前後]\s?)?\d{1,2}:\d\d(?:\s?[AaPp]\.?[Mm]\b\.?)?(?!\s*[-–~\d.:])")


def _all_lines(parts):
    return [v.strip() for b in parts for v in (_printed([b]).splitlines() if core.kind(b) == "figure" else _lines([b])) if v.strip()]


def _program(pixels, table):
    return bool(pixels.signs().keys() & (boxes.PROOF - {"search", "scroll"} if table else boxes.PROOF))


def _tiled(parts, tables, pixels):
    signs = pixels.signs()
    if not signs.keys() & boxes.HINT or _size(tables) >= .5 * _size(parts):
        return False
    return not pixels.plain() or not signs.keys() & boxes.SHEET and sum(map(_sentence, _all_lines(parts))) < 2 and not _told(parts, signs)


def _talk(parts):
    lines = _all_lines(parts)
    stamps = [_STAMPED.match(v) for v in lines]
    names = [m[1] for v, m, after in zip(lines, stamps, stamps[1:] + [True]) if m and (v[m.end():].strip() or not after)]
    return len(names) >= 3 and len(set(names)) <= .7 * len(names)


def _told(parts, signs):
    lines, named = _all_lines(parts), signs.get("labels", 0)
    full = sum(map(_sentence, lines))
    if not full or full < 2 and named + sum(bool(_ITEM.match(v) or _POINT.match(v)) for v in lines) < 3:
        return False
    text = [_width(v) >= 60 or not _VALUE.fullmatch(v) and bool(_width(v) >= 24 or _ITEM.match(v) or _POINT.match(v) or _FIELD.match(v)) for v in lines] + [False]
    return sum(not p and not q for p, q in zip(text, text[1:])) - named - signs.get("blank", 0) <= .25 * len(lines)


def _wrapped(parts, figures, pixels):
    if len(figures) > 2 or not _untyped(figures):
        return False
    inside = [v.strip() for v in _printed(figures).splitlines() if v.strip()]
    loose = [core._TAG.sub("", v).strip() for v in inside if not _ITEM.match(v)] + [v for v in _lines(parts) if not _POINT.match(v)]
    items = sum(bool(_ITEM.match(v) or _FIELD.match(v) or _POINT.match(v)) for v in inside)
    full = [v for v in loose if _sentence(v)]
    if not (full and items >= 3 and items >= .4 * len(inside) or len(full) >= 2 and sum(map(_width, full)) >= .5 * sum(map(_width, loose))):
        return False
    dark, coloured = pixels.panels() or (1., 1.)
    return coloured <= .035 and (dark <= .002 or dark <= .1 and any(core.kind(b) == "table" for b in parts))


def _boxed(parts, figures, pixels):
    if not _kinds(figures) <= {"", "other", "infographic"} or not any(_sentence(v) or _ITEM.match(v) or _FIELD.match(v) for v in _all_lines(figures)) or not pixels.plain():
        return False
    signs = pixels.signs()
    inside, told = (sum(map(_width, v)) for v in (_all_lines(figures), _all_lines(parts)))
    if "infographic" in _kinds(figures) and 2 * inside > told and signs.get("labels", 0) < 3:
        return False
    return not signs.keys() & (boxes.PROOF | {"states"}) and _told(parts, signs) and ("boxes" in signs or pixels.fills()[2] >= .1)


def _unwrapped(parts, pixels):
    figures = [b for b in parts if core.kind(b) == "figure"]
    if not figures or not pixels or "<table" in "".join(figures):
        return None
    boxed = "boxes" in ACTIVE and _boxed(parts, figures, pixels)
    if not boxed and not _wrapped(parts, figures, pixels):
        return None
    out = []
    for b in parts:
        if core.kind(b) != "figure":
            out.append(b)
            continue
        rows = [v.strip() for v in _printed([b]).splitlines() if v.strip()]
        for i, v in enumerate(rows):
            box = re.search(r"<checkbox_|^[☐☑☒]", v)
            if _ITEM.match(v):
                v = _ITEM.sub("", v) if box else "- " + _ITEM.sub("", v)
                if out and i and _ITEM.match(rows[i - 1]):
                    out[-1] += "\n" + v
                    continue
            elif not out and not _sentence(v):
                v = "# " + v
            elif i + 1 < len(rows) and (_ITEM.match(rows[i + 1]) or boxed and _sentence(rows[i + 1])) and not _sentence(v) and _width(v) <= 40:
                v = "## " + v
            out.append(v)
    return out


def read_as(reading, image=None):
    answer = _answer(reading, image)
    return answer and answer[:2]


def why(reading, image=None):
    answer = _answer(reading, image)
    return answer[2] if answer and answer[0] == "body" else None


def by_form(parts):
    return len(parts) > 1 and any(core.kind(b) in {"figure", "heading", "code", "table", "formula"} for b in parts) and core.document_like(parts)


def _answer(reading, image):
    answer = _decide(reading, image)
    if ACTIVE and (answer[0] == "body" if answer else by_form(core.blocks(reading))) and poster.is_poster(core.blocks(reading), answer and answer[2], image):
        return "figure", "infographic"
    return answer


def _decide(reading, image):
    parts = core.blocks(reading)
    if not parts or not ACTIVE:
        return None
    pixels = Pixels(image)
    figures = [b for b in parts if core.kind(b) == "figure"]
    body = [b for b in parts if core.kind(b) != "figure"]
    tables = [b for b in body if core.kind(b) == "table"]
    formulas = [b for b in body if core.kind(b) == "formula"]
    everything = _size(parts)
    window = _screen(parts)
    if "screen" in ACTIVE and body and window >= 4:
        return "figure", "screenshot_from_computer" if window >= 5 else None
    if "drawing" in ACTIVE and figures and not tables and _explained(figures, body):
        return "figure", None
    if "month" in ACTIVE and any(map(_month, tables)):
        return "figure", None
    if "label" in ACTIVE and body and _label(figures, body, tables):
        return "figure", None
    if "signed" in ACTIVE and _signed(figures, body, tables, pixels):
        return "figure", "signature"
    if "boxes" in ACTIVE and (_talk(parts) or pixels and _program(pixels, _size(tables) >= .5 * everything)):
        return ("figure", "screenshot_from_computer") if body else None
    if "screen" in ACTIVE and tables and pixels and pixels.window_buttons() and pixels.signs().get("boxes", 0) >= 3:
        return "figure", "screenshot_from_computer"
    if "tiles" in ACTIVE and tables and pixels and pixels.hinted_lines() >= HINTED:
        return "figure", None
    if "boxes" in ACTIVE and body and pixels and _tiled(parts, tables, pixels):
        return "figure", None
    if "code" in ACTIVE and not tables and window < 4:
        found = _code(figures, body, reading, everything)
        if found:
            return "body", found, "code"
    if "listed" in ACTIVE and not body and len(figures) == 1 and _untyped(figures) and (found := _listed(_printed(figures))):
        return "body", found, "listed"
    if "wrapped" in ACTIVE and figures and window < 4 and not _drawn(parts) and (found := _unwrapped(parts, pixels)):
        return "body", found, "wrapped"
    if "receipt" in ACTIVE and _receipt(parts) and _size(figures) <= .4 * everything:
        return "body", parts, "receipt"
    if "typed" in ACTIVE and not tables and not formulas and window < 4 and (found := _typed(figures, body, pixels)):
        return "body", found, "typed"
    if not body:
        return None
    if "boxes" in ACTIVE and pixels and pixels.signs().keys() & boxes.SHEET and pixels.plain() and _small_marks(figures, everything):
        return "body", parts, "boxes"
    if formulas and "formula" in ACTIVE and not tables:
        if not figures and all(map(_is_math, formulas)):
            return "body", parts, "formula"
        if _size(formulas) >= .5 * everything:
            return "figure", None
    said = sum(map(_sentence, _lines(body)))
    if "drawing" in ACTIVE and _drawn(parts) and _size(v for v in _lines(body) if _sentence(v)) <= .4 * everything:
        return "figure", None
    if tables:
        if "tiles" in ACTIVE and not figures and _plan(tables):
            return "figure", None
        if "tiles" in ACTIVE and _cards(tables):
            return "figure", None
        if not figures:
            if "heatmap" in ACTIVE and pixels and said < 2 and _heat(tables, pixels):
                return "figure", "heatmap"
            if "tiles" in ACTIVE and pixels and said < 2 and _roomy(tables, body, pixels):
                return "figure", None
        if "table" in ACTIVE and (not figures or _small_marks(figures, everything) and _size(tables) >= .5 * _size(body)):
            return ("body", parts, "table") if _size(tables) >= 8 else ("figure", None)
    if "drawing" in ACTIVE and figures and tables and _heap(figures) and _size(v for v in _lines(body) if _sentence(v)) <= .4 * everything and sum(
            v.strip(" ØR±").replace(",", "").replace(".", "").isdigit() for v in _printed(figures).splitlines()) >= 3:
        return "figure", None
    if "drawing" in ACTIVE and figures and not tables and said < 2 and not _printed(figures).strip() and sum(map(_width, _lines(body))) < 150 and not _small_marks(figures, everything):
        return "figure", None
    listed = [bool(_POINT.match(v) or (m := _ITEM.match(v)) and not v[m.end():m.end() + 1].isdigit()) for v in _printed(figures).splitlines() if v.strip()]
    if "drawing" in ACTIVE and figures and said < 2 and not _small_marks(figures, everything) and not ((said or tables) and sum(listed) >= 3 and sum(listed) >= .4 * len(listed)) and (_heap(figures) or len(figures) >= 3 or _size(figures) >= .35 * everything):
        return "figure", None
    if "written" in ACTIVE and not tables and _small_marks(figures, everything):
        sheet = _written(body, pixels)
        return ("body", parts, "written") if sheet else None if sheet is None else ("figure", None)
    return None


def _fenced(lines):
    fence = "~~~" if any(v.lstrip().startswith("```") for v in lines) else "```"
    return fence + "\n" + "\n".join(v.rstrip() for v in lines) + "\n" + fence


def file(reading):
    lines = code_of(reading) if "code" in ACTIVE and not any(core.kind(b) in ("figure", "table") for b in core.blocks(reading)) and _screen(core.blocks(reading)) < 4 else None
    return _fenced(lines) if lines else reading


def page(reading, image):
    parts = core.blocks(reading)
    if not ACTIVE or poster.PAGES == "0" or all(core.kind(b) == "figure" for b in parts):
        return reading
    image = functools.lru_cache(image)
    answer = _decide(reading, image)
    known = answer[2] if answer and answer[0] == "body" else None
    return poster.figure(parts) if poster.is_poster(parts, known, image) and not poster.margin(image()) else reading


def figure(reading, typ, flat):
    parts = core.blocks(reading)
    if typ == "heatmap":
        lines = "\n".join(_lines(parts))
        inner = (f"<picture_text>{lines}</picture_text>\n" if lines else "") + "\n".join(b for b in parts if core.kind(b) == "table")
        return f'<figure data-type="{typ}">\n{inner}\n</figure>'
    if typ == "infographic":
        return poster.figure(parts)
    text = reading if len(parts) == 1 else flat(parts)
    if not typ:
        return text
    model = core._FIG.fullmatch(text.strip())
    return f'<figure data-type="{typ}">\n{model[2].strip() if model else text}\n</figure>'
