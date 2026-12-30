// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::mkutil::*;
use crate::headtree::is_digit_py;
use crate::rxe::{grp, is_word, Caps, Rx};
use crate::util::*;
use std::collections::{HashMap, HashSet};

const KO_KIND: &str = "공사|공단|재단|협회|학회|연합회|연합|연맹|총연맹|협의회|연구원|연구소|진흥원|관리원|개발원|교육원|문화원|평가원|정보원|기술원|과학원|보호원|의료원|수련원|요양원|지원단|사업단|위원회|대학교|대학|고등학교|중학교|초등학교|유치원|어린이집|병원|의원|한의원|보건소|복지관|도서관|박물관|미술관|과학관|문화회관|수련관|은행|조합|시청|군청|구청|도청|교육청|교육지원청|경찰청|경찰서|소방서|소방본부|세무서|우체국|법인|홀딩스|그룹|상사|물산|출판사|신문사|방송국|방송";
const KO_STATE: &str = "(?:기획재정|재정경제|교육|과학기술정보통신|외교|통일|법무|국방|행정안전|문화체육관광|농림축산식품|산업통상자원|산업통상|보건복지|환경|기후에너지환경|고용노동|여성가족|성평등가족|국토교통|해양수산|중소벤처기업|국가보훈)부|(?:통계|기상|관세|산림|특허|조달|병무|검찰|국세|방위사업|농촌진흥|문화재|국가유산|질병관리|재외동포|우주항공|새만금개발|행정중심복합도시건설)청|식품의약품안전처|인사혁신처|법제처|지식재산처";
const KO_TRADE: &str = "전자|화학|제약|식품|건설|정밀|유통|운수|통운|테크|테크놀로지|시스템|시스템즈|솔루션|솔루션즈|소프트|로지스틱스|물류|산업|중공업|엔지니어링|에너지|바이오|반도체|디자인|미디어|컨설팅|네트웍스|네트워크|푸드|푸즈|모터스|항공|해운|관광|여행사|호텔|리조트|마트|백화점|농협|수협|농장|목장|농원|센터|학원|아카데미|보험|생명|화재|증권|캐피탈|전기|통신|기계|금속|철강|제철|섬유|제지|인쇄|랩|랩스|스튜디오|파트너스|인터내셔널|글로벌|코리아|건축사사무소|상회|상점|서점|제과|병동|극장|교회|성당|학교|체육관|회관|봉사단|서비스|인더스트리|머티리얼즈|케미칼|파마|메디칼|로보틱스|데이터|클라우드";
const LEGAL: &str = r"(?:㈜|\((?:주|유|재|사|합)\)|주식회사|유한회사|유한책임회사|재단법인|사단법인|학교법인|의료법인|사회복지법인|법무법인|회계법인|세무법인|농업회사법인|영농조합법인)";
rx!(ko_common_rx, r"(?:운영|심의|평가|선정|자문|인사|징계|추진|조정|심사|관리|기획|특별|준비|대책|실무|부설|기술|중앙|종합|대학|동물|공공|작은|어린이|시중|거래|주거래|각|본|타|해당|관련|유관|산하|협력|참여|전체|기타|국공립|공립|사립|국립|시립|구립|도립|군립|민간|일반|전문|지역|연구|교육|문화|의료|복지|사회|사회복지|노동|협동|신용|재단|사단|학교|비영리|개인|국내|해외|외부|내부|정부|지방|고객|콜|데이터|전산|정보|물류|유통|배송|생산|품질|안전|시설|주민|청소년|여성|노인|가족|상담|지원|개발|건강|고용|산재|자동차|상해|화재|농산물|수산물|축산물|농수산물|가공|냉동|신선|제조|도로|통합|업무|전자|영상|방송|동영상|표준|전력|신재생|태양광|친환경|설립|인접|인근|교내|부속|계열|자회사|모회사|상급|하급|소속|주관|발주|시행|수행|제출|주요|우수|신규|기존|대상|희망|초등|중등|고등|대학원|체육|예술|과학|산학|평생|직업|창업|벤처|중소기업|대기업|투자|금융|시험|검사|인증|사내|온라인|오프라인|모바일|월간|연간|\d+)*".to_string(), 0);
rx!(works_rx, r"(?:.*(?:보수|교체|설치|정비|신축|증축|개축|재축|도장|방수|토목|철거|포장|확장|보강|개선|조성|이전|배관|설비|조경|마감|추가|하수|상수|관로|굴착|복구|인테리어|리모델링|미장|타일|창호|단열|냉난방|배수|환기|바닥|외벽|내벽|지붕|옥상)|(?:대|소|공동|공종|해당|관련|시설|전기|통신|도로|기계|소방|건축|교량|터널|건물|주차장)+)".to_string(), 0);
rx!(ko_org_rx, format!(r"(?:[가-힣]{{1,5}}(?:특별시|광역시|특별자치[시도]|도|시)\s)?(?P<legal>{LEGAL}\s?)?(?P<own>[가-힣A-Za-z0-9][가-힣A-Za-z0-9·&]{{0,17}}?)(?P<kind>{KO_KIND}|{KO_TRADE})(?P<legal2>\s?(?:㈜|\(주\)))?(?![가-힣A-Za-z0-9])|{LEGAL}\s?(?P<own2>[가-힣A-Za-z0-9]{{2,16}})(?![가-힣A-Za-z0-9])|(?P<own3>[가-힣A-Za-z0-9]{{2,16}})\s?(?:㈜|\(주\)|주식회사)|(?P<state>{KO_STATE})(?![가-힣A-Za-z0-9])"), 0);
rx!(ko_firm_rx, format!("(?:{KO_KIND})$"), 0);
rx!(cj_org_rx, r"(?:株式会社|有限会社|合同会社|一般社団法人|公益財団法人|独立行政法人|国立大学法人)[\w一-鿿ァ-ヿー]{2,14}|[一-鿿ァ-ヿー々A-Za-z0-9]{2,16}?(?:株式会社|有限会社|有限公司|股份有限公司|市役所|区役所|町役場|村役場|県庁|都庁|府庁|道庁|教育委員会|教育局|大学|大学院|協会|財団|学会|研究所|研究院|病院|医院|組合|銀行|図書館|博物館|美術館|公社|公団|公司|集团|集團|大學|醫院|协会|協會|基金会|基金會|委员会|委員會|管理局|统计局|統計局|银行|图书馆|博物馆|人民政府|政府)(?![一-鿿ァ-ヿー])|(?:総務|法務|外務|財務|文部科学|厚生労働|農林水産|経済産業|国土交通|環境|防衛)省|内閣府|(?:観光|気象|林野|水産|特許|消費者|金融|警察|国税)庁".to_string(), 0);

fn set(words: &'static str) -> HashSet<&'static str> {
    words.split_whitespace().collect()
}
macro_rules! words_set {
    ($f:ident, $w:expr) => {
        fn $f(x: &str) -> bool {
            static S: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
            S.get_or_init(|| set($w)).contains(x)
        }
    };
}
const EN_FIRM: &str = "Ltd Limited Inc Incorporated LLC LLP PLC Plc Corp Corporation Company Co GmbH AG KG SE SA SAS SARL SRL BV NV AB AS Oy Pty Pvt Holdings Council Authority Agency Ministry Department Commission Association Society Foundation Trust Institute Institution University College School Academy Hospital Infirmary Clinic Clinics Library Museum Gallery Theatre Theater Bank Cooperative Co-operative Federation Bureau Observatory Laboratory Laboratories Partnership Charity Church Treasury Government Parliament Consortium Alliance Inspectorate Secretariat Embassy";
words_set!(en_firm, EN_FIRM);
words_set!(en_kind_more, "Group Board Committee Office Union Airport Transit Partners Logistics Systems Technologies Technology Solutions Engineering Industries Manufacturing Foods Energy Labs Robotics Analytics Pharma Pharmaceuticals Biotech Motors Airlines Airways Railway Railways Utilities Consulting Consultants Studios Studio Media Networks Software Semiconductor Semiconductors Electronics Components Materials Construction Healthcare Insurance Capital Retail Stores Farms Fisheries Shipping Marine Aerospace Instruments Packaging Textiles Chemicals Steel Mining Properties Realty Hotels Resorts Tours Travel Publishing Press Associates Brothers Bros Works Supplies Services Center Centre Club Network Ventures Enterprises Hospice Brewery Bakery Winery District");
fn en_kind(x: &str) -> bool {
    en_firm(x) || en_kind_more(x)
}
words_set!(of_word, "Department Ministry Office Bureau University Institute Council Bank Board Commission School College Church Association Society Federation Centre Center Academy Museum Library Government Hospital Agency Parliament Authority Company");
words_set!(link, "& and of for the de du la in");
words_set!(en_common, "local primary secondary public high state national special annual total new other all general regional the a an each every our your this that these any head main central private middle nursery infant junior community first second third combined independent maintained voluntary higher further lead grant data table list number name per by in and for or of district county city borough type finance financial accounting accounts human resources resource hr sales marketing purchasing procurement facilities facility quality legal it operations operation admin administration administrative engineering research planning project programme program safety customer internal external audit steering executive management technical training maintenance production logistics support communications press development product products business corporate security health medical information technology digital government service services client supplier vendor contract contracts investment budget capital office group board committee department company organisation organization agency school college university hospital holding parent sub joint advisory nursing records purchase supply stock accounts working student students staff employee employees youth social care water energy housing education online home media supply insurance travel no name issuing awarding north south east west northern southern eastern western central upper lower downtown ip industry building credit credits required map to from responsible contact weekly monthly quarterly daily registered approved participating member members partner partners foreign international global joint operating subsidiary related mental tertiary acute");
words_set!(proj_common, "name code title manager management plan plans status budget details summary team lead phase scope information cost costs number type owner sponsor schedule work report reports overview tracker register board office id reference start end date dates list data description director control risk risks files general new other all same whole major capital improvement grant funding national local annual specific based related proposed total individual input inputs output outputs objective objectives milestones milestone deliverables issue issues log charter brief detail expenditure costing funding partners partner delivery stage stages update updates progress timeline proposal summary assessment resources resource criteria activity activities outcome outcomes performance category categories group groups location year years value values approval sheet page notes introduction research development pilot training this each every our main current following initial final");

rx!(dotted_rx, r"(?:Ltd|Inc|Co|Corp|St|Dr|Bros|U\.S|U\.K|Jr|No|[A-Z])\.$".to_string(), 0);
rx!(fixed_rx, r"(?:HM|NHS|HMP) [A-Z][\w'’-]+(?:(?: and| &)? [A-Z][\w'’-]+)*|(?:Home|Cabinet|Foreign|Scottish|Welsh|Met|Northern Ireland) (?:Office|Government)".to_string(), 0);
rx!(euro_rx, r"(?:Institut|Universit[éà]|Universit[äa]t|Hochschule|Minist[èe]re|Ministerium|Bundesamt|Landesamt|Stadt|Gemeinde|Landkreis|Ville|Mairie|Conseil|Agence|Ayuntamiento|Ministerio|Instituto|Universidad|Fundaci[óo]n|Fondation|Fondazione|Stiftung|Comune|Associazione|Asociaci[óo]n|Soci[ée]t[ée]|Compagnie|Museo|Mus[ée]e|H[ôo]pital|[ÉE]cole|Banque|Banco)(?: (?:national[e]?|r[ée]gional[e]?|nacional|nazionale))?(?: (?:de la|de l['’]|de|des|du|del|della|di|d['’]|f[üu]r|der|do|da))? ?[A-ZÉÈÀÖÜ][\w'’-]+(?: (?:(?:et|und|y|e|de|du|des|der) )?[A-ZÉÈÀÖÜ][\w'’-]+){0,4}".to_string(), 0);

const ISSUER: &str = r"(?:작성|발행|발간|주관|제출|제작|배포|관리|소관|운영|보고|시행|수행|총괄|생산|조사|집계)\s*(?:기관|처|사|회사|업체|단체|주체)\s*명?|(?:기관|법인|단체|조직|회사|학교|병원|업체|사업장|상호)\s*명|기관|회사|상호|(?:issuing |responsible |publishing |reporting |lead |owning )?(?:organi[sz]ation|company|institution|agency|authority|body|entity|firm)(?: name)?|name of (?:the )?(?:organi[sz]ation|company|institution)|issuer|publisher|(?:published|produced|issued|released) by|発行(?:元|者|機関)?|作成(?:機関|元)|会社名|機関名|団体名|组织名称|公司名称|机构名称|编制单位|编制机构|发布单位|發布單位|单位名称|發佈機構|发布机构|公司名稱|編製單位|organisme|entreprise|soci[ée]t[ée]|[ée]tablissement|unternehmen|firma|einrichtung|beh[öo]rde|herausgeber|organismo|empresa|instituci[óo]n|entidad|azienda|societ[àa]|ente|organisatie";
const BYLINE: &str = r"(?:작성|발행|발간|제작|배포|주관|주최|발신|제출)(?:\s*(?:자|인|부서|담당))?|문의(?:처|\s*사항)?|담당(?:자|\s*부서)?|부서|소속|연락처|(?:prepared|compiled|created|maintained|managed|written|submitted|presented|owned) by|authors?|contact(?: us| details| person| point)?|department|division|(?:for )?(?:enquiries|inquiries|queries|questions)|from|owner|作成者?|作成部署|担当(?:部署|者)?|お問い?合わ?せ先?|编制人?|編製|制表|联系人|聯絡(?:人)?|(?:[ée]tabli|pr[ée]par[ée]|r[ée]alis[ée]|r[ée]dig[ée]|publi[ée]|[ée]dit[ée]) par|(?:erstellt|herausgegeben|bearbeitet|verfasst) von|(?:elaborado|preparado|publicado|realizado|creado) por|a cura di|redatto da|opgesteld door|auteur|autor|kontakt|contacto|contatto";
const PROJ: &str = r"(?:관련\s*|세부\s*|대상\s*)?(?:사업|과제|프로젝트|공사|용역|프로그램|행사)\s*명칭?|(?:관련|대상|해당)\s*(?:사업|과제|프로젝트)|프로젝트|(?:related |parent )?(?:project|programme|program|campaign|initiative|event)(?: name| title)?|(?:name of (?:the )?)(?:project|programme|event)|事業名|案件名|プロジェクト名?|工事名|項目名稱|项目名称|项目|工程名称|(?:nom du )?projet|projekt(?:name|titel)?|(?:nombre del )?proyecto|progetto";
const OTHERLAB: &str = r"기준\s*일자?|작성\s*일자?|발행\s*일자?|일자|날짜|기간|버전|문서\s*번호|date|version|period|부서|as of|published(?: on)?|updated";
rx!(datelab_rx, OTHERLAB.to_string(), 2);
rx!(iss_rx, format!("(?:{ISSUER})"), 2);
rx!(by_rx, format!("(?:{BYLINE})"), 2);
rx!(pro_rx, format!("(?:{PROJ})"), 2);
rx!(split_a_rx, r"\s*[|•]\s*".to_string(), 2);
rx!(split_b_rx, format!(r"[\s,;/]+(?=(?:{ISSUER}|{BYLINE}|{PROJ}|{OTHERLAB})\s*[:：])"), 2);
rx!(lab_rx, r"\s*[(\[※*-]?\s*([^:：()\[\]]{1,34}?)\s*[:：]\s*(\S.*?)[)\]]?\s*$".to_string(), 0);
rx!(ambig_rx, r"회사(?:\s*명)?|상호(?:\s*명)?|업체\s*명|기관(?:\s*명)?|법인\s*명|단체\s*명|사업장\s*명|(?:organi[sz]ation|company|institution|entity|firm)(?: name)?|name of .*|会社名|公司名称|公司名稱|单位名称".to_string(), 2);
rx!(others_rx, r"공급(?:자|처|업체|받는)|거래처|납품|고객|발주|수신|구매처|매입처|매출처|협력(?:사|업체)|계약상대|수급인|도급|신청(?:자|인|기관)|supplier|vendor|customer|client|bill(?:ed)? to|ship to|sold to|contractor|recipient|buyer|seller|beneficiary|applicant|(?:取引|仕入|納品|得意)先|供应商|供應商|客户|客戶".to_string(), 2);
rx!(header_rx, r"authors?|names?|owners?|details?|values?|descriptions?|comments?|remarks?|status|number|no\.?|codes?|types?|amounts?|budget|total|address|phone|telephone|e-?mail|department|start|end|manager|lead|role|title|grade|region|city|country|date|period|cost|작성자|담당자|성명|이름|내용|비고|값|구분|합계|번호|코드|금액|예산액?|집행액?|수량|주소|전화(?:번호)?|연락처|부서명?|직급|직위|기간|일자|사업비|총액|규모|현황|진행률?|상태|담당|위치|지역|지점|대표자|종류|분류|단계|目的|金額|備考|担当者|备注|金额".to_string(), 2);
rx!(blank_rx, r"\s*[\[<{(].*[\]>})]\s*$|(?:name of|enter|insert|please|select|example|e\.g|your|입력|기재|예시?[:)])|.*(?:x{3}|\.{3}|_{2}|○{2}|◯{2})|n/?a$|none$|tbc$|tbd$|해당\s*없음|없음|미정|-$".to_string(), 2);
rx!(phone_rx, r"\(?\s*(?:내선|ext\.?|extension|tel\.?|phone|fax|전화|☎|t\.)?\s*[:.]?\s*[\d+][\d\s().-]{2,}\)?|\S+@\S+|https?:\S+|www\.\S+".to_string(), 2);
const PERS: &str = "(?:팀장|과장|부장|국장|대리|주임|사원|실장|차장|책임|선임|매니저|연구원|주무관|사무관|대표|이사|간사)";
rx!(dept_rx, format!(r"\s+(?!\S*(?:결과|성과|효과|초과|경과|통과|명단|일부|세부|내부|외부|전부|장부|여부|정부|단단|사실|손실|현실|교실|전국|각국|출처|거래처|조처|수단|집단|진단)$)[가-힣A-Za-z0-9·]{{1,14}}(?:팀|과|실|부|국|처|본부|센터|단|지사|지점|사업소|영업소)(?:\s+[가-힣]{{2,4}}(?:\s*{PERS})?)?$|\s+[가-힣]{{2,4}}\s*{PERS}$"), 0);
rx!(paren_tel_rx, r"\([^()]*(?:내선|ext|tel|\d{3,})[^()]*\)".to_string(), 0);
rx!(for_rx, r"\W*(?:for|on behalf of) (?:the )?([A-Z].*)".to_string(), 0);
rx!(value_split_rx, r"\s*[,/(;]\s*|\s+[-–—]\s+".to_string(), 0);
rx!(for_search_rx, r"\b(?:for|on behalf of) (?:the )?([A-Z].+)".to_string(), 0);
rx!(of_at_rx, r"(?:the )?[a-z][a-z ]{2,40} (?:of|at|in) (?:the )?([A-Z].+)".to_string(), 0);
rx!(unit_en_rx, r"\b(?:Team|Unit|Division|Section|Department|Office|Services)$".to_string(), 0);
rx!(unit_ko_rx, r"(?:지원|기획|운영|관리|총무|영업|재무|인사|홍보|개발|구매)\S{0,2}[팀과실부처]$".to_string(), 0);
rx!(label_head_rx, format!(r"(?:{ISSUER}|{BYLINE})\b"), 2);
rx!(verb_end_rx, "(?:합니다|입니다|한다|함|음|까지|부터)$".to_string(), 0);
const FILE: &str = "(?:workbook|file|document|spreadsheet|report|publication|release|bulletin|tables?|statistics|data ?set|data|template|form|tool|list|register|calculator|schedule|summary|log|sheet|model)";
rx!(en_says_rx, format!(r"(?:\b(?:this|these)\s+(?:[\w-]+\s+){{0,3}}?|(?:^|[.;]\s*)the\s+(?:data\s+)?){FILE}\b[^.:]{{0,60}}?\b(?:compiled|prepared|produced|published|issued|maintained|released|created|developed|managed|owned|kept) by (?:the )?(.+)"), 2);
rx!(part_of_rx, r"\b(?:division|directorate|team|branch|part|unit|section|office|department)\s+(?:of|at|in|within)\s+(?:the )?(.+)".to_string(), 0);
rx!(ko_says_rx, r"(?:에서|에서는|이\(가\)|가\(이\)|이|가|의)?\s(?:[^.]{0,20}?\s)?(?:작성|발행|발간|제작|관리|배포|공표|집계|운영|수정)(?:한|하는|하여|했|합니다|하였|됩|된)|의\s?(?:내부|자산|소유|재산|기밀|대외비)".to_string(), 0);
rx!(ko_this_rx, r"(?:^|\s)(?:이|본|위)\s?(?:자료|문서|통합\s?문서|파일|보고서|통계|현황|목록|대장|양식|시트|집계표?|명세서?|계획서?|표)|(?:자료|문서|파일|보고서|통계|양식|대장)입니다".to_string(), 0);
rx!(ko_particle_rx, r"(?:에서는?|이\(가\)|가\(이\)|[이가의])\s".to_string(), 0);
rx!(cj_says_rx, r"(?:本|この|此|该)(?:資料|表|ファイル|文書|報告書|报表|文件|报告|资料|報表|報告|统计)[^。]{0,8}?(?:は|由|、)\s*(.+?)(?:が|にて|で|において|于|编制|编写|发布|制作|編製|發布|製作|作成)".to_string(), 0);
rx!(ask_rx, format!(r"\b(?:questions?|quer(?:y|ies)|enquir(?:y|ies)|inquir(?:y|ies)|feedback|comments?|this {FILE})\b"), 2);
rx!(contact_rx, r"\b(?:contact|e-?mail|write to|call|ask)\s+(?:us at\s+)?(?:the\s+)?([A-Z].+)".to_string(), 0);
rx!(rights_rx, r"(?:©|ⓒ|\(c\)|copyright)[\s©ⓒ]*(?:\(c\)\s*)?(?:(?:19|20)\d{2}(?:\s*[-–,]\s*(?:19|20)?\d{2})?[\s,]*)?(?:by |the )?(?=\w)(.+)|(?:property of|confidential to)\s+(?:the )?([A-Z가-힣].+)".to_string(), 2);
rx!(own_rx, r"^\W*(?:출처|자료|(?:data )?sources?)\s*[:：]\s*(.+?)[\s,(]*(?:내부|자체|사내|own\b|internal\b|in-house\b)".to_string(), 2);
rx!(trig_rx, r"[:：©ⓒ|]|\bby\b|\(c\)|copyright|contact|property|project|programme|작성|발행|발간|제작|문의|사업|과제|프로젝트|문서|자료|本|この|此|该".to_string(), 2);
rx!(projline_rx, r"(?!.*(?:합니다|입니다|한다)\.?$)(\S.{1,44}?)\s(?:사업|프로젝트|과제|용역)$|(?:the )?([A-Z][^.:,]{2,50}?) (?:project|programme|program|initiative|campaign)$".to_string(), 2);
rx!(projsay_rx, r#"\bthe ((?:[A-Z0-9][\w'’&-]*)(?: (?:&|and|of|for|[A-Z0-9][\w'’&-]*)){0,6}) (?:project|programme|program|initiative)\b(?! (?:manager|team|office|management|board|lead))|(?:^|\s)[\"'‘“「『]?([가-힣A-Za-z0-9]+(?: [가-힣A-Za-z0-9]+){1,4})[\"'’”」』]? (?:사업|프로젝트|과제)(?:의|은|는|에)\s"#.to_string(), 0);
rx!(projname_rx, r"\bProject ([A-Z][a-z]{3,}|[A-Z]{3,})\b(?! [A-Z])".to_string(), 0);
rx!(part_the_rx, r"^(?:the|part of the) ".to_string(), 2);
rx!(proj_tail_rx, r"\s(?:사업|프로젝트|과제|project|programme|program)$".to_string(), 0);
rx!(dash_lead_rx, r"^\s*[-–—]\s*".to_string(), 0);
rx!(en_lead_rx, r"^(?:[Pp]art of )?(?:[Tt]he )?".to_string(), 0);
rx!(press_rx, r" (?:Press|Media) (?:Office|Team)$".to_string(), 0);
rx!(after_cap_rx, r"\s+[A-Z(]".to_string(), 0);
rx!(after_paren_rx, r"\s+\([A-Z][\w&-]{1,11}(?:\)|$)".to_string(), 0);
rx!(after_cap2_rx, r"\s+[A-Z]".to_string(), 0);
rx!(small_word_rx, r" [a-z]".to_string(), 0);
rx!(small_sub_rx, r" ([A-Z])(\S* [a-z])".to_string(), 0);
rx!(title_split_rx, r"\s+[-–—|·/]\s+|\s*[|:：]\s*|\s*[(\[]\s*|\s*[)\]]\s*".to_string(), 0);
rx!(long_tail_rx, r"\s*\w{4,}(?: \w+){3,}".to_string(), 0);
rx!(capital_rx, r"((?:[A-Z][\w'’&.-]*)(?: (?:&|[A-Z][\w'’&.-]*))+) [a-z]".to_string(), 0);
rx!(label_line_rx, r"([^:：]{2,30})\s*[:：]$".to_string(), 0);
rx!(byline_iss_rx, format!(r"\W*({ISSUER})\s+(?=\S)"), 2);
rx!(byline_by_rx, format!(r"\W*({BYLINE})\s+(?=\S)"), 2);
rx!(x_wrote_rx, r"(.+?)\s*(?:작성|발행|발간|제작|제공)$".to_string(), 0);
rx!(rights_split_rx, r"\s*(?:[.,;:©]|all rights|copyright|and database|무단)".to_string(), 2);
rx!(crown_rx, r"crown|holder|owner|licen[cs]e|notice|reproduc".to_string(), 2);
rx!(rights_head_rx, r"(.{4,70}?)\s*(?:©|ⓒ|copyright\b)".to_string(), 2);
rx!(uk_rx, r"^UK ".to_string(), 0);
rx!(names_list_rx, r"^[A-Z][\w'’&.-]*(?: (?:&|[A-Z][\w'’&-]*))+(?=[\s.,;]|$)".to_string(), 0);
rx!(ask_ko_rx, r"문의\S{0,6}\s+(?=[가-힣(㈜])".to_string(), 0);
rx!(part_word_rx, r"\b(?:part of|under|within)\b|일환|일부|관련|위한".to_string(), 2);
rx!(det_rx, r"(?:^|\s)(?:이|그|각|본|위|및|등)(?:\s|$)".to_string(), 0);
rx!(line_marks_rx, r"[|·•]|\s[/–—-]\s".to_string(), 0);
rx!(dot_split_rx, r"\s*[|·•]\s*".to_string(), 0);
rx!(dash_word_rx, r"\s+[/–—-]\s".to_string(), 0);
rx!(dash_split_rx, r"\s+[/–—-]\s+".to_string(), 0);
rx!(confid_rx, r"\W*(?:confidential|internal(?: use)?|all rights|proprietary|대외비|내부용|사내용|内部|社外秘)".to_string(), 2);
rx!(comma_no_rx, r"\s*,\s*\d".to_string(), 0);

use super::pre::{need, odd};
fn twin(cell: &'static std::sync::OnceLock<regex::Regex>, p: &str, t: &str) -> bool {
    cell.get_or_init(|| super::pre::re(p)).is_match(t)
}
macro_rules! full_twin {
    ($f:ident, $slow:ident, $p:expr) => {
        fn $f(t: &str) -> bool {
            if odd(t) {
                return full($slow(), t);
            }
            static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
            twin(&R, $p, t)
        }
    };
}
full_twin!(is_iss, iss_rx, &format!(r"(?i)\A(?:{ISSUER})\z"));
full_twin!(is_by, by_rx, &format!(r"(?i)\A(?:{BYLINE})\z"));
full_twin!(is_pro, pro_rx, &format!(r"(?i)\A(?:{PROJ})\z"));
full_twin!(is_datelab, datelab_rx, &format!(r"(?i)\A(?:{OTHERLAB})\z"));
full_twin!(is_header, header_rx, &format!(r"(?i)\A(?:{})\z", header_rx().pattern()));
full_twin!(is_ambig, ambig_rx, &format!(r"(?i)\A(?:{})\z", ambig_rx().pattern()));
fn is_others(t: &str) -> bool {
    if odd(t) {
        return others_rx().is_search(t);
    }
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    twin(&R, &format!("(?i){}", others_rx().pattern()), t)
}
need!(ko_org_pre, format!("{KO_KIND}|{KO_TRADE}|{KO_STATE}|㈜|\\(주\\)|\\(유\\)|\\(재\\)|\\(사\\)|\\(합\\)|주식회사|유한회사|유한책임회사|법인"));
need!(cj_org_pre, "株式会社|有限会社|合同会社|一般社団法人|公益財団法人|独立行政法人|国立大学法人|有限公司|市役所|区役所|町役場|村役場|県庁|都庁|府庁|道庁|庁|省|府|教育委員会|教育局|大学|協会|財団|学会|研究所|研究院|病院|医院|組合|銀行|図書館|博物館|美術館|公社|公団|公司|集团|集團|大學|醫院|协会|協會|基金会|基金會|委员会|委員會|管理局|统计局|統計局|银行|图书馆|博物馆|政府");
need!(trig_pre, r"(?i)[:：©ⓒ|]|by|\(c\)|copyright|contact|property|project|programme|작성|발행|발간|제작|문의|사업|과제|프로젝트|문서|자료|本|この|此|该");
need!(projline_pre, r"(?i)사업|프로젝트|과제|용역|project|programme|program|initiative|campaign");
need!(rights_pre, r"(?i)©|ⓒ|\(c\)|copyright|property of|confidential to");
need!(part_word_pre, r"(?i)part of|under|within|일환|일부|관련|위한");
fn has_colon(t: &str) -> bool {
    t.contains([':', '：'])
}
fn ko_org_at(t: &str) -> Option<Caps> {
    if ko_org_pre(t) {
        ko_org_rx().match_(t)
    } else {
        None
    }
}
fn projline(t: &str) -> Option<Caps> {
    if projline_pre(t) {
        projline_rx().match_(t)
    } else {
        None
    }
}

fn g<'a>(m: &Caps, s: &'a str, i: usize) -> Option<&'a str> {
    grp(m, s, i)
}
fn g0<'a>(m: &Caps, s: &'a str) -> &'a str {
    grp(m, s, 0).unwrap_or("")
}
fn end(m: &Caps) -> usize {
    m[0].map_or(0, |x| x.1)
}

fn clean(t: &str) -> String {
    let re = split(t);
    let joined = re.join(" ");
    strip_c(&joined, " ,.;:·-–—|()[]\"'“”").to_string()
}

fn ko(m: &Caps, s: &str) -> Option<(String, bool)> {
    let rx = ko_org_rx();
    let named = |name: &str| g(m, s, rx.group_index(name)).filter(|x| !x.is_empty());
    let whole = strip(g0(m, s)).to_string();
    if named("state").is_some() {
        return Some((whole, true));
    }
    let Some(kind) = named("kind") else {
        let own = named("own2").or_else(|| named("own3")).unwrap_or("");
        return if ko_common_rx().fullmatch(own).is_some() { None } else { Some((whole, true)) };
    };
    let own = named("own").unwrap_or("");
    let legal = named("legal").or_else(|| named("legal2")).is_some();
    let last = last_char(own);
    if !legal
        && (n(own) < 2 && !matches!(last, Some('대' | '여' | '남'))
            || ko_common_rx().fullmatch(own).is_some()
            || kind == "공사" && works_rx().fullmatch(own).is_some()
            || matches!(last, Some('신' | '요' | '초')) && kind.ends_with('청'))
    {
        return None;
    }
    Some((whole, legal || ko_firm_rx().is_search(kind)))
}

struct Org {
    name: String,
    strong: bool,
    rest: String,
}

fn en(t: &str) -> R<Option<Org>> {
    let fail = || Bail("sheet mark: name index".into());
    let t = en_lead_rx().sub("", t);
    if let Some(m) = fixed_rx().match_(&t) {
        return Ok(Some(Org { name: g0(&m, &t).to_string(), strong: true, rest: t[end(&m)..].to_string() }));
    }
    let w: Vec<&str> = t.split(' ').take(16).collect();
    const PUNCT: &str = ",.;:()'’\"";
    let ends = |x: &str, set: &str| last_char(x).map_or(false, |c| set.contains(c));
    let mut last: Option<usize> = None;
    let mut firm: Option<usize> = None;
    let mut i = 0;
    while i < w.len() {
        let x = w[i];
        let mut core = strip_c(x, PUNCT).to_string();
        if core.is_empty() || !(upper0(x) || i > 0 && link(x)) {
            break;
        }
        if is_upper(&core) && n(&core) > 3 {
            core = capitalize(&core);
        }
        if core.contains('/') || n(&core) == 2 && is_upper(&core) && en_kind(&core) && is_upper(w[if i == 0 { w.len() - 1 } else { i - 1 }]) {
            break;
        }
        if en_kind(&core) && (en_firm(&core) || !w[..i].iter().any(|z| link(z) && *z != "&")) && i > 0 {
            last = Some(i);
            if firm.is_none() && en_firm(&core) && !w[..i].iter().all(|z| en_common(&lower(strip_c(z, ",.'’"))) || link(z)) {
                firm = Some(i);
            }
        }
        if of_word(&core) && i + 2 < w.len() && (w[i + 1] == "of" || w[i + 1] == "for") && !ends(x, ",;:.)") {
            last = Some(i);
            break;
        }
        i += 1;
        if ends(x, ",;:.)") && !dotted_rx().is_search(x) && !(x.ends_with(',') && i < w.len() && ["Ltd", "Inc", "LLC", "LLP", "PLC", "Limited", "Co", "Corp"].contains(&strip_c(w[i], ",."))) {
            break;
        }
        if w[i - 1] == "for" || (w[i - 1] == "of" || w[i - 1] == "in") && last.is_some() {
            break;
        }
    }
    let Some(mut last) = last else { return Ok(None) };
    let at = |k: usize| w.get(k).copied().ok_or_else(fail);
    if let Some(f) = firm {
        if f < last && last + 1 < w.len() && upper0(w[last + 1]) && !ends(w[last], ",;:)") {
            last = f;
            while ["Ltd", "Limited", "Inc", "LLC", "LLP", "PLC", "plc", "Trust", "Group"].contains(&strip_c(at(last + 1)?, ",.;:()")) {
                last += 1;
            }
        }
    }
    let kind = strip_c(at(last)?, ",.;:()'’\"");
    let mut e = last;
    if !ends(w[last], ",;:)") && of_word(kind) && last + 2 < w.len() && (w[last + 1] == "of" || w[last + 1] == "for") {
        let j = last + 2 + (w[last + 2] == "the") as usize;
        let mut k = j;
        while k < w.len() && (upper0(w[k]) || k > j && k + 1 < w.len() && upper0(w[k + 1]) && (w[k] == "and" || w[k] == "&" || w[k] == "of" && of_word(w[k - 1]))) {
            k += 1;
            let c = last_char(w[k - 1]).ok_or_else(fail)?;
            if ".;:)".contains(c) || c == ',' && !(k < w.len() && upper0(w[k]) && w[k..w.len().min(k + 4)].iter().any(|x| *x == "and" || *x == "&")) {
                break;
            }
        }
        if k == j {
            return Ok(None);
        }
        if k < w.len() && !",.;:)".contains(last_char(w[k - 1]).ok_or_else(fail)?) && ["of", "for", "and", "to", "in", "on"].contains(&w[k]) {
            return Ok(None);
        }
        e = k - 1;
    }
    let mut name: Vec<&str> = w[..(e + 1).min(w.len())].to_vec();
    let c = if is_upper(kind) && n(kind) > 3 { capitalize(kind) } else { kind.to_string() };
    let own: Vec<String> = name.iter().filter(|x| !link(x)).map(|x| lower(strip_c(x, PUNCT))).collect();
    let first = own.first().map(String::as_str);
    let great = name.len() > 2 && ["national", "royal", "federal", "european", "united", "world"].contains(&first.ok_or_else(fail)?) && (en_firm(kind) || kind == "Office" || kind == "Board");
    if name.len() < 2
        || last > 8
        || name.len() > 13
        || !en_firm(&c) && e == last && en_common(first.ok_or_else(fail)?) && !great
        || own.iter().all(|x| en_common(x) || en_kind(&capitalize(x))) && !(name.len() > 2 && e > last) && !great
    {
        return Ok(None);
    }
    if !en_firm(&c) && !ends(w[e], ",;:)") && w.get(e + 1).map_or(false, |x| *x == "&" || *x == "and") && w.len() > e + 2 && upper0(w[e + 2]) {
        e += 2;
        name = w[..e + 1].to_vec();
    }
    let tail = w[(e + 1).min(w.len())..].join(" ");
    let rest = match last_char(at(e)?) {
        Some(c) if ",;:)".contains(c) => format!("{} {}", c, tail),
        Some(_) => {
            if e + 1 < w.len() {
                format!(" {}", tail)
            } else {
                String::new()
            }
        }
        None => return Err(fail()),
    };
    let joined = name.join(" ");
    let nm = press_rx().sub("", rstrip_c(&joined, ",;:)"));
    let nm = if dotted_rx().is_search(&nm) { nm } else { nm.trim_end_matches('.').to_string() };
    Ok(Some(Org { name: nm, strong: en_firm(&c) || e > last, rest }))
}

fn org_at(t: &str, weak: bool, after: bool) -> R<Option<Org>> {
    let t = clean(&dash_lead_rx().sub("", t));
    if let Some(m) = ko_org_at(&t) {
        return Ok(match ko(&m, &t) {
            Some((name, strong)) if strong || weak => Some(Org { name, strong, rest: t[end(&m)..].to_string() }),
            _ => None,
        });
    }
    if let Some(m) = if cj_org_pre(&t) { cj_org_rx().match_(&t) } else { None } {
        let name = g0(&m, &t);
        return Ok(if name.ends_with("分公司") { None } else { Some(Org { name: name.to_string(), strong: true, rest: t[end(&m)..].to_string() }) });
    }
    let mut o = if upper0(&t) || t.starts_with("the ") { en(&t)? } else { None };
    if o.is_none() {
        if let Some(m) = euro_rx().match_(&t) {
            o = Some(Org { name: g0(&m, &t).to_string(), strong: true, rest: t[end(&m)..].to_string() });
        }
    }
    Ok(o.filter(|o| {
        !(!(o.strong || weak) || !after && after_cap_rx().is_match(&o.rest) && !after_paren_rx().is_match(&o.rest) || after && !o.strong && after_cap2_rx().is_match(&o.rest))
    }))
}

fn dept(t: &str) -> bool {
    let w: Vec<String> = split(t).into_iter().filter(|x| !link(x)).map(|x| lower(strip_c(x, ",&()"))).collect();
    (1..=4).contains(&w.len()) && w.iter().all(|x| en_common(x) || x.is_empty())
}

fn blank(t: &str) -> bool {
    blank_rx().is_match(t) || t.split('\n').next().unwrap_or("").contains("OO")
}

fn unit_end(u: &str) -> bool {
    if unit_en_rx().is_search(u) {
        return true;
    }
    u.char_indices().any(|(p, _)| !u[..p].chars().next_back().map_or(false, is_space) && unit_ko_rx().match_at(u, p).is_some())
}

fn value(t: &str, sure: bool) -> R<Option<String>> {
    if blank(t) || is_header(strip(t)) || rstrip(t).ends_with([':', '：']) {
        return Ok(None);
    }
    let t = clean(&phone_rx().sub(" ", &paren_tel_rx().sub(" ", t)));
    if t.is_empty() || n(&t) > 120 {
        return Ok(None);
    }
    let parts = value_split_rx().split_all(&t);
    let mut us: Vec<&str> = vec![&t];
    us.extend(parts.iter().copied().filter(|x| !x.is_empty()).take(4));
    for u in us {
        if let Some(o) = org_at(u, true, true)? {
            let z = match for_rx().match_(&o.rest) {
                Some(m) => org_at(g(&m, &o.rest, 1).unwrap_or(""), true, false)?,
                None => None,
            };
            return Ok(Some(match z {
                Some(z) if z.strong => z.name,
                _ => o.name,
            }));
        }
    }
    let m = for_search_rx().search(&t).or_else(|| of_at_rx().match_(&t));
    if let Some(m) = m {
        if let Some(z) = org_at(g(&m, &t, 1).unwrap_or(""), true, false)? {
            if z.strong {
                return Ok(Some(z.name));
            }
        }
    }
    let mut u = clean(value_split_rx().split_first(&t));
    if !sure || unit_end(&u) || !(2..=40).contains(&n(&u)) || digit0(&u) || is_header(&u) || datelab_rx().is_match(&u) || label_head_rx().is_match(&u) {
        return Ok(None);
    }
    if has_wide(&u) {
        while dept_rx().is_search(&u) {
            u = dept_rx().sub("", &u);
        }
        return Ok(if split(&u).len() <= 3 && n(&u) >= 2 && !verb_end_rx().is_search(&u) { Some(u) } else { None });
    }
    let w = split(&u);
    let ok = w.len() <= 7
        && n(&u) >= 3
        && w.iter().all(|x| upper0(x) || digit0(x) || link(x))
        && !w.iter().all(|x| en_common(&lower(x)) || link(x));
    Ok(if ok { Some(u) } else { None })
}

fn set_order(items: impl Iterator<Item = usize>) -> Vec<usize> {
    fn put(table: &mut [Option<usize>], v: usize) {
        let mask = table.len() - 1;
        let mut perturb = v;
        let mut i = v & mask;
        loop {
            let probes = if i + 9 <= mask { 9 } else { 0 };
            for k in i..=i + probes {
                match table[k] {
                    None => {
                        table[k] = Some(v);
                        return;
                    }
                    Some(x) if x == v => return,
                    _ => {}
                }
            }
            perturb >>= 5;
            i = (i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb)) & mask;
        }
    }
    let mut table: Vec<Option<usize>> = vec![None; 8];
    let mut used = 0;
    for v in items {
        let before = table.iter().flatten().count();
        put(&mut table, v);
        if table.iter().flatten().count() == before {
            continue;
        }
        used += 1;
        let mask = table.len() - 1;
        if used * 5 >= mask * 3 {
            let mut size = 8;
            while size <= used * 4 {
                size <<= 1;
            }
            let mut t2 = vec![None; size];
            for x in table.iter().flatten() {
                put(&mut t2, *x);
            }
            table = t2;
        }
    }
    table.into_iter().flatten().collect()
}

fn lines(part: &[Blk]) -> R<Vec<(usize, String)>> {
    let mut out = vec![];
    for (bi, b) in part.iter().enumerate().skip(1) {
        if b.t == T::P {
            if !b.text.is_empty() {
                out.push((bi, collapse(&b.text)));
            }
        } else if b.t == T::Table {
            let len = b.rows.len();
            for q in set_order((0..len.min(2)).chain(len.saturating_sub(3)..len)) {
                let row = &b.rows[q];
                let f: Vec<&Cell> = row.iter().filter(|c| c.kids.iter().any(|k| !k.1.is_empty())).collect();
                if f.len() == 1 && row.len() != 2 {
                    out.push((bi, strip(&f[0].joined()).to_string()));
                }
            }
        }
    }
    Ok(out)
}

fn cell_text(c: &Cell) -> String {
    strip(&c.joined()).to_string()
}
fn full(r: &Rx, t: &str) -> bool {
    r.fullmatch(t).is_some()
}

fn pairs(part: &[Blk]) -> R<Vec<(String, String)>> {
    let mut out: Vec<(String, String)> = vec![];
    for b in &part[1..] {
        let rows = &b.rows;
        if b.t != T::Table || rows.is_empty() {
            continue;
        }
        let head: Vec<String> = rows[0].iter().map(cell_text).collect();
        if rows.len() >= 2 {
            let known: Vec<&Cell> = rows[0].iter().zip(&head).filter(|(_, t)| !t.is_empty() && n(t) <= 34 && (is_iss(t) || is_pro(t))).map(|x| x.0).collect();
            for c in known {
                if rows.len() == 2 && head.iter().filter(|t| !t.is_empty() && (is_iss(t) || is_pro(t) || is_by(t) || is_datelab(t))).count() < 2 {
                    continue;
                }
                let mut one: Option<String> = None;
                for r in &rows[1..] {
                    let v = r.iter().find(|x| x.c == c.c).map(cell_text).unwrap_or_default();
                    if !v.is_empty() && one.as_ref().map_or(false, |o| *o != v) {
                        one = None;
                        break;
                    }
                    if !v.is_empty() {
                        one = Some(v);
                    }
                }
                if let Some(one) = one.filter(|x| !x.is_empty()) {
                    out.push((cell_text(c), one));
                }
            }
        }
        if rows.len() > 25 {
            continue;
        }
        let rs: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(cell_text).collect()).collect();
        let widest = rs.iter().map(|r| r.iter().filter(|x| !x.is_empty()).count()).max().unwrap_or(0);
        if widest > if rs.len() <= 3 { 6 } else { 4 } {
            continue;
        }
        let mut theirs: i64 = 0;
        for (q, r) in rs.iter().enumerate() {
            let f: Vec<(&String, &Cell)> = r.iter().zip(&rows[q]).filter(|(x, _)| !x.is_empty()).collect();
            if f.len() == 1 {
                theirs = if n(f[0].0) <= 20 && is_others(f[0].0) { 99 } else { 0 };
            } else if !f.is_empty() && f[0].1.rs > 1 && n(f[0].0) <= 20 {
                theirs = if is_others(f[0].0) { f[0].1.rs } else { 0 };
            }
            if q == 0 && rs.len() > 2 && rows[0].first().ok_or_else(|| Bail("sheet mark: empty row".into()))?.header {
                let labelled = r.len() == 2
                    && !is_header(if r[1].is_empty() { "-" } else { &r[1] })
                    && rs[1..].iter().filter(|x| !x.is_empty()).any(|x| is_iss(&x[0]) || is_pro(&x[0]) || is_datelab(&x[0]));
                if !labelled {
                    continue;
                }
            }
            for j in 0..r.len().saturating_sub(1) {
                let (a, v) = (&r[j], &r[j + 1]);
                if !a.is_empty() && !v.is_empty() && n(a) <= 34 && !((theirs != 0 || j > 0 && n(&r[j - 1]) <= 20 && is_others(&r[j - 1])) && is_ambig(strip_c(a, " :："))) {
                    out.push((a.clone(), v.clone()));
                }
            }
            for x in r {
                if x.is_empty() || n(x) > 90 {
                    continue;
                }
                if let Some(m) = if has_colon(x) { lab_rx().match_(x) } else { None } {
                    let (l, v) = (g(&m, x, 1).unwrap_or(""), g(&m, x, 2).unwrap_or(""));
                    if !(theirs != 0 && is_ambig(strip(l))) {
                        out.push((l.to_string(), v.to_string()));
                    }
                }
            }
            theirs = 0.max(theirs - 1);
        }
    }
    Ok(out)
}

fn title_orgs(t: &str) -> R<Vec<(String, bool)>> {
    let mut o = org_at(t, true, true)?;
    if o.is_none() && small_word_rx().is_search(t) && !t.contains(" of ") && !t.contains(" for ") {
        let u = match small_sub_rx().search(t) {
            Some(m) => {
                let (a, b) = m[0].unwrap();
                format!("{} {}{}{}", &t[..a], lower(g(&m, t, 1).unwrap_or("")), g(&m, t, 2).unwrap_or(""), &t[b..])
            }
            None => t.to_string(),
        };
        o = org_at(&u, true, true)?;
    }
    let mut out: Vec<(String, bool)> = match o {
        Some(o) if key(&o.name) != key(t) => vec![(o.name, o.strong)],
        _ => vec![],
    };
    let pieces = if t.contains(['-', '–', '—', '|', '·', '/', ':', '：', '(', ')', '[', ']']) { title_split_rx().split_all(t) } else { vec![t] };
    for u in pieces.into_iter().skip(1) {
        if u.is_empty() {
            continue;
        }
        if let Some(o) = org_at(u, true, false)? {
            if !long_tail_rx().is_match(&o.rest) {
                out.push((o.name, o.strong));
            }
        }
    }
    let distinct: HashSet<String> = out.iter().map(|x| key(&x.0)).collect();
    Ok(if distinct.len() < 2 { out } else { vec![] })
}

struct Words<'a> {
    parts: &'a [&'a [Blk]],
    cache: std::cell::OnceCell<HashSet<String>>,
}
impl Words<'_> {
    fn has(&self, x: &str) -> bool {
        self.cache
            .get_or_init(|| {
                let mut out = HashSet::new();
                for p in self.parts {
                    for b in &p[1..] {
                        if b.t == T::P {
                            lower_words(&b.text, &mut out);
                        }
                    }
                }
                out
            })
            .contains(x)
    }
}
fn lower_words(t: &str, out: &mut HashSet<String>) {
    let mut prev: Option<char> = None;
    let mut start: Option<usize> = None;
    let mut ok = false;
    for (i, c) in t.char_indices() {
        if c.is_ascii_lowercase() {
            if start.is_none() {
                start = Some(i);
                ok = !prev.map_or(false, |p| is_word(p) || p == '\'' || p == '’');
            }
        } else if let Some(a) = start.take() {
            if ok && i - a >= 3 {
                out.insert(t[a..i].to_string());
            }
        }
        prev = Some(c);
    }
    if let Some(a) = start {
        if ok && t.len() - a >= 3 {
            out.insert(t[a..].to_string());
        }
    }
}

fn capital_name(t: &str, words: &Words) -> Option<String> {
    let m = capital_rx().match_(t)?;
    let name = g(&m, t, 1)?;
    let f: Vec<&str> = split(name).into_iter().filter(|x| *x != "&").collect();
    let ok = (2..=4).contains(&f.len())
        && !is_upper(name)
        && !name.chars().any(is_digit_py)
        && f.iter().all(|x| !en_common(&lower(x)) || en_kind(x))
        && !en_common(&lower(f[0]))
        && f.iter().all(|x| !words.has(&lower(x)));
    if ok {
        Some(name.to_string())
    } else {
        None
    }
}

fn split_cells(t: &str) -> Vec<&str> {
    let mut out = vec![];
    let (mut last, mut p) = (0, 0);
    let (bar, colon) = (t.contains(['|', '•']), has_colon(t));
    if !bar && !colon {
        return vec![t];
    }
    while p < t.len() {
        let here = t[p..].chars().next().map_or(' ', |c| c);
        let a = if bar && (is_space(here) || here == '|' || here == '•') { split_a_rx().match_at(t, p) } else { None };
        let m = a.or_else(|| {
            let sep = is_space(here) || matches!(here, ',' | ';' | '/');
            if colon && sep && t[..p].chars().next_back().map_or(false, |c| !is_space(c)) {
                split_b_rx().match_at(t, p)
            } else {
                None
            }
        });
        match m {
            Some(m) if end(&m) > p => {
                out.push(&t[last..p]);
                last = end(&m);
                p = last;
            }
            _ => p += t[p..].chars().next().map_or(1, char::len_utf8),
        }
    }
    out.push(&t[last..]);
    out
}

struct Found {
    found: Vec<(String, i64, i64, String)>,
    index: HashMap<String, usize>,
    deep: HashMap<String, HashSet<usize>>,
    proj: Vec<(String, i64, String)>,
    nparts: usize,
    i: usize,
}
impl Found {
    fn add(&mut self, name: Option<&str>, mut rank: i64) {
        let Some(name) = name.filter(|x| !x.is_empty()) else { return };
        let k = key(name);
        if n(&k) < 2 {
            return;
        }
        let i = self.i;
        if self.nparts > 8 && 1 < i && i < self.nparts - 2 && rank < 2 {
            let d = self.deep.entry(k.clone()).or_default();
            d.insert(i);
            rank = if d.len() > 1 { 2 } else { 9 };
        }
        match self.index.get(&k) {
            Some(&at) => {
                let e = &mut self.found[at];
                e.1 = e.1.min(rank);
                e.2 += 1;
            }
            None => {
                self.index.insert(k.clone(), self.found.len());
                self.found.push((k, rank.min(9), 1, name.to_string()));
            }
        }
    }
    fn value(&mut self, t: &str, sure: bool, rank: i64) -> R<()> {
        let v = value(t, sure)?;
        self.add(v.as_deref(), rank);
        Ok(())
    }
    fn project(&mut self, name: &str, rank: i64) {
        let mut nm = part_the_rx().sub("", &clean(name));
        if (3..=60).contains(&n(&nm))
            && nm.chars().any(crate::infer::is_alpha)
            && !is_header(&nm)
            && !blank(&nm)
            && !split(&nm).iter().all(|x| proj_common(&lower(x)) || link(x))
        {
            if split(&nm).len() > 1 {
                nm = proj_tail_rx().sub("", &nm);
            }
            let k = key(&nm);
            match self.proj.iter_mut().find(|e| e.0 == k) {
                Some(e) => e.1 = e.1.min(rank),
                None => self.proj.push((k, rank, nm)),
            }
        }
    }
}

pub(crate) fn who(parts: &[&[Blk]], titles: &[Option<String>]) -> R<(Option<String>, Option<String>)> {
    let mut st = Found { found: vec![], index: HashMap::new(), deep: HashMap::new(), proj: vec![], nparts: parts.len(), i: 0 };
    let mut lead: Vec<(usize, String, bool)> = vec![];
    let words = Words { parts, cache: Default::default() };
    for (i, p) in parts.iter().enumerate() {
        st.i = i;
        let ls = lines(p)?;
        let mut prs = pairs(p)?;
        let table = p.iter().position(|b| b.t == T::Table).unwrap_or(p.len());
        let above = |bi: usize| bi >= 1 && bi < table;
        let mut label: Option<String> = None;
        let mut block: Vec<(String, i64)> = vec![];
        for (j, (bi, t)) in ls.iter().enumerate() {
            let (bi, b) = (*bi, &p[*bi]);
            let mut t: String = t.clone();
            if n(&t) > 700 {
                continue;
            }
            if label.is_some() {
                st.value(&t, false, 1)?;
            }
            let nx: &str = if j + 1 < ls.len() && b.t == T::P && p[ls[j + 1].0].t == T::P { &ls[j + 1].1 } else { "" };
            if !nx.is_empty() && n(&t) <= 30 && n(nx) <= 120 && !nx.ends_with([':', '：']) {
                if is_iss(&t) {
                    if org_at(nx, true, true)?.is_some() {
                        prs.push((t.clone(), nx.to_string()));
                    }
                } else if is_by(&t) {
                    st.value(nx, false, 1)?;
                } else if is_pro(&t) && j + 2 <= ls.len() && !is_iss(nx) && !is_by(nx) && !is_datelab(nx) && j > 0 {
                    let before = &ls[if j >= 2 { j - 2 } else { ls.len() - 1 }].1;
                    let ok = is_iss(before) || is_datelab(before) || j + 2 < ls.len() && (is_datelab(&ls[j + 2].1) || is_iss(&ls[j + 2].1));
                    if ok {
                        prs.push((t.clone(), nx.to_string()));
                    }
                }
            }
            label = (if has_colon(&t) { label_line_rx().match_(&t) } else { None }).and_then(|m| {
                let l = g(&m, &t, 1).unwrap_or("");
                let s = strip(l);
                if is_iss(s) || is_by(s) {
                    Some(l.to_string())
                } else {
                    None
                }
            });
            if trig_pre(&t) && trig_rx().is_search(&t) {
                if n(&t) <= 300 {
                    for s in split_cells(&t) {
                        if let Some(m) = if has_colon(s) { lab_rx().match_(s) } else { None } {
                            prs.push((g(&m, s, 1).unwrap_or("").to_string(), g(&m, s, 2).unwrap_or("").to_string()));
                        }
                    }
                }
                if n(&t) <= 160 {
                    let mut m = byline_iss_rx().match_(&t);
                    if !m.as_ref().map_or(false, |m| lower(g(m, &t, 1).unwrap_or("")).ends_with(" by")) {
                        m = byline_by_rx().match_(&t);
                    }
                    if let Some(m) = m {
                        if !is_datelab(g(&m, &t, 1).unwrap_or("")) {
                            st.value(&t[end(&m)..], false, 1)?;
                        }
                    }
                    if let Some(m) = x_wrote_rx().match_(&t) {
                        if let Some(o) = org_at(g(&m, &t, 1).unwrap_or(""), true, false)? {
                            if n(&t) <= 60 {
                                st.add(Some(&o.name), 1);
                            }
                        }
                    }
                }
                if let Some(m) = own_rx().match_(&t) {
                    st.value(g(&m, &t, 1).unwrap_or(""), true, 2)?;
                }
                if n(&t) <= 400 {
                    if let Some(m) = if rights_pre(&t) { rights_rx().search(&t) } else { None } {
                        let got = g(&m, &t, 1).filter(|x| !x.is_empty()).or_else(|| g(&m, &t, 2)).unwrap_or("");
                        let u = rights_split_rx().split_first(got);
                        if !crown_rx().is_search(u) {
                            st.value(u, true, 1)?;
                        }
                    }
                }
                if let Some(m) = if rights_pre(&t) { rights_head_rx().match_(&t) } else { None } {
                    if let Some(o) = org_at(&uk_rx().sub("", g(&m, &t, 1).unwrap_or("")), true, false)? {
                        if o.strong && strip_c(&o.rest, " ,").is_empty() {
                            st.add(Some(&o.name), 1);
                        }
                    }
                }
                if let Some(m) = en_says_rx().search(&t) {
                    let u = g(&m, &t, 1).unwrap_or("");
                    let mut o = org_at(u, true, false)?;
                    if o.is_none() {
                        let inner = part_of_rx().search(u).map_or("", |m| g(&m, u, 1).unwrap_or(""));
                        o = org_at(inner, true, false)?;
                    }
                    let z = match &o {
                        Some(o) => match for_rx_plus().match_(&o.rest) {
                            Some(m) => org_at(g(&m, &o.rest, 1).unwrap_or(""), true, false)?,
                            None => None,
                        },
                        None => None,
                    };
                    let nm: Option<String> = match &o {
                        Some(o) if !o.name.is_empty() => Some(o.name.clone()),
                        _ => names_list_rx().match_(u).map(|m| g0(&m, u).to_string()),
                    };
                    match z {
                        Some(z) if z.strong => st.add(Some(&z.name), 1),
                        _ => st.add(nm.as_deref(), 1),
                    }
                }
                if n(&t) <= 300 && ko_org_pre(&t) && ko_this_rx().is_search(&t) {
                    let mut s = String::with_capacity(t.len() + 8);
                    let mut prev = None;
                    for (at, c) in t.char_indices() {
                        if matches!(prev, Some('가'..='힣')) && ko_particle_rx().match_at(&t, at).is_some() {
                            s.push('\u{200b}');
                        }
                        s.push(c);
                        prev = Some(c);
                    }
                    let mut pos = 0;
                    while let Some(m) = ko_org_rx().search_from(&s, pos) {
                        let e = end(&m);
                        if let Some((name, _)) = ko(&m, &s) {
                            if ko_says_rx().is_match(s[e..].trim_start_matches('\u{200b}')) {
                                st.add(Some(&name), 1);
                            }
                        }
                        if e <= pos {
                            break;
                        }
                        pos = e;
                    }
                }
                if let Some(m) = cj_says_rx().search(&t) {
                    if let Some(o) = org_at(g(&m, &t, 1).unwrap_or(""), true, false)? {
                        st.add(Some(&o.name), 1);
                    }
                }
                if ask_rx().is_search(&t) {
                    if let Some(m) = contact_rx().search(&t) {
                        if let Some(o) = org_at(g(&m, &t, 1).unwrap_or(""), true, true)? {
                            if o.strong {
                                st.add(Some(&o.name), 2);
                            }
                        }
                    }
                }
                if let Some(m) = ask_ko_rx().search(&t) {
                    if let Some(o) = org_at(&t[end(&m)..], true, false)? {
                        if o.strong {
                            st.add(Some(&o.name), 2);
                        }
                    }
                }
                if n(&t) <= 160 && part_word_pre(&t) && part_word_rx().is_search(&t) {
                    let mut pos = 0;
                    while let Some(m) = projsay_rx().search_from(&t, pos) {
                        let m1 = g(&m, &t, 1).filter(|x| !x.is_empty());
                        let x = m1.or_else(|| g(&m, &t, 2)).unwrap_or("");
                        if m1.is_some() || !det_rx().is_search(x) {
                            st.project(x, 2);
                        }
                        if end(&m) <= pos {
                            break;
                        }
                        pos = end(&m);
                    }
                }
                if n(&t) <= 160 {
                    let mut pos = 0;
                    while let Some(m) = projname_rx().search_from(&t, pos) {
                        let lw = lower(g(&m, &t, 1).unwrap_or(""));
                        if !proj_common(&lw) && !words.has(&lw) {
                            st.project(g0(&m, &t), 2);
                        }
                        if end(&m) <= pos {
                            break;
                        }
                        pos = end(&m);
                    }
                }
            }
            if n(&t) <= 100 && b.t == T::P && above(bi) && (j > 0 || i > 0) && line_marks_rx().is_search(&t) {
                let mut u: Vec<Org> = vec![];
                for s in dot_split_rx().split_all(&t) {
                    if s.is_empty() {
                        continue;
                    }
                    if let Some(o) = org_at(s, true, false)? {
                        if strip_c(&o.rest, " ,.").is_empty() || dept_rx().is_search(&format!(" {}", strip(&o.rest))) || dash_word_rx().is_match(&o.rest) {
                            u.push(o);
                        }
                    }
                }
                let mut one = u.len() == 1;
                if one {
                    for x in dash_split_rx().split_all(&u[0].rest).into_iter().skip(1) {
                        if !x.is_empty() && org_at(x, true, false)?.is_some() {
                            one = false;
                            break;
                        }
                    }
                }
                if one {
                    let o = &u[0];
                    if i == 0 && j > 0 {
                        block.push((o.name.clone(), 1));
                    } else {
                        lead.push((i, o.name.clone(), o.strong));
                    }
                }
            } else if i > 0 && j > 0 && n(&t) <= 60 && b.t == T::P && above(bi) {
                if let Some(o) = org_at(&t, true, false)? {
                    if strip_c(&o.rest, " ,.").is_empty() || dept_rx().is_search(&format!(" {}", strip_c(&o.rest, " ,"))) {
                        lead.push((i, o.name, o.strong));
                    }
                }
            }
            if n(&t) <= 80 && b.t == T::P {
                let top = i == 0 && above(bi);
                let first = first_char(&t).ok_or_else(|| Bail("sheet mark: empty line".into()))?;
                let dash = "-–—".contains(first);
                let foot = b.cap_of.is_none() && {
                    let at = p.iter().position(|z| veq(&z.v, &b.v)).unwrap_or(bi);
                    !p[at..].iter().any(|z| z.t == T::Table)
                };
                if top || dash || foot || i == 0 && b.cap_of.is_none() {
                    let mut o = org_at(&t, top || dash || foot, true)?;
                    let x = if o.is_none() && top && j > 0 && upper0(&t) { en(&t)? } else { None };
                    if let Some(x) = x {
                        let head = split(&x.name).first().map(|h| lower(h)).ok_or_else(|| Bail("sheet mark: name".into()))?;
                        if !words.has(&head) && (projline(strip(&x.rest)).is_some() || dept(&x.rest)) {
                            o = Some(x);
                        }
                    }
                    let r: String = o.as_ref().map_or(String::new(), |o| strip_c(&o.rest, " ,").to_string());
                    if let Some(o) = &o {
                        if confid_rx().is_match(&r) {
                            st.add(Some(&o.name), 1);
                            continue;
                        }
                        if key(&o.name) == key(&t) && top && !dash {
                            block.push((o.name.clone(), if o.strong || j > 0 { 1 } else { 2 }));
                        } else if r.is_empty()
                            || lstrip(&o.rest).chars().next().map_or(true, |c| c == ',' || c == '(') && split(&r).len() <= 4
                            || has_wide(&o.name) && split(&r).len() <= 5 && (dept_rx().is_search(&format!(" {}", r)) || projline(&r).is_some())
                            || projline(&r).is_some()
                            || dept(&r)
                        {
                            let dr = || dept_rx().is_search(&format!(" {}", r));
                            let rank = if top || dash {
                                if o.strong || !r.is_empty() {
                                    1
                                } else {
                                    2
                                }
                            } else if o.strong && (r.is_empty() && i == 0 || foot && (dr() || comma_no_rx().is_match(&o.rest))) || foot && !r.is_empty() && dr() {
                                2
                            } else {
                                9
                            };
                            if top && !dash {
                                block.push((o.name.clone(), rank));
                            } else {
                                st.add(Some(&o.name), rank);
                            }
                            if !r.is_empty() {
                                t = r.clone();
                            }
                        }
                    }
                }
                if top {
                    if let Some(m) = projline(&t) {
                        if j > 0 {
                            let x = g(&m, &t, 1).filter(|x| !x.is_empty()).or_else(|| g(&m, &t, 2)).unwrap_or("");
                            st.project(x, 1);
                        }
                    }
                }
            }
            if i == 0 && j < 3 && (above(bi) || b.t == T::Table) && n(&t) <= 120 {
                for (name, _) in title_orgs(&t)? {
                    st.add(Some(&name), 3);
                }
            }
        }
        let take = if block.len() < 3 { 1 } else { block.len() };
        for (name, rank) in block.iter().take(take) {
            st.add(Some(name), *rank);
        }
        for (a, v) in &prs {
            let a = strip_c(a, " :：*※·-");
            if n(v) > 120 {
                continue;
            }
            if is_iss(a) {
                st.value(v, true, 0)?;
            } else if is_by(a) {
                st.value(v, false, 1)?;
            } else if is_pro(a) && !v.ends_with([':', '：']) {
                st.project(v, 0);
            }
        }
    }
    let mut heads: Vec<(String, i64, String, bool)> = vec![];
    let mut head = |name: &str, sure: bool| {
        let k = key(name);
        match heads.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1 += 1,
            None => heads.push((k, 1, name.to_string(), sure)),
        }
    };
    st.i = 0;
    for (q, t) in titles.iter().enumerate().skip(1) {
        let Some(t) = t.as_deref().filter(|t| !t.is_empty() && n(t) <= 160) else { continue };
        let mut ns = title_orgs(t)?;
        ns.truncate(1);
        let cap = if ns.is_empty() { capital_name(t, &words) } else { None };
        if let Some((first, _)) = ns.first() {
            let k = key(first);
            lead.retain(|x| x.0 != q || key(&x.1) != k);
        }
        let mut todo: Vec<(String, bool)> = vec![];
        for (name, strong) in &ns {
            let sure = *strong || name.is_ascii() && !words.has(&lower(split(name).first().copied().unwrap_or("")));
            todo.push((name.clone(), sure));
        }
        if let Some(c) = cap {
            todo.push((c, false));
        }
        for (name, sure) in todo {
            head(&name, sure);
        }
    }
    let mut order: Vec<(usize, String)> = vec![];
    let mut last: HashMap<(usize, String), (String, bool)> = HashMap::new();
    for (q, name, strong) in &lead {
        let k = (*q, key(name));
        if !last.contains_key(&k) {
            order.push(k.clone());
        }
        last.insert(k, (name.clone(), *strong));
    }
    for k in order {
        let (name, strong) = &last[&k];
        head(name, *strong);
    }
    let count = heads.len();
    for (_, c, name, sure) in &heads {
        if *c >= 2 || *sure && count == 1 && parts.len() <= 8 {
            st.add(Some(name), if *c >= 2 { 2 } else { 4 });
        }
    }
    let found: Vec<&(String, i64, i64, String)> = st.found.iter().filter(|x| x.1 < 9).collect();
    let mut org = None;
    if let Some(best) = found.iter().map(|x| x.1).min() {
        let mut top: Vec<&(String, i64, i64, String)> = found.iter().copied().filter(|x| x.1 == best).collect();
        top.sort_by_key(|x| -x.2);
        if top.len() > 1 {
            let mut s = top[0];
            for x in &top {
                if n(&x.0) < n(&s.0) {
                    s = x;
                }
            }
            if top.iter().all(|x| x.0.contains(&s.0)) {
                top = vec![s];
            } else if top.len() == 2 && top[0].2 >= 2 * top[1].2 {
                top.truncate(1);
            } else {
                top.clear();
            }
        }
        org = top.first().map(|x| x.3.clone());
    }
    let mut proj = None;
    if let Some(best) = st.proj.iter().map(|x| x.1).min() {
        let mut ps: Vec<&String> = st.proj.iter().filter(|x| x.1 == best).map(|x| &x.2).collect();
        ps.sort_by_key(|x| n(x));
        let k0 = key(ps[0]);
        if ps.len() == 1 || ps.iter().all(|x| key(x).contains(&k0)) {
            proj = Some(ps[0].clone());
        }
    }
    Ok((org, proj.filter(|x| !x.is_empty())))
}
rx!(for_rx_plus, r"\W*(?:for|on behalf of) (?:the )?([A-Z].+)".to_string(), 0);
