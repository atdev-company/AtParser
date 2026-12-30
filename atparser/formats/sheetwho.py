"""Finds the organisation and project that a workbook belongs to."""
import re
from collections import Counter

_KO_KIND = (r"공사|공단|재단|협회|학회|연합회|연합|연맹|총연맹|협의회|연구원|연구소|진흥원|관리원|개발원|교육원|문화원|평가원|정보원|기술원|과학원|보호원|의료원|수련원|요양원|지원단|사업단|위원회|대학교|대학|고등학교|중학교|초등학교|유치원|어린이집|"
            r"병원|의원|한의원|보건소|복지관|도서관|박물관|미술관|과학관|문화회관|수련관|은행|조합|시청|군청|구청|도청|교육청|교육지원청|경찰청|경찰서|소방서|소방본부|세무서|우체국|법인|홀딩스|그룹|상사|물산|출판사|신문사|방송국|방송")
_KO_STATE = (r"(?:기획재정|재정경제|교육|과학기술정보통신|외교|통일|법무|국방|행정안전|문화체육관광|농림축산식품|산업통상자원|산업통상|보건복지|환경|기후에너지환경|고용노동|여성가족|성평등가족|국토교통|해양수산|중소벤처기업|국가보훈)부|"
            r"(?:통계|기상|관세|산림|특허|조달|병무|검찰|국세|방위사업|농촌진흥|문화재|국가유산|질병관리|재외동포|우주항공|새만금개발|행정중심복합도시건설)청|식품의약품안전처|인사혁신처|법제처|지식재산처")
_KO_TRADE = (r"전자|화학|제약|식품|건설|정밀|유통|운수|통운|테크|테크놀로지|시스템|시스템즈|솔루션|솔루션즈|소프트|로지스틱스|물류|산업|중공업|엔지니어링|에너지|바이오|반도체|디자인|미디어|컨설팅|네트웍스|네트워크|푸드|푸즈|모터스|항공|해운|관광|여행사|호텔|"
             r"리조트|마트|백화점|농협|수협|농장|목장|농원|센터|학원|아카데미|보험|생명|화재|증권|캐피탈|전기|통신|기계|금속|철강|제철|섬유|제지|인쇄|랩|랩스|스튜디오|파트너스|인터내셔널|글로벌|코리아|건축사사무소|상회|상점|서점|제과|병동|극장|교회|성당|"
             r"학교|체육관|회관|봉사단|서비스|인더스트리|머티리얼즈|케미칼|파마|메디칼|로보틱스|데이터|클라우드")
_LEGAL = r"(?:㈜|\((?:주|유|재|사|합)\)|주식회사|유한회사|유한책임회사|재단법인|사단법인|학교법인|의료법인|사회복지법인|법무법인|회계법인|세무법인|농업회사법인|영농조합법인)"
_KO_COMMON = re.compile(r"(?:운영|심의|평가|선정|자문|인사|징계|추진|조정|심사|관리|기획|특별|준비|대책|실무|부설|기술|중앙|종합|대학|동물|공공|작은|어린이|시중|거래|주거래|각|본|타|해당|관련|유관|산하|협력|참여|전체|기타|국공립|공립|사립|국립|시립|구립|도립|"
                        r"군립|민간|일반|전문|지역|연구|교육|문화|의료|복지|사회|사회복지|노동|협동|신용|재단|사단|학교|비영리|개인|국내|해외|외부|내부|정부|지방|고객|콜|데이터|전산|정보|물류|유통|배송|생산|품질|안전|시설|주민|청소년|여성|노인|가족|상담|지원|개발|"
                        r"건강|고용|산재|자동차|상해|화재|농산물|수산물|축산물|농수산물|가공|냉동|신선|제조|도로|통합|업무|전자|영상|방송|동영상|표준|전력|신재생|태양광|친환경|설립|인접|인근|교내|부속|계열|자회사|모회사|상급|하급|소속|주관|발주|시행|수행|제출|"
                        r"주요|우수|신규|기존|대상|희망|초등|중등|고등|대학원|체육|예술|과학|산학|평생|직업|창업|벤처|중소기업|대기업|투자|금융|시험|검사|인증|사내|온라인|오프라인|모바일|월간|연간|\d+)*")
_WORKS = re.compile(r"(?:.*(?:보수|교체|설치|정비|신축|증축|개축|재축|도장|방수|토목|철거|포장|확장|보강|개선|조성|이전|배관|설비|조경|마감|추가|하수|상수|관로|굴착|복구|인테리어|리모델링|미장|타일|창호|단열|냉난방|배수|환기|바닥|외벽|내벽|지붕|옥상)|"
                    r"(?:대|소|공동|공종|해당|관련|시설|전기|통신|도로|기계|소방|건축|교량|터널|건물|주차장)+)")
_KO_ORG = re.compile(r"(?:[가-힣]{1,5}(?:특별시|광역시|특별자치[시도]|도|시)\s)?(?P<legal>%s\s?)?(?P<own>[가-힣A-Za-z0-9][가-힣A-Za-z0-9·&]{0,17}?)(?P<kind>%s|%s)(?P<legal2>\s?(?:㈜|\(주\)))?(?![가-힣A-Za-z0-9])|"
                     r"%s\s?(?P<own2>[가-힣A-Za-z0-9]{2,16})(?![가-힣A-Za-z0-9])|(?P<own3>[가-힣A-Za-z0-9]{2,16})\s?(?:㈜|\(주\)|주식회사)|(?P<state>%s)(?![가-힣A-Za-z0-9])" % (_LEGAL, _KO_KIND, _KO_TRADE, _LEGAL, _KO_STATE))
_KO_FIRM = re.compile(r"(?:%s)$" % _KO_KIND)
_CJ_ORG = re.compile(r"(?:株式会社|有限会社|合同会社|一般社団法人|公益財団法人|独立行政法人|国立大学法人)[\w一-鿿ァ-ヿー]{2,14}|[一-鿿ァ-ヿー々A-Za-z0-9]{2,16}?(?:株式会社|有限会社|有限公司|股份有限公司|市役所|区役所|町役場|村役場|県庁|都庁|府庁|道庁|教育委員会|教育局|大学|大学院|協会|財団|"
                     r"学会|研究所|研究院|病院|医院|組合|銀行|図書館|博物館|美術館|公社|公団|公司|集团|集團|大學|醫院|协会|協會|基金会|基金會|委员会|委員會|管理局|统计局|統計局|银行|图书馆|博物馆|人民政府|政府)(?![一-鿿ァ-ヿー])|"
                     r"(?:総務|法務|外務|財務|文部科学|厚生労働|農林水産|経済産業|国土交通|環境|防衛)省|内閣府|(?:観光|気象|林野|水産|特許|消費者|金融|警察|国税)庁")
_EN_FIRM = frozenset("Ltd Limited Inc Incorporated LLC LLP PLC Plc Corp Corporation Company Co GmbH AG KG SE SA SAS SARL SRL BV NV AB AS Oy Pty Pvt Holdings Council Authority Agency Ministry Department Commission Association Society "
                     "Foundation Trust Institute Institution University College School Academy Hospital Infirmary Clinic Clinics Library Museum Gallery Theatre Theater Bank Cooperative Co-operative Federation Bureau Observatory Laboratory "
                     "Laboratories Partnership Charity Church Treasury Government Parliament Consortium Alliance Inspectorate Secretariat Embassy".split())
_EN_KIND = _EN_FIRM | frozenset("Group Board Committee Office Union Airport Transit Partners Logistics Systems Technologies Technology Solutions Engineering Industries Manufacturing Foods Energy Labs Robotics Analytics Pharma Pharmaceuticals "
                                "Biotech Motors Airlines Airways Railway Railways Utilities Consulting Consultants Studios Studio Media Networks Software Semiconductor Semiconductors Electronics Components Materials Construction Healthcare Insurance "
                                "Capital Retail Stores Farms Fisheries Shipping Marine Aerospace Instruments Packaging Textiles Chemicals Steel Mining Properties Realty Hotels Resorts Tours Travel Publishing Press Associates Brothers Bros Works Supplies "
                                "Services Center Centre Club Network Ventures Enterprises Hospice Brewery Bakery Winery District".split())
_OF = frozenset("Department Ministry Office Bureau University Institute Council Bank Board Commission School College Church Association Society Federation Centre Center Academy Museum Library Government Hospital Agency Parliament Authority Company".split())
_FIXED = re.compile(r"(?:HM|NHS|HMP) [A-Z][\w'’-]+(?:(?: and| &)? [A-Z][\w'’-]+)*|(?:Home|Cabinet|Foreign|Scottish|Welsh|Met|Northern Ireland) (?:Office|Government)")
_EURO = re.compile(r"(?:Institut|Universit[éà]|Universit[äa]t|Hochschule|Minist[èe]re|Ministerium|Bundesamt|Landesamt|Stadt|Gemeinde|Landkreis|Ville|Mairie|Conseil|Agence|Ayuntamiento|Ministerio|Instituto|Universidad|Fundaci[óo]n|Fondation|Fondazione|Stiftung|Comune|"
                   r"Associazione|Asociaci[óo]n|Soci[ée]t[ée]|Compagnie|Museo|Mus[ée]e|H[ôo]pital|[ÉE]cole|Banque|Banco)(?: (?:national[e]?|r[ée]gional[e]?|nacional|nazionale))?(?: (?:de la|de l['’]|de|des|du|del|della|di|d['’]|f[üu]r|der|do|da))? ?[A-ZÉÈÀÖÜ][\w'’-]+(?: (?:(?:et|und|y|e|de|du|des|der) )?[A-ZÉÈÀÖÜ][\w'’-]+){0,4}")
_LINK = frozenset("& and of for the de du la in".split())
_EN_COMMON = frozenset("local primary secondary public high state national special annual total new other all general regional the a an each every our your this that these any head main central private middle nursery infant junior community "
                       "first second third combined independent maintained voluntary higher further lead grant data table list number name per by in and for or of district county city borough type finance financial accounting accounts human "
                       "resources resource hr sales marketing purchasing procurement facilities facility quality legal it operations operation admin administration administrative engineering research planning project programme program safety customer "
                       "internal external audit steering executive management technical training maintenance production logistics support communications press development product products business corporate security health medical information "
                       "technology digital government service services client supplier vendor contract contracts investment budget capital office group board committee department company organisation organization agency school college university "
                       "hospital holding parent sub joint advisory nursing records purchase supply stock accounts working student students staff employee employees youth social care water energy housing education online home media supply insurance travel no name issuing awarding "
                       "north south east west northern southern eastern western central upper lower downtown ip industry building credit credits required map to from responsible contact weekly monthly quarterly daily registered approved participating member members partner partners foreign international global joint operating subsidiary related mental tertiary acute".split())
_DOTTED = re.compile(r"(?:Ltd|Inc|Co|Corp|St|Dr|Bros|U\.S|U\.K|Jr|No|[A-Z])\.$")


def _key(t):
    return re.sub(r"[\W_]+", "", t).lower()


def _clean(t):
    return re.sub(r"\s+", " ", t).strip(" ,.;:·-–—|()[]\"'“”")


def _ko(m):
    if m["state"]:
        return m[0].strip(), True
    if not m["kind"]:
        own = m["own2"] or m["own3"]
        return None if _KO_COMMON.fullmatch(own) else (m[0].strip(), True)
    own, kind, legal = m["own"], m["kind"], m["legal"] or m["legal2"]
    if not legal and (len(own) < 2 and not re.search(r"(?:대|여|남)$", own) or _KO_COMMON.fullmatch(own) or kind == "공사" and _WORKS.fullmatch(own) or re.search(r"(?:신|요|초)$", own) and kind.endswith("청")):
        return None
    return m[0].strip(), bool(legal or _KO_FIRM.search(kind))


def _en(t):
    t = re.sub(r"^(?:[Pp]art of )?(?:[Tt]he )?", "", t)
    m = _FIXED.match(t)
    if m:
        return m[0], True, t[m.end():]
    w = t.split(" ")[:16]
    last, i, firm = None, 0, None
    while i < len(w):
        x = w[i]
        core = x.strip(",.;:()'’\"")
        if not core or not (x[0].isupper() or i and x in _LINK):
            break
        if core.isupper() and len(core) > 3:
            core = core.capitalize()
        if "/" in core or len(core) == 2 and core.isupper() and core in _EN_KIND and w[i - 1].isupper():
            break
        if core in _EN_KIND and (core in _EN_FIRM or not any(z in _LINK and z != "&" for z in w[:i])) and i:
            last = i
            if firm is None and core in _EN_FIRM and not all(z.strip(",.'’").lower() in _EN_COMMON or z in _LINK for z in w[:i]):
                firm = i
        if core in _OF and i + 2 < len(w) and w[i + 1] in ("of", "for") and x[-1] not in ",;:.)":
            last = i
            break
        i += 1
        if x[-1] in ",;:.)" and not _DOTTED.search(x) and not (x[-1] == "," and i < len(w) and w[i].strip(",.") in ("Ltd", "Inc", "LLC", "LLP", "PLC", "Limited", "Co", "Corp")):
            break
        if w[i - 1] == "for" or w[i - 1] in ("of", "in") and last is not None:
            i -= 1
            break
    if last is None:
        return None
    if firm is not None and firm < last and last + 1 < len(w) and w[last + 1][:1].isupper() and w[last][-1] not in ",;:)":
        last = firm
        while w[last + 1].strip(",.;:()") in ("Ltd", "Limited", "Inc", "LLC", "LLP", "PLC", "plc", "Trust", "Group"):
            last += 1
    kind, end = w[last].strip(",.;:()'’\""), last
    if w[last][-1] not in ",;:)" and kind in _OF and last + 2 < len(w) and w[last + 1] in ("of", "for"):
        j = last + 2 + (w[last + 2] == "the")
        k = j
        while k < len(w) and (w[k][:1].isupper() or k > j and k + 1 < len(w) and w[k + 1][:1].isupper() and (w[k] in ("and", "&") or w[k] == "of" and w[k - 1] in _OF)):
            k += 1
            if w[k - 1][-1] in ".;:)" or w[k - 1][-1] == "," and not (k < len(w) and w[k][:1].isupper() and any(x in ("and", "&") for x in w[k:k + 4])):
                break
        if k == j or k < len(w) and w[k - 1][-1] not in ",.;:)" and w[k] in ("of", "for", "and", "to", "in", "on"):
            return None
        end = k - 1
    name = w[:end + 1]
    c = kind.capitalize() if kind.isupper() and len(kind) > 3 else kind
    own = [x.strip(",.;:()'’\"").lower() for x in name if x not in _LINK]
    great = len(name) > 2 and own[0] in ("national", "royal", "federal", "european", "united", "world") and kind in _EN_FIRM | {"Office", "Board"}
    if len(name) < 2 or last > 8 or len(name) > 13 or c not in _EN_FIRM and end == last and own[0] in _EN_COMMON and not great or all(x in _EN_COMMON or x.capitalize() in _EN_KIND for x in own) and not (len(name) > 2 and end > last) and not great:
        return None
    if c not in _EN_FIRM and w[end][-1] not in ",;:)" and w[end + 1:end + 2] in (["&"], ["and"]) and w[end + 2:] and w[end + 2][:1].isupper():
        end += 2
        name = w[:end + 1]
    if w[end][-1] in ",;:)":
        rest = w[end][-1] + " " + " ".join(w[end + 1:])
    else:
        rest = " ".join([""] + w[end + 1:])
    n = re.sub(r" (?:Press|Media) (?:Office|Team)$", "", " ".join(name).rstrip(",;:)"))
    return n if _DOTTED.search(n) else n.rstrip("."), c in _EN_FIRM or end > last, rest


def org_at(t, weak=True, after=False):
    t = _clean(re.sub(r"^\s*[-–—]\s*", "", t))
    m = _KO_ORG.match(t)
    if m:
        n = _ko(m)
        return (*n, t[m.end():]) if n and (n[1] or weak) else None
    m = _CJ_ORG.match(t)
    if m:
        return (m[0], True, t[m.end():]) if not m[0].endswith("分公司") else None
    n = _en(t) if t[:1].isupper() or t[:4] == "the " else None
    m = _EURO.match(t) if not n else None
    if m:
        n = m[0], True, t[m.end():]
    if not n or not (n[1] or weak) or not after and re.match(r"\s+[A-Z(]", n[2]) and not re.match(r"\s+\([A-Z][\w&-]{1,11}(?:\)|$)", n[2]) or after and not n[1] and re.match(r"\s+[A-Z]", n[2]):
        return None
    return n


_ISSUER = (r"(?:작성|발행|발간|주관|제출|제작|배포|관리|소관|운영|보고|시행|수행|총괄|생산|조사|집계)\s*(?:기관|처|사|회사|업체|단체|주체)\s*명?|(?:기관|법인|단체|조직|회사|학교|병원|업체|사업장|상호)\s*명|기관|회사|상호|"
           r"(?:issuing |responsible |publishing |reporting |lead |owning )?(?:organi[sz]ation|company|institution|agency|authority|body|entity|firm)(?: name)?|name of (?:the )?(?:organi[sz]ation|company|institution)|issuer|publisher|"
           r"(?:published|produced|issued|released) by|発行(?:元|者|機関)?|作成(?:機関|元)|会社名|機関名|団体名|组织名称|公司名称|机构名称|编制单位|编制机构|发布单位|發布單位|单位名称|發佈機構|发布机构|公司名稱|編製單位|"
           r"organisme|entreprise|soci[ée]t[ée]|[ée]tablissement|unternehmen|firma|einrichtung|beh[öo]rde|herausgeber|organismo|empresa|instituci[óo]n|entidad|azienda|societ[àa]|ente|organisatie")
_BYLINE = (r"(?:작성|발행|발간|제작|배포|주관|주최|발신|제출)(?:\s*(?:자|인|부서|담당))?|문의(?:처|\s*사항)?|담당(?:자|\s*부서)?|부서|소속|연락처|(?:prepared|compiled|created|maintained|managed|written|submitted|presented|owned) by|authors?|contact(?: us| details| person| point)?|department|division|"
           r"(?:for )?(?:enquiries|inquiries|queries|questions)|from|owner|作成者?|作成部署|担当(?:部署|者)?|お問い?合わ?せ先?|编制人?|編製|制表|联系人|聯絡(?:人)?|"
           r"(?:[ée]tabli|pr[ée]par[ée]|r[ée]alis[ée]|r[ée]dig[ée]|publi[ée]|[ée]dit[ée]) par|(?:erstellt|herausgegeben|bearbeitet|verfasst) von|(?:elaborado|preparado|publicado|realizado|creado) por|a cura di|redatto da|opgesteld door|auteur|autor|kontakt|contacto|contatto")
_PROJ = (r"(?:관련\s*|세부\s*|대상\s*)?(?:사업|과제|프로젝트|공사|용역|프로그램|행사)\s*명칭?|(?:관련|대상|해당)\s*(?:사업|과제|프로젝트)|프로젝트|(?:related |parent )?(?:project|programme|program|campaign|initiative|event)(?: name| title)?|(?:name of (?:the )?)(?:project|programme|event)|"
         r"事業名|案件名|プロジェクト名?|工事名|項目名稱|项目名称|项目|工程名称|"
         r"(?:nom du )?projet|projekt(?:name|titel)?|(?:nombre del )?proyecto|progetto")
_OTHERLAB = r"기준\s*일자?|작성\s*일자?|발행\s*일자?|일자|날짜|기간|버전|문서\s*번호|date|version|period|부서|as of|published(?: on)?|updated"
_DATELAB = re.compile(_OTHERLAB, re.I)
_ISS, _BY, _PRO = (re.compile("(?:%s)" % x, re.I) for x in (_ISSUER, _BYLINE, _PROJ))
_SPLIT = re.compile(r"\s*[|•]\s*|(?<=\S)[\s,;/]+(?=(?:%s|%s|%s|%s)\s*[:：])" % (_ISSUER, _BYLINE, _PROJ, _OTHERLAB), re.I)
_LAB = re.compile(r"\s*[(\[※*-]?\s*([^:：()\[\]]{1,34}?)\s*[:：]\s*(\S.*?)[)\]]?\s*$")
_AMBIG = re.compile(r"회사(?:\s*명)?|상호(?:\s*명)?|업체\s*명|기관(?:\s*명)?|법인\s*명|단체\s*명|사업장\s*명|(?:organi[sz]ation|company|institution|entity|firm)(?: name)?|name of .*|会社名|公司名称|公司名稱|单位名称", re.I)
_OTHERS = re.compile(r"공급(?:자|처|업체|받는)|거래처|납품|고객|발주|수신|구매처|매입처|매출처|협력(?:사|업체)|계약상대|수급인|도급|신청(?:자|인|기관)|supplier|vendor|customer|client|bill(?:ed)? to|ship to|sold to|contractor|recipient|buyer|seller|beneficiary|applicant|"
                     r"(?:取引|仕入|納品|得意)先|供应商|供應商|客户|客戶", re.I)
_HEADER = re.compile(r"authors?|names?|owners?|details?|values?|descriptions?|comments?|remarks?|status|number|no\.?|codes?|types?|amounts?|budget|total|address|phone|telephone|e-?mail|department|start|end|manager|lead|role|title|grade|region|city|country|date|period|cost|"
                     r"작성자|담당자|성명|이름|내용|비고|값|구분|합계|번호|코드|금액|예산액?|집행액?|수량|주소|전화(?:번호)?|연락처|부서명?|직급|직위|기간|일자|사업비|총액|규모|현황|진행률?|상태|담당|위치|지역|지점|대표자|종류|분류|단계|目的|金額|備考|担当者|备注|金额", re.I)
_BLANK = re.compile(r"\s*[\[<{(].*[\]>})]\s*$|(?:name of|enter|insert|please|select|example|e\.g|your|입력|기재|예시?[:)])|.*(?:x{3}|\.{3}|_{2}|○{2}|(?-i:OO)|◯{2})|n/?a$|none$|tbc$|tbd$|해당\s*없음|없음|미정|-$", re.I)
_PHONE = re.compile(r"\(?\s*(?:내선|ext\.?|extension|tel\.?|phone|fax|전화|☎|t\.)?\s*[:.]?\s*[\d+][\d\s().-]{2,}\)?|\S+@\S+|https?:\S+|www\.\S+", re.I)
_PERS = r"(?:팀장|과장|부장|국장|대리|주임|사원|실장|차장|책임|선임|매니저|연구원|주무관|사무관|대표|이사|간사)"
_DEPT = re.compile(r"\s+(?!\S*(?:결과|성과|효과|초과|경과|통과|명단|일부|세부|내부|외부|전부|장부|여부|정부|단단|사실|손실|현실|교실|전국|각국|출처|거래처|조처|수단|집단|진단)$)[가-힣A-Za-z0-9·]{1,14}(?:팀|과|실|부|국|처|본부|센터|단|지사|지점|사업소|영업소)(?:\s+[가-힣]{2,4}(?:\s*%s)?)?$|\s+[가-힣]{2,4}\s*%s$" % (_PERS, _PERS))


def _dept(t):
    w = [x.strip(",&()").lower() for x in t.split() if x not in _LINK]
    return 1 <= len(w) <= 4 and all(x in _EN_COMMON or not x for x in w)


def _value(t, sure):
    if _BLANK.match(t) or _HEADER.fullmatch(t.strip()) or t.rstrip()[-1:] in (":", "："):
        return None
    t = _clean(_PHONE.sub(" ", re.sub(r"\([^()]*(?:내선|ext|tel|\d{3,})[^()]*\)", " ", t)))
    if not t or len(t) > 120:
        return None
    for u in [t] + [x for x in re.split(r"\s*[,/(;]\s*|\s+[-–—]\s+", t) if x][:4]:
        n = org_at(u, after=True)
        if n:
            m = re.match(r"\W*(?:for|on behalf of) (?:the )?([A-Z].*)", n[2])
            z = org_at(m[1]) if m else None
            return z[0] if z and z[1] else n[0]
    m = re.search(r"\b(?:for|on behalf of) (?:the )?([A-Z].+)", t) or re.match(r"(?:the )?[a-z][a-z ]{2,40} (?:of|at|in) (?:the )?([A-Z].+)", t)
    z = org_at(m[1]) if m else None
    if z and z[1]:
        return z[0]
    u = _clean(re.split(r"\s*[,/(;]\s*|\s+[-–—]\s+", t)[0])
    if not sure or re.search(r"(?:\b(?:Team|Unit|Division|Section|Department|Office|Services)|(?<!\s)(?:지원|기획|운영|관리|총무|영업|재무|인사|홍보|개발|구매)\S{0,2}[팀과실부처])$", u) or not 2 <= len(u) <= 40 or u[0].isdigit() or _HEADER.fullmatch(u) or _DATELAB.match(u) or re.match(r"(?:%s|%s)\b" % (_ISSUER, _BYLINE), u, re.I):
        return None
    if any(ord(ch) > 0x2E80 for ch in u):
        while _DEPT.search(u):
            u = _DEPT.sub("", u)
        return u if len(u.split()) <= 3 and len(u) >= 2 and not re.search(r"(?:합니다|입니다|한다|함|음|까지|부터)$", u) else None
    w = u.split()
    return u if len(w) <= 7 and len(u) >= 3 and all(x[0].isupper() or x[0].isdigit() or x in _LINK for x in w) and not all(x.lower() in _EN_COMMON or x in _LINK for x in w) else None


_FILE = r"(?:workbook|file|document|spreadsheet|report|publication|release|bulletin|tables?|statistics|data ?set|data|template|form|tool|list|register|calculator|schedule|summary|log|sheet|model)"
_EN_SAYS = re.compile(r"(?:\b(?:this|these)\s+(?:[\w-]+\s+){0,3}?|(?:^|[.;]\s*)the\s+(?:data\s+)?)%s\b[^.:]{0,60}?\b(?:compiled|prepared|produced|published|issued|maintained|released|created|developed|managed|owned|kept) by (?:the )?(.+)" % _FILE, re.I)
_PART_OF = re.compile(r"\b(?:division|directorate|team|branch|part|unit|section|office|department)\s+(?:of|at|in|within)\s+(?:the )?(.+)")
_KO_SAYS = re.compile(r"(?:에서|에서는|이\(가\)|가\(이\)|이|가|의)?\s(?:[^.]{0,20}?\s)?(?:작성|발행|발간|제작|관리|배포|공표|집계|운영|수정)(?:한|하는|하여|했|합니다|하였|됩|된)|의\s?(?:내부|자산|소유|재산|기밀|대외비)")
_KO_THIS = re.compile(r"(?:^|\s)(?:이|본|위)\s?(?:자료|문서|통합\s?문서|파일|보고서|통계|현황|목록|대장|양식|시트|집계표?|명세서?|계획서?|표)|(?:자료|문서|파일|보고서|통계|양식|대장)입니다")
_CJ_SAYS = re.compile(r"(?:本|この|此|该)(?:資料|表|ファイル|文書|報告書|报表|文件|报告|资料|報表|報告|统计)[^。]{0,8}?(?:は|由|、)\s*(.+?)(?:が|にて|で|において|于|编制|编写|发布|制作|編製|發布|製作|作成)")
_ASK = re.compile(r"\b(?:questions?|quer(?:y|ies)|enquir(?:y|ies)|inquir(?:y|ies)|feedback|comments?|this %s)\b" % _FILE, re.I)
_CONTACT = re.compile(r"\b(?:contact|e-?mail|write to|call|ask)\s+(?:us at\s+)?(?:the\s+)?([A-Z].+)")
_RIGHTS = re.compile(r"(?:©|ⓒ|\(c\)|copyright)[\s©ⓒ]*(?:\(c\)\s*)?(?:(?:19|20)\d{2}(?:\s*[-–,]\s*(?:19|20)?\d{2})?[\s,]*)?(?:by |the )?(?=\w)(.+)|(?:property of|confidential to)\s+(?:the )?([A-Z가-힣].+)", re.I)
_OWN = re.compile(r"^\W*(?:출처|자료|(?:data )?sources?)\s*[:：]\s*(.+?)[\s,(]*(?:내부|자체|사내|own\b|internal\b|in-house\b)", re.I)
_TRIG = re.compile(r"[:：©ⓒ|]|\bby\b|\(c\)|copyright|contact|property|project|programme|작성|발행|발간|제작|문의|사업|과제|프로젝트|문서|자료|本|この|此|该", re.I)
_PROJLINE = re.compile(r"(?!.*(?:합니다|입니다|한다)\.?$)(\S.{1,44}?)\s(?:사업|프로젝트|과제|용역)$|(?:the )?([A-Z][^.:,]{2,50}?) (?:project|programme|program|initiative|campaign)$", re.I)
_PROJSAY = re.compile(r"\bthe ((?:[A-Z0-9][\w'’&-]*)(?: (?:&|and|of|for|[A-Z0-9][\w'’&-]*)){0,6}) (?:project|programme|program|initiative)\b(?! (?:manager|team|office|management|board|lead))|(?:^|\s)[\"'‘“「『]?([가-힣A-Za-z0-9]+(?: [가-힣A-Za-z0-9]+){1,4})[\"'’”」』]? (?:사업|프로젝트|과제)(?:의|은|는|에)\s")
_PROJNAME = re.compile(r"\bProject ([A-Z][a-z]{3,}|[A-Z]{3,})\b(?! [A-Z])")
_PROJ_COMMON = frozenset("name code title manager management plan plans status budget details summary team lead phase scope information cost costs number type owner sponsor schedule work report reports overview tracker register board office id reference "
                         "start end date dates list data description director control risk risks files general new other all same whole major capital improvement grant funding national local annual specific based related proposed total individual "
                         "input inputs output outputs objective objectives milestones milestone deliverables issue issues log charter brief detail expenditure costing funding partners partner delivery stage stages update updates progress timeline proposal summary "
                         "assessment resources resource criteria activity activities outcome outcomes performance category categories group groups location year years value values approval sheet page notes introduction "
                         "research development pilot training this each every our main current following initial final".split())


def _lines(part):
    for b in part[1:]:
        if b.get("t") == "p":
            if b.get("text"):
                yield b, re.sub(r"\s+", " ", b["text"]).strip()
        elif b.get("t") == "table":
            rows = b.get("rows") or ()
            for q in {*range(min(2, len(rows))), *range(max(0, len(rows) - 3), len(rows))}:
                f = [c for c in rows[q] if any(k.get("text") for k in c.get("kids") or ())]
                if len(f) == 1 and (len(rows[q]) > 2 or len(rows[q]) < 2):
                    yield b, " ".join(k.get("text") or "" for k in f[0]["kids"] if k.get("t") == "p").strip()


def _text(c):
    return " ".join(k.get("text") or "" for k in c.get("kids") or () if k.get("t") == "p").strip()


def _pairs(part):
    for b in part[1:]:
        rows = b.get("rows") or ()
        if b.get("t") != "table" or not rows:
            continue
        head = [_text(c) for c in rows[0]]
        if len(rows) >= 2:
            known = [c for c, t in zip(rows[0], head) if t and len(t) <= 34 and (_ISS.fullmatch(t) or _PRO.fullmatch(t))]
            for c in known:
                if len(rows) == 2 and sum(1 for t in head if t and (_ISS.fullmatch(t) or _PRO.fullmatch(t) or _BY.fullmatch(t) or _DATELAB.fullmatch(t))) < 2:
                    continue
                one = None
                for r in rows[1:]:
                    v = next((_text(x) for x in r if x.get("c") == c.get("c")), "")
                    if v and one is not None and v != one:
                        one = None
                        break
                    one = v or one
                if one:
                    yield _text(c), one
        if len(rows) > 25:
            continue
        rs = [[_text(c) for c in r] for r in rows]
        if max(sum(1 for x in r if x) for r in rs) > (6 if len(rs) <= 3 else 4):
            continue
        theirs = 0
        for q, r in enumerate(rs):
            f = [(x, c) for x, c in zip(r, rows[q]) if x]
            if len(f) == 1:
                theirs = 99 if len(f[0][0]) <= 20 and _OTHERS.search(f[0][0]) else 0
            elif f and (f[0][1].get("rs") or 1) > 1 and len(f[0][0]) <= 20:
                theirs = f[0][1]["rs"] if _OTHERS.search(f[0][0]) else 0
            if q == 0 and len(rs) > 2 and rows[0][0].get("header") and not (len(r) == 2 and _HEADER.fullmatch(r[1] or "-") is None and any(_ISS.fullmatch(x[0]) or _PRO.fullmatch(x[0]) or _DATELAB.fullmatch(x[0]) for x in rs[1:] if x)):
                continue
            for j, (a, v) in enumerate(zip(r, r[1:])):
                if a and v and len(a) <= 34 and not ((theirs or j and len(r[j - 1]) <= 20 and _OTHERS.search(r[j - 1])) and _AMBIG.fullmatch(a.strip(" :："))):
                    yield a, v
            for x in r:
                m = _LAB.match(x) if x and len(x) <= 90 else None
                if m and not (theirs and _AMBIG.fullmatch(m[1].strip())):
                    yield m[1], m[2]
            theirs = max(0, theirs - 1)


def title_orgs(t):
    n = org_at(t, after=True)
    if not n and re.search(r" [a-z]", t) and " of " not in t and " for " not in t:
        n = org_at(re.sub(r" ([A-Z])(\S* [a-z])", lambda m: " " + m[1].lower() + m[2], t, count=1), after=True)
    out = [n[:2]] if n and _key(n[0]) != _key(t) else []
    for u in re.split(r"\s+[-–—|·/]\s+|\s*[|:：]\s*|\s*[(\[]\s*|\s*[)\]]\s*", t)[1:]:
        n = org_at(u) if u else None
        if n and not re.match(r"\s*\w{4,}(?: \w+){3,}", n[2]):
            out.append(n[:2])
    return out if len({_key(x[0]) for x in out}) < 2 else []


def _capital_name(t, words):
    m = re.match(r"((?:[A-Z][\w'’&.-]*)(?: (?:&|[A-Z][\w'’&.-]*))+) [a-z]", t)
    f = m and [x for x in m[1].split() if x != "&"]
    return m[1] if f and 2 <= len(f) <= 4 and not m[1].isupper() and not any(ch.isdigit() for ch in m[1]) and all(x.lower() not in _EN_COMMON or x in _EN_KIND for x in f) and f[0].lower() not in _EN_COMMON and all(words()[x.lower()] == 0 for x in f) else None


def who(parts, titles, why=None):
    found, proj, cache, lead, deep = {}, {}, [], [], {}

    def words():
        if not cache:
            cache.append(Counter(x for p in parts for b in p[1:] if b.get("t") == "p" for x in re.findall(r"(?<![\w'’])[a-z]{3,}", b.get("text") or "")))
        return cache[0]

    def add(n, rank, how):
        if n and len(_key(n)) >= 2:
            if len(parts) > 8 and 1 < i < len(parts) - 2 and rank < 2:
                deep.setdefault(_key(n), set()).add(i)
                rank = 2 if len(deep[_key(n)]) > 1 else 9
            if why is not None:
                why.append((n, rank, how[:140]))
            r, c, x = found.get(_key(n), (9, 0, n))
            found[_key(n)] = (min(r, rank), c + 1, x)

    def project(n, rank):
        n = _clean(n)
        n = re.sub(r"^(?:the|part of the) ", "", n, flags=re.I)
        if 3 <= len(n) <= 60 and any(ch.isalpha() for ch in n) and not _HEADER.fullmatch(n) and not _BLANK.match(n) and not all(x.lower() in _PROJ_COMMON or x in _LINK for x in n.split()):
            n = re.sub(r"\s(?:사업|프로젝트|과제|project|programme|program)$", "", n) if len(n.split()) > 1 else n
            proj.setdefault(_key(n), [rank, n])
            proj[_key(n)][0] = min(rank, proj[_key(n)][0])
    i = 0
    for i, p in enumerate(parts):
        ls = list(_lines(p))
        pairs = list(_pairs(p))
        table = next((j for j, b in enumerate(p) if b.get("t") == "table"), len(p))
        above = {id(b) for b in p[1:table]}
        label, block = None, []
        for j, (b, t) in enumerate(ls):
            if len(t) > 700:
                continue
            if label:
                add(_value(t, False), 1, "label above: %s | %s" % (label, t))
            nx = ls[j + 1][1] if j + 1 < len(ls) and b.get("t") == "p" and ls[j + 1][0].get("t") == "p" else ""
            if nx and len(t) <= 30 and len(nx) <= 120 and nx[-1] not in ":：":
                if _ISS.fullmatch(t):
                    pairs.append((t, nx)) if org_at(nx, after=True) else None
                elif _BY.fullmatch(t):
                    add(_value(nx, False), 1, "label above: %s | %s" % (t, nx))
                elif _PRO.fullmatch(t) and j + 2 <= len(ls) and not _ISS.fullmatch(nx) and not _BY.fullmatch(nx) and not _DATELAB.fullmatch(nx) and j and (_ISS.fullmatch(ls[j - 2][1]) or _DATELAB.fullmatch(ls[j - 2][1]) or j + 2 < len(ls) and (_DATELAB.fullmatch(ls[j + 2][1]) or _ISS.fullmatch(ls[j + 2][1]))):
                    pairs.append((t, nx))
            m = re.match(r"([^:：]{2,30})\s*[:：]$", t)
            label = m[1] if m and (_ISS.fullmatch(m[1].strip()) or _BY.fullmatch(m[1].strip())) else None
            if _TRIG.search(t):
                for s in _SPLIT.split(t) if len(t) <= 300 else ():
                    m = _LAB.match(s or "")
                    if m:
                        pairs.append((m[1], m[2]))
                if len(t) <= 160:
                    m = re.match(r"\W*(%s)\s+(?=\S)" % _ISSUER, t, re.I)
                    m = m if m and m[1].lower().endswith(" by") else re.match(r"\W*(%s)\s+(?=\S)" % _BYLINE, t, re.I)
                    if m and _DATELAB.fullmatch(m[1]) is None:
                        add(_value(t[m.end():], False), 1, "byline: " + t)
                    m = re.match(r"(.+?)\s*(?:작성|발행|발간|제작|제공)$", t)
                    n = m and org_at(m[1])
                    if n and len(t) <= 60:
                        add(n[0], 1, "X 작성: " + t)
                m = _OWN.match(t)
                if m:
                    add(_value(m[1], True), 2, "own source: " + t)
                m = _RIGHTS.search(t) if len(t) <= 400 else None
                if m:
                    u = re.split(r"\s*(?:[.,;:©]|all rights|copyright|and database|무단)", m[1] or m[2], maxsplit=1, flags=re.I)[0]
                    add(None if re.search(r"crown|holder|owner|licen[cs]e|notice|reproduc", u, re.I) else _value(u, True), 1, "rights: " + t)
                m = re.match(r"(.{4,70}?)\s*(?:©|ⓒ|copyright\b)", t, re.I)
                n = m and org_at(re.sub(r"^UK ", "", m[1]))
                if n and n[1] and not n[2].strip(" ,"):
                    add(n[0], 1, "rights: " + t)
                m = _EN_SAYS.search(t)
                if m:
                    u = m[1]
                    n = org_at(u) or org_at((_PART_OF.search(u) or ["", ""])[1])
                    z = re.match(r"\W*(?:for|on behalf of) (?:the )?([A-Z].+)", n[2]) if n else None
                    z = org_at(z[1]) if z else None
                    n = n and n[0] or next(iter(re.findall(r"^[A-Z][\w'’&.-]*(?: (?:&|[A-Z][\w'’&-]*))+(?=[\s.,;]|$)", u)), None)
                    add(z[0] if z and z[1] else n, 1, "sentence: " + t)
                if len(t) <= 300 and _KO_THIS.search(t):
                    for m in _KO_ORG.finditer(re.sub(r"(?<=[가-힣])(?=(?:에서는?|이\(가\)|가\(이\)|[이가의])\s)", "\u200b", t)):
                        n = _ko(m)
                        if n and _KO_SAYS.match(m.string[m.end():].lstrip("\u200b")):
                            add(n[0], 1, "sentence: " + t)
                m = _CJ_SAYS.search(t)
                n = m and org_at(m[1])
                if n:
                    add(n[0], 1, "sentence: " + t)
                if _ASK.search(t):
                    m = _CONTACT.search(t)
                    n = m and org_at(m[1], after=True)
                    if n and n[1]:
                        add(n[0], 2, "contact: " + t)
                m = re.search(r"문의\S{0,6}\s+(?=[가-힣(㈜])", t)
                n = m and org_at(t[m.end():])
                if n and n[1]:
                    add(n[0], 2, "contact: " + t)
                for m in _PROJSAY.finditer(t) if len(t) <= 160 and re.search(r"\b(?:part of|under|within)\b|일환|일부|관련|위한", t, re.I) else ():
                    x = m[1] or m[2]
                    if m[1] or not re.search(r"(?:^|\s)(?:이|그|각|본|위|및|등)(?:\s|$)", x):
                        project(x, 2)
                for m in _PROJNAME.finditer(t) if len(t) <= 160 else ():
                    if m[1].lower() not in _PROJ_COMMON and words()[m[1].lower()] == 0:
                        project("Project " + m[1], 2)
            if len(t) <= 100 and b.get("t") == "p" and id(b) in above and (j or i) and re.search(r"[|·•]|\s[/–—-]\s", t):
                u = [x for x in (org_at(u) for u in re.split(r"\s*[|·•]\s*", t) if u) if x and (not x[2].strip(" ,.") or _DEPT.search(" " + x[2].strip()) or re.match(r"\s+[/–—-]\s", x[2]))]
                n = u[0] if len(u) == 1 and not any(org_at(x) for x in re.split(r"\s+[/–—-]\s+", u[0][2])[1:] if x) else None
                if n and i == 0 and j:
                    block.append((n[0], 1, "line: " + t))
                elif n:
                    lead.append((i, n[0], n[1], t))
            elif i and j and len(t) <= 60 and b.get("t") == "p" and id(b) in above:
                n = org_at(t)
                if n and (not n[2].strip(" ,.") or _DEPT.search(" " + n[2].strip(" ,"))):
                    lead.append((i, n[0], n[1], t))
            if len(t) <= 80 and b.get("t") == "p":
                top, dash = i == 0 and id(b) in above, t[0] in "-–—"
                foot = b.get("cap_of") is None and not any(z.get("t") == "table" for z in p[p.index(b):])
                if top or dash or foot or i == 0 and b.get("cap_of") is None:
                    n = org_at(t, weak=top or dash or foot, after=True)
                    x = _en(t) if not n and top and j and t[:1].isupper() else None
                    if x and words()[x[0].split()[0].lower()] == 0 and (_PROJLINE.match(x[2].strip()) or _dept(x[2])):
                        n = x
                    r = n and n[2].strip(" ,")
                    if n and re.match(r"\W*(?:confidential|internal(?: use)?|all rights|proprietary|대외비|내부용|사내용|内部|社外秘)", r, re.I):
                        add(n[0], 1, "line: " + t)
                        continue
                    if n and _key(n[0]) == _key(t) and top and not dash:
                        block.append((n[0], 1 if n[1] or j else 2, "line: " + t))
                    elif n and (not r or n[2].lstrip()[:1] in ",(" and len(r.split()) <= 4 or any(ord(ch) > 0x2E80 for ch in n[0]) and len(r.split()) <= 5 and (_DEPT.search(" " + r) or _PROJLINE.match(r)) or _PROJLINE.match(r) or _dept(r)):
                        x = (n[0], (1 if n[1] or r else 2) if top or dash else 2 if n[1] and (not r and i == 0 or foot and (_DEPT.search(" " + r) or re.match(r"\s*,\s*\d", n[2]))) or foot and r and _DEPT.search(" " + r) else 9, "line: " + t)
                        if top and not dash:
                            block.append(x)
                        else:
                            add(*x)
                        t = r or t
                if top:
                    m = _PROJLINE.match(t)
                    if m and j:
                        project(m[1] or m[2], 1)
            if i == 0 and j < 3 and (id(b) in above or b.get("t") == "table") and len(t) <= 120:
                for n, strong in title_orgs(t):
                    add(n, 3, "title: " + t)
        for x in block[:1] if len(block) < 3 else block:
            add(*x)
        for a, v in pairs:
            a = a.strip(" :：*※·-")
            if len(v) > 120:
                continue
            if _ISS.fullmatch(a):
                add(_value(v, True), 0, "label: %s | %s" % (a, v))
            elif _BY.fullmatch(a):
                add(_value(v, False), 1, "label: %s | %s" % (a, v))
            elif _PRO.fullmatch(a) and v[-1] not in ":：":
                project(v, 0)
    heads, i = {}, 0
    for q, t in enumerate(titles[1:], 1):
        if not t or len(t) > 160:
            continue
        ns = title_orgs(t)[:1]
        n = _capital_name(t, words) if not ns else None
        lead = [x for x in lead if x[0] != q or not ns or _key(x[1]) != _key(ns[0][0])]
        for n, sure in [(n, strong or n.isascii() and words()[n.split()[0].lower()] == 0) for n, strong in ns] + [(n, False)] * bool(n):
            c = heads.setdefault(_key(n), [0, n, sure, t])
            c[0] += 1
    for _, n, strong, t in {(x[0], _key(x[1])): x for x in lead}.values():
        c = heads.setdefault(_key(n), [0, n, strong, t])
        c[0] += 1
    for c, n, sure, t in heads.values():
        if c >= 2 or sure and len(heads) == 1 and len(parts) <= 8:
            add(n, 2 if c >= 2 else 4, "titles: " + t)
    found = {k: x for k, x in found.items() if x[0] < 9}
    org = None
    if found:
        best = min(r for r, _, _ in found.values())
        top = sorted(((c, n, k) for k, (r, c, n) in found.items() if r == best), key=lambda x: -x[0])
        if len(top) > 1:
            s = min(top, key=lambda x: len(x[2]))
            top = [s] if all(s[2] in x[2] for x in top) else top[:1] if len(top) == 2 and top[0][0] >= 2 * top[1][0] else []
        org = top[0][1] if top else None
    if proj:
        best = min(r for r, _ in proj.values())
        ps = sorted((n for r, n in proj.values() if r == best), key=len)
        proj = ps[0] if len(ps) == 1 or all(_key(ps[0]) in _key(x) for x in ps) else None
    return org, proj or None
