"""Infers the structure of flow documents."""
import itertools as _itertools
import collections
import copy
import os
import difflib
import re

from .trace import fire
from . import _nat as _NAT
from . import cellgap
from . import hwpband, hwpclass, hwpfront, hwpletter, hwplevel, hwplook
from . import titlekin
import re as _re_hoist
_rx1 = _re_hoist.compile('(다|니다|세요|해요|어요|아요|에요|예요|습니까|시오)\\s*[.。!?]?\\s*[\\"”’\')]*\\s*$|[.。]\\s*$')
_rx2 = _re_hoist.compile('(음|함|임|됨)\\s*[.。]?\\s*$')
_rx3 = _re_hoist.compile('(음|함|임|됨|님)\\s*[.。]?\\s*[)\\]」』]*\\s*$')
_rx4 = _re_hoist.compile('^\\s*(<[^<>]{1,120}>|＜[^＜＞]{1,120}＞|〈[^〈〉]{1,120}〉)\\s*$')
_rx5 = _re_hoist.compile('^\\s*(<[^<>]{2,40}>|〈[^〈〉]{2,40}〉|\\[[^\\[\\]]{2,40}\\]|【[^【】]{2,80}】|《[^《》]{2,40}》|≪[^≪≫]{2,40}≫)\\s*$')
_rx6 = _re_hoist.compile('^제\\s*\\d+\\s*편')
_rx7 = _re_hoist.compile('^제\\s*\\d+\\s*장')
_rx8 = _re_hoist.compile('^제\\s*\\d+\\s*절')
_rx9 = _re_hoist.compile('^제\\s*\\d+\\s*관')
_rx10 = _re_hoist.compile('^제\\s*\\d+\\s*조(\\s*의\\s*\\d+)?\\s*[(\\[]')
_rx11 = _re_hoist.compile('^[ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ]+\\s*[.)]?\\s|^(?:I|II|III|IV|V|VI|VII|VIII|IX|X)\\.\\s')
_rx12 = _re_hoist.compile('^\\d+\\.\\d+\\.?\\s')
_rx13 = _re_hoist.compile('^\\d+\\.\\d+\\.\\d+\\.?\\s')
_rx14 = _re_hoist.compile('^\\d+\\.\\s')
_rx15 = _re_hoist.compile('^[가나다라마바사아자차카타파하]\\.\\s')
_rx16 = _re_hoist.compile('^\\(?\\d+\\)\\s')
_rx17 = _re_hoist.compile('^\\(?[가나다라마바사아자차카타파하]\\)\\s')
_rx18 = _re_hoist.compile('^[①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮]\\s?')
_rx19 = _re_hoist.compile('^[➊➋➌➍➎➏➐➑➒➓❶❷❸❹❺❻❼❽❾❿]\\s?')
_rx20 = _re_hoist.compile('^\\s*(o(?=\\s)|[\\ue000-\\uf8ff\\U000f0000-\\U000ffffd•·∙◦‣⁃○●◎◇◆□■▪▫▶▷►▸➢➤⇒⇨➔➜➙➛➝➞✓✔※★☆❍❏❑▣◈◉ㅇ–—*+\\-])\\s*')
_rx21 = _re_hoist.compile('^\\s*(\\(?\\d{1,2}\\)|\\d{1,2}\\.(?!\\d)(?!\\s*\\d{1,2}\\.)|[①-⑳]|[가나다라마바사아자차카타파하]\\.|\\(?[가나다라마바사아자차카타파하]\\)|[a-zA-Z]\\)|\\([a-zA-Z]\\)|[ivx]+\\)|[a-z]\\.|(?:i{1,3}|iv|vi{0,3}|ix|x)\\.)\\s+')
_rx22 = _re_hoist.compile('^[<＜〈]\\s*(?:전문\\s*)?(?:개정|신설|삭제|본조신설|제목개정|개정\\s*및\\s*신설)\\b[^<>＜＞〈〉]*[>＞〉]$')
_rx23 = _re_hoist.compile('^[<＜〈\\[]\\s*(?:표|그림|도표|사진|도|Table|Figure|Fig\\.?)\\s*[0-9IVXⅠ-Ⅻ]+')
_rx24 = _re_hoist.compile('^\\s*(<[^<>]{2,80}>|〈[^〈〉]{2,80}〉|&lt;[^<>]{2,80}&gt;)\\s*$')
_rx25 = _re_hoist.compile('^\\s*(\\d{1,2})\\s+(?=[^\\W\\d_])')
_rx26 = _re_hoist.compile('^\\s*(<[^<>]{2,80}>|&lt;[^<>]{2,80}&gt;)\\s*$')
_rx27 = _re_hoist.compile('^\\s*[-–—]\\s*\\S.{2,}\\S\\s*[-–—]\\s*$')
_rx28 = _re_hoist.compile('^\\s*(\\*{1,3}|※|주\\s*\\d*\\))\\s*\\S')
_rx29 = _re_hoist.compile('^\\s*[<〈\\[(]?\\s*(그림|표|도표|사진|Figure|Fig\\.|Table|Chart|차트)\\s*[\\d\\-.]+', 2)
_rx30 = _re_hoist.compile('\\s+')
_rx31 = _re_hoist.compile('[(（][^)）]*[)）]?')
_rx32 = _re_hoist.compile('\\s')
_rx33 = _re_hoist.compile('년\\s*월\\s*일|\\d{4}|귀하|귀중|서명|\\(인\\)|[:：]')
_rx34 = _re_hoist.compile('(?:[가-힣A-Za-z] )+[가-힣A-Za-z]')
_rx35 = _re_hoist.compile('\\s*(?:[□■]|[①-⑳]|\\(\\s*\\d{1,2}\\s*\\))')
_rx36 = _re_hoist.compile('\\[\\s*별지|서식\\s*[>\\]］]|[*＊※]')
_rx37 = _re_hoist.compile('년\\s*월\\s*일|귀하|귀중|\\(인\\)')
_rx38 = _re_hoist.compile('[(（\\[［][^)）\\]］]*[)）\\]］]?')
_rx39 = _re_hoist.compile('(?:서|표|증|장|원|신청|양식|서식|목록|명부|대장)$')
_rx40 = _re_hoist.compile('표.{0,2}$')
_rx41 = _re_hoist.compile('[ᄀ-ᇿ\u3040-ヿ\u3130-\u318f㐀-鿿가-\ud7af]')
_rx42 = _re_hoist.compile('[,;:\\-–—(\\[/&]\\s*$|\\.\\.\\.\\s*$|…\\s*$')
_rx43 = _re_hoist.compile('(?i)(?:^|\\s)(?:for|of|and|or|to|the|a|an|in|on|with|by|at|from|as|into|under)\\s*$')
_rx44 = _re_hoist.compile('[,;:\\-–—(\\[/&]\\s*$')
_rx45 = _re_hoist.compile('[a-zß-ÿ)\\]}.,;:]')
_rx46 = _re_hoist.compile('[.!?:;,()\\[\\]\\d]|[-–—]\\s*$')
_rx47 = _re_hoist.compile('(?i)(?:part|section|annex|chapter|appendix)\\b')
_rx48 = _re_hoist.compile('(20\\d\\d\\s*년\\s*(\\d{1,2}\\s*월)?\\s*(\\d{1,2}\\s*일)|20\\d\\d\\s*\\.\\s*\\d{1,2}\\s*\\.\\s*\\d{1,2}|년\\s*월\\s*일)')
_rx49 = _re_hoist.compile('\\(\\s*서\\s*명|\\(\\s*인\\s*\\)|귀\\s*하|서명\\s*또는\\s*인|\\(날인|직인')
_rx50 = _re_hoist.compile('\\d+\\s*mm\\s*[×xX*]\\s*\\d+\\s*mm')
_rx51 = _re_hoist.compile('^\\s*(\\[\\s*별지|■|\\[\\s*서식|<\\s*서식|별지\\s*제)')
_rx52 = _re_hoist.compile('^\\s*※')
_rx53 = _re_hoist.compile('(합니다|바랍니다|드립니다|바람)\\.?\\s*$')
_rx54 = _re_hoist.compile('^\\s*([□○◦▣▶◆■●ㆍ·\\-]|\\d+[.)]|[가-하][.)]|[ⅠⅡⅢⅣⅤIVX]+[.)]|\\(\\d+\\)|제\\d+)')
_rx55 = _re_hoist.compile('^\\s*(?:[-*+]\\s+|[•○●◦□■▪▫◇◆ㅇ·∙▶►☐☑☒※ㆍ]\\s*|\\d{1,3}[.)]\\s*|\\(\\d{1,3}\\)\\s*|[가-하][.)]\\s*|\\([가-하]\\)\\s*|[①-⑳㉑-㉟]\\s*)\\S')
_rx56 = _re_hoist.compile('\\s*[\\(\\[（〔<＜]')
_rx57 = _re_hoist.compile('^\\s*제\\s*\\d+\\s*(조|항)')
_rx58 = _re_hoist.compile('\\s*\\n\\s*')
_rx59 = _re_hoist.compile('[-\\u2010-\\u2015]')
_rx60 = _re_hoist.compile('^(?P<t>.{4,120}?)(?:[.·…_\\-–\\s]{2,}|\\s)(?P<n>\\d{1,3})\\s*$')
_rx61 = _re_hoist.compile('\\W+')
_rx62 = _re_hoist.compile('^\\s*[.…_\\-–—·]{6,}\\s*$')
_rx63 = _re_hoist.compile('^\\s*[•·∙◦○●◎◇◆□■▪▫▶▷►▸➢➤✓✔✗☐☑☒❑❍◻◼\\-–*]?\\s*$')
_rx64 = _re_hoist.compile('[.…·_\\-–\\s]{3,}')
_rx65 = _re_hoist.compile('[\\ue000-\\uf8ff☐☑☒□■✓✔○●]+')
_rx66 = _re_hoist.compile('\\S+@\\S+\\.\\w+|https?://|www\\.')
_rx67 = _re_hoist.compile('[\\d.,%\\s:/()\\-–₩$£€]+')
_rx68 = _re_hoist.compile('\\(?\\d{1,3}[.)]')
_rx69 = _re_hoist.compile('^[^:]{2,30}:\\s*\\S')
_rx70 = _re_hoist.compile('\\d{1,3}')
_rx71 = _re_hoist.compile('[^\\W\\d_]')
_rx72 = _re_hoist.compile('\\d{1,2}(\\.\\d{1,2})*\\.?|[A-Za-z]\\.?')
_rx73 = _re_hoist.compile('\\d+\\.\\d+.*')
_rx74 = _re_hoist.compile('\\d{1,2}[.)]')
_rx75 = _re_hoist.compile('\\s*[<＜]\\s*[^<>]{3,100}?\\s*[>＞]\\s*')
_rx76 = _re_hoist.compile('^\\s*제\\s*\\d+\\s*조(?:\\s*의\\s*\\d+)?\\s*[(（][^()（）]{1,40}[)）]')
_rx77 = _re_hoist.compile('[(（\\[<]')
_rx78 = _re_hoist.compile('[)）\\]>]$')
_rx79 = _re_hoist.compile('(보\\s*도\\s*(참\\s*고\\s*)?|해\\s*명\\s*|설\\s*명\\s*|참\\s*고\\s*|정\\s*정\\s*|반\\s*박\\s*|설\\s*명\\s*·?\\s*해\\s*명\\s*)?자\\s*료')
_rx80 = _re_hoist.compile('보\\s*도\\s*(해\\s*명|설\\s*명|정\\s*정|반\\s*박|참\\s*고)\\s*자\\s*료')
_rx81 = _re_hoist.compile('(보\\s*도\\s*(시\\s*점|일\\s*시)|배\\s*포\\s*(시\\s*점|일\\s*시|일))(\\s|:|$)|^\\d{1,2}월\\s*\\d{1,2}일\\s*\\(.\\).{0,30}(이후|조간|석간|부터)$')
_rx82 = _re_hoist.compile('^(?:(?:19|20)?[0-9OㅇO○ ]{0,4}\\s*년\\s*[0-9OㅇO○ ]{0,3}\\s*월\\s*[0-9OㅇO○ ]{0,3}\\s*일?|(?:19|20)\\d{2}\\s*[.]\\s*\\d{1,2}\\s*[.]\\s*(?:\\d{1,2}\\s*[.]?)?)\\s*\\.?$')
_rx83 = _re_hoist.compile('^(?:19|20)\\d{2}\\s*년\\s*\\d{1,2}\\s*월\\s*$')
_rx84 = _re_hoist.compile('[(（]\\s*(?:(?:서명|날인|직인|도장|인|또는|/|·|,|\\s)+)\\s*[)）]\\s*$')
_rx85 = _re_hoist.compile('^[^.!?。]{2,40}\\s(?:귀하|귀중)\\s*$|^[^\\s.!?。]{2,30}(?:귀하|귀중)\\s*$')
_rx86 = _re_hoist.compile('^\\s*[\\[<〈【(]\\s*(?:별\\s*지|서\\s*식|양\\s*식|별\\s*첨\\s*양\\s*식|별\\s*첨\\s*서\\s*식)\\s*(?:서식|양식)?\\s*(?:제?\\s*[0-9]+\\s*(?:[-의]\\s*[0-9]+\\s*)?호?\\s*)?(?:서\\s*식|양\\s*식)?\\s*[\\]>〉】)]\\s*(?:[<〈(\\[]\\s*(?:개정|신설|전문개정)[^>〉)\\]]{0,40}[>〉)\\]])?\\s*$')
_rx87 = _re_hoist.compile('^(?:위\\s*(?:와|의|에|사항|내용|본인|기재)|이\\s*(?:규정|고시|규칙|영|법|훈령|지침|조례|예규|요령)(?:은|는)\\s|이하\\s)[^\\n]{6,}(?:합니다|입니다|습니다|한다|된다|있다|없다|이다)\\s*\\.\\s*$|^[^\\n]{4,}(?:을|를)\\s*(?:다음|아래|별지|붙임)(?:과|와)?\\s*같이\\s*(?:개정|한다|정한다|신설한다)[^\\n]{0,6}\\.\\s*$')
_rx88 = _re_hoist.compile('^[(（\\[<〈]\\s*단\\s*위\\s*[:：]?[^)）\\]>〉]{1,40}[)）\\]>〉]\\s*$')
_rx89 = _re_hoist.compile('^[가-힣A-Za-z0-9()·ㆍ&.\\- ]{2,30}?\\s?(?:장관|차관|청장|처장|위원장|지사|시장|군수|구청장|교육감|교육장|총장|학장|회장|이사장|대표이사|원장|소장|사장|관장|단장|국장|본부장|센터장|실장)\\s*(?:\\(직인생략\\)|직인생략)?\\s*$')
_rx90 = _re_hoist.compile('^(?:[가-힣A-Za-z()·ㆍ&.]{2,20}\\s+[가-힣A-Za-z()·ㆍ&. ]{1,20}(?:과|팀|부|국|실|처|청|원|단|센터)|[가-힣A-Za-z()·ㆍ&.]{2,24}(?:센터|공단|공사|협회|재단|협의회|연합회|위원회|연맹|조합|본부|사무국|연구원|대학교|병원))\\s*$')
_rx91 = _re_hoist.compile('\\s*[(（]\\s*[월화수목금토일]\\s*[)）]\\s*\\.?$')
_rx92 = _re_hoist.compile('[년.]')
_rx93 = _re_hoist.compile('[□☐☑■]')
_rx94 = _re_hoist.compile('[□☐☑]\\s*(?:동의|예|아니오|해당|있음|없음)(?:\\s*(?:안\\s*함|하지\\s*않음|함))?\\s*$')
_rx95 = _re_hoist.compile('^[0-9ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ①-⑳⑴-⒇가-힣]{1,2}[.)]|^[(（]?\\d')
_rx96 = _re_hoist.compile('[가-힣A-Za-z()·ㆍ&.]{3,16}(?:과|팀|부|국|실|처|청|원|단)')
_rx97 = _re_hoist.compile('^(?:[\\w()·/ㆍ]|\\s(?=[\\w(]))+\\s*[:：]\\s*$')
_rx98 = _re_hoist.compile('^[(（]\\s*(?:앞|뒤|제?\\s*\\d+)\\s*(?:쪽|면|페이지)\\s*[)）]$')
_rx99 = _re_hoist.compile('[.。]\\s*$')
_rx100 = _re_hoist.compile('^\\s*[<\\uff1c]\\s*[^<>\\uff1c\\uff1e]{3,80}?\\s*[>\\uff1e]\\s*$')
_rx101 = _re_hoist.compile('목\\s*차|볼 수|붙\\s*임|참고')
_rx102 = _re_hoist.compile('\\s*(?:[0-9]{1,3}|[IVXivx]{1,5}|[\\u2160-\\u216b\\u2460-\\u2473\\u3260-\\u326d\\u3131-\\u314e])\\s*[.)]?\\s*')
_rx103 = _re_hoist.compile('\\s*(table|tab\\.)\\s*\\d+\\s*[-–—:.]\\s*\\S', 2)
_rx104 = _re_hoist.compile('[.!?。…]\\s*$|[,，、:;]\\s*$')
_rx105 = _re_hoist.compile('[\\"“”\'‘’«»„]')
_rx106 = _re_hoist.compile('https?:|www\\.|\\S@\\S')
_rx107 = _re_hoist.compile('\\b(?:e\\.g|i\\.e)\\.|[.!?]\\s+\\S')
_rx108 = _re_hoist.compile('(?:(?:Section|Article|Sec\\.|Clause|Part|Chapter|\\u00a7)\\s*)?(?:\\d+|[IVXLC]+)(?:[.\\-]\\d+)*[.)]?\\s+([A-Z][^.!?;:]{2,70})\\.')
_rx109 = _re_hoist.compile('[,，、]\\s*$')
_rx110 = _re_hoist.compile("[\\d\\s.,\\-–/()%:~’‘'`]+")
_rx111 = _re_hoist.compile('[^\\W_]')
_rx112 = _re_hoist.compile('^[^\\W\\d_]{1,4}(?:\\s[^\\W\\d_]{1,4})?\\s*[:：]\\s*(\\S.*)$')
_rx113 = _re_hoist.compile('^\\s*(?:[\\[<(【〈]\\s*(?:붙\\s*임|별\\s*첨|별\\s*지|부\\s*록|첨\\s*부)[^\\]>)】〉]{0,30}[\\]>)】〉]|(?:붙\\s*임|별\\s*첨|별\\s*지|부\\s*록)\\s*\\d+\\s*)\\s*$')
_rx114 = _re_hoist.compile('^\\s*[\\[<(【〈]?\\s*(붙\\s*임|별\\s*첨|별\\s*지|부\\s*록|첨\\s*부|참\\s*고|Appendix|Annex|Attachment)(\\s*\\d+|\\s*[#\\-]\\s*\\d+)?\\s*[\\]>)】〉.:]?(\\s|$)', 2)
_rx115 = _re_hoist.compile('^[^\\W\\d_]{1,4}(?:\\s[^\\W\\d_]{1,4})?\\s*[:：]\\s*\\S')
_rx116 = _re_hoist.compile('(?<![\\d.])(?:(?:\\+\\d{1,3}[-.\\s]?)?\\(?0\\d{1,2}\\)?[-.)]\\s?\\d{3,4}[-.]\\d{4}|(?!(?:19|20)\\d\\d-(?:19|20)\\d\\d)\\d{4}-\\d{4})(?![\\d.])')
_rx117 = _re_hoist.compile('^[^\\W\\d_]{1,4}\\s*[:：]\\s*\\S{1,8}(?:\\s*[,/·]\\s*\\S{1,8})*\\s*$')
_rx118 = _re_hoist.compile('^\\s*제\\s*목\\s*[:：]\\s*\\S')
_rx119 = _re_hoist.compile('\\([^()]*\\)|\\d\\s*[:：]\\s*\\d')
_rx120 = _re_hoist.compile('^\\s*\\([^()]{1,10}\\)\\s*\\S')
_rx121 = _re_hoist.compile('(는|은|을|를|와|과|에|의|도|며|고)\\s*,?\\s*$')
_rx122 = _re_hoist.compile('^\\s*[\\[【]\\s*[^\\[\\]【】\\d\\s][^\\[\\]【】\\d]{0,9}?\\s*\\d{1,2}\\s*[\\]】]\\s*[^\\s\\[\\]].{3,90}$')
_rx123 = _re_hoist.compile('[\\]】]\\s*.*?[가-힣A-Za-z0-9)][^하되있없같\\s는은][은는]\\s+\\S+\\s+\\S')
_rx124 = _re_hoist.compile('^\\s*[\\[【]\\s*(?:그림|사진|표|도|붙\\s*임|별\\s*첨|참\\s*고|관련|주|Fig|Table|\\^)')
_rx125 = _re_hoist.compile('\\([^()]*\\)')
_rx126 = _re_hoist.compile('^[^:：]{1,40}[:：]$')
_rx127 = _re_hoist.compile('^\\s*\\([^()]{1,10}\\)\\s*\\S|\\S\\s*[:：]\\s*\\S')
_rx128 = _re_hoist.compile('[(\\[<（【〈]')
_rx129 = _re_hoist.compile('\\s\\d{1,3}$')
_rx130 = _re_hoist.compile('제\\s*목\\s*:')
_rx131 = _re_hoist.compile('\\W')
_rx132 = _re_hoist.compile('^\\s*[\\[<【〈(]\\s*(붙\\s*임|별\\s*첨|별\\s*지|첨\\s*부|참\\s*고)\\s*\\d*\\s*[\\]>】〉)]\\s*(\\S.*)$')
_rx133 = _re_hoist.compile('[\\s\\[\\]<>()「」【】〈〉\\d.]+')
_rx134 = _re_hoist.compile('^\\s*(\\d+)\\s*\\.\\s*\\S')
_rx135 = _re_hoist.compile('^\\s*[<\\[(]?\\s*(붙\\s*임|별\\s*첨|참\\s*고)\\s*[>\\])]?\\s*(\\d+)\\s*\\.\\s*\\S')
_rx136 = _re_hoist.compile('(?i)^[\\s#\\-*]*(?:목\\s*차|차\\s*례|contents|table of contents)\\s*$')
_rx137 = _re_hoist.compile('\\S.*?(?:[\\s.·…\\-]{1,}|\\t)\\d{1,4}\\s*$')
_rx138 = _re_hoist.compile('^\\s*[\\-–·ㆍ∙•*]\\s')
_rx139 = _re_hoist.compile('^\\s*([0-9]+[.)]|[가-힣][.)]|[①-⑳➊-➓❶-❿])')
_rx140 = _re_hoist.compile('[0-9:：()（）→~,，]|[가-힣]{2,}(은|는|을|를|이|가)(\\s|$)|[가-힣]{2,}(하는|되는|있는)')
_rx141 = _re_hoist.compile('^\\s*(\\d{1,3})\\.\\s*\\S')
_rx142 = _re_hoist.compile('^\\s*(\\d{1,2})\\s?[-\\u2013]\\s+(?=\\S)')
_rx143 = _re_hoist.compile('^\\s*(\\d{1,2})\\.\\s+(?=\\S)(?!\\d{1,2}\\.)')
_rx144 = _re_hoist.compile('^\\s*(\\d{1,2})\\)\\s*(?=\\S)')
_rx145 = _re_hoist.compile('^\\s*\\((\\d{1,2})\\)\\s*(?=\\S)')
_rx146 = _re_hoist.compile('^(\\s*\\d{1,2})\\s?[-\\u2013]\\s+')
_rx147 = _re_hoist.compile('^\\s*(\\(?[0-9a-zA-Z]{1,3}[.)]|[-\\u2022\\u25cb\\u25a1\\u2610])\\s')
_rx148 = _re_hoist.compile('^\\s*(?:\\d{1,2}(?:\\.\\d{1,2})*[a-z]?|[A-Z])[.):]?\\s+\\S')
_rx149 = _re_hoist.compile('\\s*(\\S+)')
_rx150 = _re_hoist.compile('\\d')
_rx151 = _re_hoist.compile('^(yours\\s+(sincerely|faithfully|truly)|(with\\s+)?(best|kind|warm|many)\\s+(wishes|regards|thanks)|regards|sincerely|cordially)\\s*[,.!]?\\s*$', 2)
_rx152 = _re_hoist.compile('^(dear|to whom it may concern)\\b', 2)
_rx153 = _re_hoist.compile('^(subject|re|ref)\\s*[:.]', 2)
_rx154 = _re_hoist.compile('^\\s*[➊-➓❶-❿①-⑳]')
_rx155 = _re_hoist.compile('[가-힣]{2,}(을|를|은)\\s+\\S|[가-힣]{2,}[^하되있없같]는\\s+\\S|[가-힣]{2,}(이|가)\\s+[가-힣]|수록|[으하]면\\s|지만|[으하]며\\s|[,，]')
_rx156 = _re_hoist.compile('^(따라서|또한|그러나|그리고|한편|이에|아울러|특히|다만)[,，\\s]')
_rx157 = _re_hoist.compile('[가-힣]{2,}(은|는)$')
_rx158 = _re_hoist.compile('[가-힣A-Za-z0-9)][^하되있없같\\s는은][은는]\\s+\\S')
_rx159 = _re_hoist.compile('\\s*[(（]')
_rx160 = _re_hoist.compile('\\s*[(（][^()（）]{0,40}[)）]')
_rx161 = _re_hoist.compile('heading|headline|제목|개요', 2)
_rx162 = _re_hoist.compile('^(<[^<>]{2,}>|＜[^＜＞]{2,}＞|〈[^〈〉]{2,}〉|【[^【】]{2,}】|\\[[^\\[\\]]{2,}\\]|[□■❑❏◆◇▣]\\s*\\S.*)$')
_rx163 = _re_hoist.compile('#?([0-9a-fA-F]{6})')
_rx164 = _re_hoist.compile('[\\W\\d_]+')
_rx165 = _re_hoist.compile('^\\W*(?:\\d{0,4}\\s*년\\s*\\d{0,2}\\s*월\\s*\\d{0,2}\\s*일?|\\d{4}\\s*[.\\-/]\\s*\\d{1,2}\\s*[.\\-/]\\s*\\d{1,2}\\s*\\.?)\\W*$')
_rx166 = _re_hoist.compile('[A-Za-z가-힣\\u4e00-\\u9fff]')
_rx167 = _re_hoist.compile('\\(?[0-9]{1,2}[.)]|[IVXⅠ-Ⅻ]+\\.')
_rx168 = _re_hoist.compile('목\\s*차|차\\s*례|contents', 2)
_rx169 = _re_hoist.compile('https?://|www\\.|[:：]\\s*\\S')
_rx170 = _re_hoist.compile('[:：]$')
_rx171 = _re_hoist.compile('목\\s*차|차\\s*례|contents|[0-9]', 2)
_rx172 = _re_hoist.compile('[가-힣]')
_rx173 = _re_hoist.compile('자료$|press\\s*release|news\\s*release', 2)
_rx174 = _re_hoist.compile('\\s*(?:[\\[『【<＜]|\\d+(?:[-.]\\d+)*[.)\\-]?\\s*[①-⑳가-힣\\ue000-\\uf8ff\\U000f0000-\\U000ffffd]?[.)]?\\s)')
_rx175 = _re_hoist.compile('\\s*\\d+(?:-\\d+)*-?[①-⑳\\ue000-\\uf8ff\\U000f0000-\\U000ffffd]')
_rx176 = _re_hoist.compile('\\s*(table|tab\\.|표)\\s*\\d', 2)
_rx177 = _re_hoist.compile('^\\s*(제\\s*\\d+\\s*(조|장|절|관)(\\s*의\\s*\\d+)?|[ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ]+\\.?|\\d{1,2}\\.|[가나다라마바사]\\.)\\s*$')
_rx178 = _re_hoist.compile('\\t+')
_rx179 = _re_hoist.compile('<[a-z]+>')
_rx180 = _re_hoist.compile('(?i)(?:\\btel\\b|\\bfax\\b|e-?mail|@|www\\.|https?:|copyright|\\u00a9|전화|팩스|주소|\\d{2,4}-\\d{3,4}-\\d{4}|-(?:ro|gil|si|gu|dong|do)\\b|[로길]\\s*\\d+|\\bpage\\b|쪽)')
_rx181 = _re_hoist.compile('[\\W\\d_]*')
_rx182 = _re_hoist.compile('^\\d{1,3}[.)]\\s')
_rx183 = _re_hoist.compile('[:;,]\\s*$')
_rx184 = _re_hoist.compile('^\\s*[\\(\\[]?\\s*[\\w.]{1,8}[\\)\\].:]?\\s+[a-z\\u00e0-\\u024f]')
_rx185 = _re_hoist.compile('^\\(?(\\d{1,3})[.)]?$')
_rx186 = _re_hoist.compile('^[a-z\\u00e0-\\u024f]')
_rx187 = _re_hoist.compile('[.…·_\\-–]{4,}\\s*\\d{0,4}\\s*$')
_rx188 = _re_hoist.compile('[.。:;,]\\s*$')
_rx189 = _re_hoist.compile('(다|니다|세요)\\s*[?]?\\s*$')
_rx190 = _re_hoist.compile('[;；,，]\\s*(?:and|or)?\\s*$')
_rx191 = _re_hoist.compile('(?i)^\\s*(heading|제목|표제)\\s*\\d\\s*$')
_rx192 = _re_hoist.compile('[-–:：]\\s*$')
_rx193 = _re_hoist.compile('[?\\uff1f\\u061f]\\s*$')
_rx194 = _re_hoist.compile('[.!?:;。？！…)\\]\\"”’]\\s*$')
_rx195 = _re_hoist.compile('^\\(?\\w{1,3}[.)]$')
_rx196 = _re_hoist.compile('\\s*\\d{1,4}\\s*')
_rx197 = _re_hoist.compile('\\s\\d{1,3}\\s*$')
_rx198 = _re_hoist.compile('[\\d\\s.,\\-–/()%:~+*$€£₩원]+')
_rx199 = _re_hoist.compile('^[^\\W\\d_]{3,9}\\s+[^\\W\\d_]{1,2}\\s*[:：]\\s*\\S')
_rx200 = _re_hoist.compile('(하고|하며|하여|감안하여),\\s*$')
_rx201 = _re_hoist.compile('^\\s*[\\[(<〈]?\\s*(그림|사진|도표|표|Figure|Fig\\.|Table|Photo)\\s*[\\]\\)>〉\\d.:]', 2)
_rx202 = _re_hoist.compile('[\\ue000-\\uf8ff\\U000f0000-\\U000ffffd]')
_rx203 = _re_hoist.compile('\\d+\\.\\s')
_rx204 = _re_hoist.compile('^\\s*[<\\[(【〈]\\s*(붙\\s*임|첨\\s*부|별\\s*첨|별\\s*지)\\s*\\d+\\s*[>\\])】〉]')
_rx205 = _re_hoist.compile('^\\s*(19|20)\\d\\d\\s*\\.')
_rx206 = _re_hoist.compile('\\d\\s*:\\s*\\d\\d\\s*$')
_rx207 = _re_hoist.compile('(?i)^\\s*(table of contents|contents|목\\s*차|차\\s*례)\\s*:?\\s*$')
_rx208 = _re_hoist.compile('^\\s*\\(?([a-z]|[ivx]{1,4})[.)]\\s')
_rx209 = _re_hoist.compile('https?://|www\\.|끝|(조간|석간).*\\d|\\d.*(조간|석간)')
_rx210 = _re_hoist.compile('[가-힣A-Za-z]')
_rx211 = _re_hoist.compile('[\\d\\s.,]+')
_rx212 = _re_hoist.compile('\\s*\\([^()]{1,10}\\)\\s*')
_rx213 = _re_hoist.compile('^\\W{0,3}\\s*\\([^()]{1,10}\\)\\s*\\S')
_rx214 = _re_hoist.compile('[:：]')
_rx215 = _re_hoist.compile('^\\(?(\\d{1,2}(?:\\.\\d{1,2})*)([a-z]?)([.):]?)\\s+\\S')
_rx216 = _re_hoist.compile('\\d+')
_rx217 = _re_hoist.compile('\\S+')
_rx218 = _re_hoist.compile('')
_rx219 = _re_hoist.compile('^\\(?([0-9]+(\\.[0-9]+)*[a-z]?|[a-zA-Z]|[ivxIVX]+)[.)]?\\s')
_rx220 = _re_hoist.compile('^\\S+\\s+[0-9]+[a-z]?[.)]?\\s')
_rx221 = _re_hoist.compile('(?i)please\\s+\\w+')
_rx222 = _re_hoist.compile('[\\u1100-\\u11ff\\u3040-\\u9fff\\uac00-\\ud7af]')
_rx223 = _re_hoist.compile('^\\(?([0-9]+(\\.[0-9]+)*[a-z]?|[a-zA-Z]|[ivxIVX]+)[.)]?\\s|^\\S+\\s+[0-9]+[a-z]?[.)]?(\\s|$)')
_rx224 = _re_hoist.compile('^(.*\\S)(?:\\s+|\\.{2,}\\s*|\\t)(\\d{1,4})\\s*$')
_rx225 = _re_hoist.compile('^\\s*[\\u2460-\\u2473\\u2776-\\u2793\\u24eb-\\u24f4\\U000f02b1-\\U000f02c4]')
_rx226 = _re_hoist.compile('^\\s*[<＜〈【\\[《≪]')
_rx227 = _re_hoist.compile('\\s*[*\\u203b]')
_rx228 = _re_hoist.compile('^\\s*(?:key\\s*-?\\s*words?|index terms|keywords? plus|abstract|summary|keyword|키워드|주제어|핵심어|핵심 용어|색인어|초록|요약|Schlüsselwörter|mots[- ]clés|palabras clave)\\s*[:：]\\s*\\S', 2)
_rx229 = _re_hoist.compile('=.*\\(\\s*\\d+(?:\\.\\d+)?\\s*\\)\\s*$')
_rx230 = _re_hoist.compile('^\\s*(?:(?:edited|translated|written|illustrated|compiled|narrated|foreword|photographs?|text|words|music)\\s+by|by|von|par|door|di|por|(?:지은이|저자|글|그림|옮긴이|엮은이|엮음|옮김|편저|지음)(?=[\\s:：]))\\s*[:：]?\\s*\\S', 2)
_rx231 = _re_hoist.compile('^\\s*\\(\\s*(?:[a-z]|[ivx]{1,4}|\\d{1,3})\\s*\\)\\s*[a-z]')
_rx232 = _re_hoist.compile('(?:[:;]|[;,]\\s*(?:and|or))\\s*$')
_rx233 = _re_hoist.compile('[.!?。]\\s*$')
_rx234 = _re_hoist.compile('(?:(?:귀하|귀중|님께)\\s*$)|(?:^\\s*[\\[<(【〈]?\\s*붙\\s*임\\s*(?:\\d+\\s*)?[.:：)]\\s*\\S)|(?:^\\s*(?:으로서?|에서|에게|및|으로부터|까지|부터|라고|이라고)\\s+\\S)')
_rx235 = _re_hoist.compile('^\\s*\\*(?!\\*)\\s*\\S')
_rx236 = _re_hoist.compile('^\\s*[\\u2013\\u2014]\\s*\\S')
_rx237 = _re_hoist.compile('[.!?。”’)\\]]\\s*$')
_rx238 = _re_hoist.compile('^\\s*[\\u3010<\\u226a\\[\\u300a\\u3008]')
_rx239 = _re_hoist.compile('^\\s*□\\s')
_rx240 = _re_hoist.compile('\\s[-–]\\s|[.!?]\\s+\\S')
_rx241 = _re_hoist.compile('^\\d{1,2}\\s+[^\\W\\d_]+\\s*[.,;:]')
_rx242 = _re_hoist.compile('^\\s*[\\u0621-\\u064a\\u066e-\\u06d3]{1,3}\\s?[.)]\\s*\\S')
_rx243 = _re_hoist.compile('[a-z][a-z]')
_rx244 = _re_hoist.compile('(?:https?://|www\\.)')
_rx245 = _re_hoist.compile('[A-Za-z,]$')
_rx246 = _re_hoist.compile('\\s*([\ue000-\uf8ff\\U000f0000-\\U000ffffd])\\1{4,}\\s*')
_rx247 = _re_hoist.compile('\ufff9([*†‡§]{1,3})\ufffb')
_rx248 = _re_hoist.compile('\ufff9(\\d{1,3})(?:\ufffa([^\ufffb]*))?\ufffb')
_rx249 = _re_hoist.compile('(?<=\\S)\ufff9(\\d{1,3})(?:\ufffa([^\ufffb]*))?\ufffb')

SENT_END = _rx1
NOMINAL_END = _rx2
NOMINAL_STMT = _rx3
ANGLE_T_RE = _rx4
BRACKET_RE = _rx5
NUM_PATTERNS = [
    ("pyeon", _rx6),
    ("jang", _rx7),
    ("jeol", _rx8),
    ("gwan", _rx9),
    ("jo", _rx10),
    ("roman", _rx11),
    ("dec2", _rx12),
    ("dec3", _rx13),
    ("dec", _rx14),
    ("han", _rx15),
    ("paren", _rx16),
    ("hanparen", _rx17),
    ("circ", _rx18),
    ("circd", _rx19),
]
BULLET_RE = _rx20
GLYPHBU = "\u25b3\uffed\u22c4\u25fe"
GLYPHBU_RE = re.compile(r"^\s*([" + GLYPHBU + r"])\s*")
ENUM_RE = _rx21
HWP_AMEND_RE = _rx22
HWP_CAPNUM_RE = _rx23
ANGLE_CAP_RE = _rx24
_FAQ = [False]
BARENUM_RE = _rx25
ANGLE_ASCII_RE = _rx26
_FMT = [None]
_RFMT = []
_PPT_OFF = ("ragfig", "ragchart", "ragcompact", "ragkeepkind", "pptmempty", "pptmlead", "mathparen", "mathnotitle", "capnotitle")
SLIDE_FMTS = ("pptx", "ppt", "odp")
HCONV_FMT_OFF = {"ppt": _PPT_OFF + ("repfig",), "pptx": _PPT_OFF, "hwp": ("lookkin",), "hwpx": ("lookkin",)}
DASHSUB_RE = _rx27
NOTE_RE = _rx28
_CAP_WIDE = re.compile(_rx29.pattern.replace('(\uadf8\ub9bc|', '(\uadf8\ub9bc|[\u8868\u56fe\u5716\u56f3]|', 1).replace('[<〈\\[(]?', '[<〈\\[(【《「]?', 1).replace('[\\d\\-.]+', '(?:[A-Z](?=\\d))?[\\d\\-.]+', 1), _rx29.flags)


class _Caption(object):
    pattern, flags = _rx29.pattern, _rx29.flags

    def match(self, t):
        return (_CAP_WIDE if hconv(None, "capforms") else _rx29).match(t)


CAPTION_RE = _Caption()


HNUM_FAMS = ("dec", "han", "roman", "circd", "jang", "jeol")

HCONV = {"titledeep": True,
         "numpeers": True,
         "decltitover": True,
         "looklevels": True,
         "hfpage": True,
         "lookword": True,
         "mastown": True,
         "overseries": True,
         "annexlevel": True,
         "smallstart": True,
         "lookhead": True,
         "titlefar": True,
         "midtitle": True,
         "boxcopies": True,
         "drawlabel": True,
         "itemnest": True,
         "gapnum": True,
         "sibhead": True,
         "lpchain": True,
         "twoparts": True,
         "titleblock": True,
         "declshow": False,
         "declvote": False,
         "titletoc": True,
         "hiderow": True,
         "ruledlist": True,
         "titlepair": True,
         "titlerun": False,
         "formbox": False,
         "undrawn": True,
         "lookcaps": True,
         "hrepeatsub": True,
         "brungap": True,
         "brunface": True,
         "coverlines": True,
         "peervote": True,
         "declpeer": True,
         "decltop": True,
         "odtfirstline": True,
         "odtinherit": True,
         "odtturn": True,
         "odtlongline": True,
         "odtfirstnum": True,
         "looklevrtf": True,
         "looklevword": False,
         "plusnum": True,
         "tablegap": True,
         "numrow": True,
         "mastlarge": True,
         "fldbutton": True,
         "decltitle": True,
         "titleell": True,
         "tabshort": True,
         "tabenum": True,
         "farline": True,
        "rtfignor": True,
        "odtrunfont": True,
        "odtstyname": True,
        "odtstart": True,
        "odtoutl2": True,
        "odtnofmt": True,
        "listtitle": True,
        "uncuednum": True,
        "uncuedstand": True,
        "remarkline": True,
        "lookkin": True,
        "wordseries": True,
        "wordlabel": True,
        "amountline": True,
         "asidehead": True,
         "anglekind": True,
         "dashframe": True,
         "dashwrap": True,
         "dashitem": False,
         "odtlooks": True,
         "odtlooksty": True,
         "writerfam": True,
         "slidedash": True,
         "boxtitles": True,
         "valuehead": False,
         "cardcols": True,
         "leadbullet": True,
         "arrowlabel": True,
         "lonesize": True,
         "slotsame": True,
         "titlefirst": True,
         "odpxy": True,
         "footfew": True,
         "odprepkeep": True,
         "slidekeep": True,
         "slidegrid2": True,
         "chartmulti": True,
         "odfchartfmt": True,
         "ppttabflag": True,
         "odpchart": True,
         "odpcharttl": False,
         "odpnumrun": True,
         "odpgridkeep": True,
         "pptxxy": True,
         "mathtex": True,
         "onerowtext": True,
         "mainsib": True,
         "crumbcard": True,
         "dtplain": True,
         "attinline": True,
         "attnoname": True,
         "attsrc": True,
         "hlinkonly": True,
         "odpimpl": True,
         "odpdeck": True,
         "odpsolo": True,
         "odplabels": True,
         "odpcards": True,
         "odpnofmt": True,
         "odpsizeunit": True,
         "odpxmlorder": True,
         "odpnocaps": False,
         "odpoutplain": True,
         "tocnest": True,
         "mdpass": True,
         "mdpassmulti": False,
         "mdpasshtml": True,
         "mdpasstitle": True,
         "mdheadnum": True,
         "mdheadhtml": True,
         "mdheadmore": True,
         "mdheadnote": True,
         "mdheadtight": True,
         "lightmark": True,
         "mddrawn": True,
         "mdheadbold": True,
         "emlbrlist": True,
         "epubpb": True,
         "epubplainsz": False,
         "epubnotes": False,
         "epubth1row": True,
         "epubcolonh": False,
         "epubtabsplit": True,
         "epubrow2prose": False,
         "epubnum1": True,
         "epub1colth": True,
         "figlegacyid": True,
         "figvlm": True,
         "figstd": True,
         "mdfigstd": True,
         "pagehf": True,
         "metastd": True,
         "odttmgap": True,
         "odtshapep": True,
         "odtlistclu": True,
         "odtttlast": True,
         "odttbold": False,
         "hwxsliv0": True,
         "hwxfullrow": True,  "hwxfwband": True, "hwxfwtitle": False, "hwxfwcat": True,
         "hwxtailfw": True,
         "hwxkeepecol": True,
         "hwxdate": True,
         "hwxdash": True,
         "fieldrow": True,
         "fieldrowgrid": True,
         "hwxrow1keep": True,
         "hwxformrow": True,
         "hwxsplitedge": True,
         "hwxrowtext": False,
         "odtcut": True,
         "hwpxsrcrow": True,
         "hwpxnoform": True, "hwpxautocap": True,
         "hwpxsrcgrid": True,
         "dldotlist": True,
         "dlkidflat": True, "dllstparent": True, "dltypparent": True, "dldotparent": True,
         "docxtoclist": True,
         "pdfhsplit": True,
         "pdfboxcol": True,
         "pdfaxislabel": True,
         "pdflabelindent": True,
         "pdflabelbody": True,
         "pdfladderlow": True,
         "pdfboxhead": True,
         "pdfletterinit": True,
         "pdfdeepind": True,
         "pdfladderpara": True,
         "pdfladdercarry": True,
         "pdfnoteflat": True,
         "pdflabelform": True,
         "pdflabelcluster": True,
         "pdfcapsub": False,
         "pdfdropguard": True,
         "pdfroman": True,
         "pdflistwrap": True,
         "pdffigtext": True,
         "sheetnumname": True,
         "hwkeepgrid": True,
         "xlsrowspan": True,
         "sheetside": True,
         "namedtitlepptx": False,
         "hwkeeptail": True,
         "hwfullrowblk": True,
         "hwxheadfoot": True,
         "hwp3p": True,
         "hwunwrapnest": True,
         "hwonepagehf": True,
         "hwfloatsort": True,
         "hwfwlongnum": True,
         "hwfullrow": True,
         "pdfsmallbold": False,
         "pdfvalueline": True,
         "pdfleadbold": False,
         "pdfitlevel": True,
         "pdfitlabel": True,
         "pdfgongmun": True,
         "pdfinvtitle": True,
         "htmlfilebtn": True,
         "xlscaption": True,
         "sheetnumrun": True,
         "xlsxcaption": True,
         "pdftitleright": True,
         "pdflonehead": False,
         "htmlir": True,
         "htmlmail0": True,
         "htmlmobdup": True,
         "htmlth1row": True,
         "htmlrootexpnt": True,
         "htmlrootexp": True,
         "odtnoauth": True,
         "odtauthonlyk": True,
         "odtnodot": True,
         "odtescsharp": True,
         "odtsep": True,
         "odtpgtab": False,
         "capnotitle": True,
         "tbllabel": False,
         "odpmempty": True,
         "odpmlead": False,
         "pptmempty": True,
         "pptmlead": True,
         "dxrowline": True,
         "linklabelplain": True,
         "pdfheadcont": True,
         "hwtinypichwp": False,
         "hwtinypic": True,
         "hwformnote": False,
         "pdfrunparent": True,
         "htmlsty": True,
         "rtfcompact": True,
         "sheethead": False,
         "relnobase": True,
         "odpcompact": True,
         "odpfig": True,
         "odprep": True,
         "namedtitle": True,
         "repfig": True,
         "hwlaytbl": True,
         "hwunwrap": True,
         "docxscaps": True,
         "anchorabove": True,
         "dochfend": True,
         "dochf": True,
         "mailtoplain": False,
         "pdfcontpage": True,
         "pdfcontweak": True,
         "pdfcontmerge": False,
         "pdfwraprow": True,
         "pdfcompact": False,
         "pdfvarytitle": True,
         "pdfchromebody": True,
         "pdfleafrun": False,
         "tabgap": True,
         "declall": True,
         "guessnot": True,
         "gridcut": False,
         "listcode": True,
         "tocline": True,
         "nnseries": True,
         "capforms": True,
         "serieshead": True,
         "lbexpl2": True,
         "declkeeprow": True,
         "tabcard": True,
         "tabcontpb": True,
         "hfixpeerw": True,
         "boxrepeat": True,
         "numrolelist": True,
         "piclayout": True,
         "mastsib": True,
         "hwonepagelay": True,
         "wordampbare": True,
         "hwampbare": True,
         "hwpmempty": True,
         "hwpmlead": True,
         "pdflistglyph": False,
         "pdflistglyph2": True,
         "pdflistjamo": True,
         "pdflisthan": True,
         "hwfig": True,
         "mdcompact": True,
         "fmtzero": True,
         "sheetnote2": True,
         "fmtgenfit": False,
         "xlscompact": False,
         "csvcompact": True,
         "hwcompact": True,
         "pdfstrayspace": True,
         "pdfsmallcaps": True,
         "pdfmarkgap": True,
         "pdfscriptface": True,
         "ragfig": True,
         "ragkeepkind": True,
         "ragchart": True,
         "ragcompact": True,
         "ragnofig": False, "ragkeepalt": False, "ragchartnodata": False, "ragnochart": False,
         "pdfcontrow": True,
         "pdficonfig": True,
         "pdftitlerun": True,
         "pdfparts": True,
         "docxfloat": True,
         "hwpleafrun": True,
         "mailcomment": True,
         "ltmailat": True,
         "rtfmarginnum": True,
         "rtfpagechrome": True,
         "rtfasciirule": True,
         "rtflinkbare": True,
         "mathparen": True,
         "mathnotitle": True,
         "mathfn": True,
         "pdfcards": True,
         "pdfrepair": True,
         "linkmerge": True,
         "keeprel": True,
         "fmtsect": True,
         "odttailrows": False,
         "odtbodyns": True,
         "clauselist": True,
         "pdfclause": True,
         "rtffigrow": True,
         "rtfcellpict": True,
         "mailsplit": True,
         "sheetgeneric": False,
         "pdfunit": True,
         "pdfsecrun": True,
         "pdfclauseitem": True,
         "pdfsubhead": True,
         "pdfladder": True,
         "pdftocmulti": True,
         "pdfunifloor": True,
         "noticetitle": True,
         "labelpara2": True,
         "odsvalue": True,
         "odsdefsheet": True,
         "odssparsepair": False,
         "odsairy2": False,
         "odsrulebox": False,
         "xlsxrulebox": False,
         "odsbox": True,
         "oleview": True,
         "sheetbox": True,
         "dxtail": True,
         "dxemptycol": False,
         "odthkeep": True,
         "odtprecmid": True,
         "odtprec": True,
         "odtprecstyle": True,
         "odtprecnum": True,
         "odttitlex": True,
         "odtauthonly2": True,
         "odtauthonly3": True,
         "dxauth": True,
         "dxauthkeep": True,
         "dxauthonly": False,
         "dxtitle": True,
         "dxlabel": True,
         "dxpeers": True,
         "dxrecall": True,
         "dxchrome": True,
         "dxfield": True,
         "dxplc": True,
         "lbexpl": True,
         "lsdepth": True,
         "rtfbased": True,
         "decl": True,
         "declcover": True,
         "decllit": True,
         "dxcompact": True,
         "dxauthtitle": False,
         "hwpcapnum": True,
         "hwpamend": True,
         "attmark": True,
         "dotfield": True,
         "hwpsub2": True,
         "hwpfront2": True,
         "hwpart": True,
         "hwponetitle": True,
         "hwpsig": True,
         "hwpfam": True,
         "hwpprecover": True,
         "hwpchain": True,
         "hwpbulbig": True,
         "hwpmastsz": True,
         "hwpclosers": True,
         "odtauthonly": True,
         "odtauthkeep": True,
         "odtauthtitle": False,
         "odtauth": True,
         "r158Btoc": True,
         "r156Asib": True,
         "r156Abrk": True,
         "r156Afld": False,
         "r156Alab": False,
         "r156Asent": False,
         "r156Aone": False,
         "r156Aprot": False,
         "r156Adep": False,
         "r156Aseq": False,
         "r151Bcompact": True,
         "r151Acap2": False,
         "r151Akid": True,
         "r151Acap": False,
         "r151Asum": True,
         "mastlbl25": True,
         "tl1": True,
         "hwpslv26": True,
         "hwpslv26n": True,
         "r153Bfigcap": True,
         "r153Bnosq": False,
         "leadfigord": True,
         "hwplogolbl": True,
         "pgcut25": True,
         "tabedge25": True,
         "tabedge25e": True,
         "explface25": True,
         "keepgrid25": False,
         "r155Ademo2": True,
         "r153Ademo": True,
         "xfsty": True,
         "lnsplitx": True,
         "bfaceh": False,
         "lblrun": True,
         "mastxs": True,
         "sliver24o": False,
         "sliver24": True,
         "tabsep24": True,
         "tabhdr24": False,
         "explface": True,
         "pleasep": True,
         "brkph": True,
         "r152Anumpeer": True,
         "r152Atsodt": False,
         "sibx": True,
         "nnpeer": True,
         "fillnot": True,
         "glyphtop": True,
         "toptitle": True,
         "titlepar": False,
         "sumdash": True,
         "titlesent": True,
         "fieldlbl": True,
         "brunlbl": False,
         "lbtable": False,
         "hintro0": True,
         "hwpembargo": True,
         "hwptitletab": True,
         "gridvis": True,
         "hwpmast2": True,
         "hwpmastlbl": True,
         "hwptsplit": True,
         "hwptitlecell": True,
         "mastlbl": True,
         "leadsent": True,
         "titlebold": False,
         "colontitle": True,
         "degband": True,
         "odtuntitle2": True,
         "odtbuiltin": True,
         "odtuntitle": True,
         "oneoff": True,
         "tlbig2": True,
         "tlbig": False,
         "lnsplit": True,
         "bandroman": True,
         "numrole2": True,
         "sumbox": True,
         "colonlead2": True,
         "colonlead": True,
         "covtitle": True,
         "numlead": False,
         "numrole": False,
         "defbold": True,
         "onetitle": True,
         "tsface3": False,
         "parpeer": True,
         "tsface2": False,
         "tocitem": True,
         "orgmast": True,
         "title2p": True,
          "floatbelow": True,
         "spacerow": True,
         "csvnoterows": True,
         "csvtitlerows": False,
         "xlsonecell": True,
         "xlstitlerun": False,
         "odstitlerow": True,
         "sheettitle": True,
         "notelabel": True,
         "sheetnotes": True,
         "blanksheet": True,
         "sheettextbox": True,
         "sheetsparse": True,
         "sheetwide2xls": True,
         "sheetwide2": True,
         "sheetwide": True,
         "odsshapetext": True,
         "sheetcalc": True,
         "sheetpy": True,
         "sheetline": True,
         "sheetonecell": True,
         "sheetrowspan": True,
         "sheetnoterow": True,
         "sheettitlerow": True,
         "odscellbreak": True,
         "odssheetname": True,
         "odscaption": True,
         "hftab": True,
         "postable": True,
         "charttlocr": True,
         "hwpxchart": True,
         "countnum": True,
         "repfigread": True,
         "docxpics": True,
         "rtfshprslt": True,
         "hwtinyread": True,
         "drawhide": True,
         "drawlabels": True,
         "context_marks": True,
         "sheetorder": True,
         "sheetstrip": False,
         "sheetspacer": True,
         "sheetsplit": True,
         "encsjis": True,
         "enccompare": True,
         "csvsheet": True,
         "csvhead": True,
         "csvdialect": True,
         "csvpagemark": True,
         "csvfilename": True,
         "sheetissuer": True,
         "sheetsingle": True,
         "sheetorgline": True,
         "sheetmarklong": True,
         "sheetblock": True,
         "sheetcont": True,
         "sheetsection": True,
         "sheetth": True,
         "sheetthrows": False,
         "sheetraise": True,
         "sheetintro": True,
         "sheetgroups": True,
         "sheetshow": True,
         "sheettidy": True,
         "sheetfmt2": True,
         "sheetstack": False,
         "sheetghost": True,
         "sheetunit": True,
         "sheetairy": True,
         "olethin": True,
         "tblover2": True,
         "tstyle25": True,
         "bigplo25": True,
         "subpara": True,
         "olevalid": True,
         "olechart": True,
         "olegrid": True,
         "attdiv": True,
         "clicon": True,
         "clrow": False, "clcol": False,
         "optnest": True,
         "rtfnumface": True,
         "headfrag": True,
        "attkv2": True,
        "bandsib": True,
        "bandhead": True,
        "tabtitle0": True,
         "tabpart": True,
         "bandlum": True,
         "pleasepara": False,
         "odtlisth": True,
         "tabtitlepos": True,
         "tabdark": True,
         "rtfshade": True,
         "hidshape": True,
         "tblbul": True,
         "numseqdgm": True,
         "mastband": True,
         "tabcont": True,
         "starnote": True,
         "labelpara": True,
         "odtcols": True,
         "odtmixbold": True,
         "odtbrk0": False,
         "odtalpha": True,
         "odtmaster": False,
         "hstylekeep": True,
         "tabboldband": True,
         "tabshade": True,
         "stepnum": True,
         "odtsamesib": True,
         "odtparen": True,
         "odtfirst": True,
         "robust97": True,
         "enclcirc": True,
         "brkhead": True,
         "brkcirc3": True,
         "enclbul3": True,
         "enclbul2": False,
         "brktab1": False,
         "brktab": True,
         "enclbul": False,
         "robust94": True,
         "tblay": True,
         "ptopstack": True,
         "ptopcont": True,
         "ptopdepth": False,
         "arrownest": False,
         "leadnest": True,
         "alphanest": True,
         "tabbox0": True,
         "robust91": True,
         "fhdr": True,
         "odtnoh1up": True,
         "clgrp": True,
         "cltbl": True,
         "ampbare": True,
         "ltlit": True,
         "tjoin2": True,
         "twintitle": True,
         "dgmbul": True,
         "dgmlead": False,
         "numface": True,
         "lblface": True,
         "tgodt": True,
         "odtlongh": True,
         "odtrunhdr": True,
         "chartfmt": True,
         "charttl": True,
         "repband2": True,
        "repband": True,
         "odtnoh1first": True,
         "angletag": True,
         "robust86": True,
         "puacirc": True,
         "hncsym": True,
         "hlit": True,
         "dtsib": True,
         "numfaceul": True,
         "nnbreak": True,
         "gapbold": True,
         "sssub": True,
         "bandbb": True,
         "dotitem": True,
         "metachrome": True,
         "hfixpeer": True,
         "linksp": True,
         "navfile": True,
         "mainwide": True,
         "robust84": True,
         "longtitle": True,
         "frontol": True,
         "szsib": False,
         "odtnoh1one": True,
         "odtnoh1sec": True,
         "odttitlebox": True,
         "odtnoh1": True,
         "notenest": True,
         "circrestart": True,
         "odtoutl": True,
         "pptxnestnote": True,
         "pptnestind": True,
         "nestpar": True,
         "pptxnestind": True,
         "pptxleadtab": True,
         "pptleadtab": True,
         "pptnestnote": False,
         "pptlead2": True,
         "pptlead": True,
         "pptstarsp": True,
         "pptxstarsp": True,
         "pptxlead2": True,
         "pptxlead": True,
         "pptxrank": True,
         "ulsub": False,
         "hwpxul": False,
         "ladderflat": True,
         "lstparent": True,
         "typparent": True,
         "typparent2": True,
         "lstkidflat": True,
         "dotparent": True,
         "ladderdepth": True,
         "fmtretry": True,
         "txtsniff": True,
         "encfix": True,
         "enccp1252": False,
         "zipsalv2": True,
         "zipname": True,
         "rankseed": False,
         "runtoprank": True,
         "hwclose": True,
         "bheadsent": True,
         "hmergecirc": True,
         "tabnote": True,
         "hmergeenum": False,
         "hwpgrp": True,
         "rtfstar": True,
         "fmtesc": True,
         "footlow": False,
         "htmlauth": True,
         "htmlimpl": True,
         "epubauth": True,
         "epubpre": True,
         "epubtoc": True,
         "epubimpl": True,
         "epubsect": True,
         "epubhang": True,
         "epubtoclink": True,
         "epubbare": True,
         "epubspan": True,
         "epubdt": True,
         "epubnote": True,
         "epubmetatitle": True,
         "epubbare2": True,
         "epublabel": True,
         "epubreflist": True,
         "epubtoc2": True,
         "epubcap": True,
         "bookpoint": True,
         "booknest": True,
         "booksection": True,
         "booktitle": True,
         "booknotes": True,
         "bookline": True,
         "bookbeside": True,
         "booktoccount": True,
         "bookbox": True,
         "bookheads": True,
         "bookopening": True,
         "booknotenear": True,
         "bookruby": True,
         "bookpagemark": True,
         "bookpicture": True,
         "bookname": True,
         "epubdash": True,
         "alink": True,
         "inlsp": True,
         "rtfnotepard": True,
         "mastjoin2": True,
         "mastjoin": True,
         "htmlbr": True,
         "attpage1": True,
         "tabpage0": False,
         "angchild": True,
         "circbox": True,
         "circseq": False,
         "bparen": False,
         "bpeer": True,
         "clausecirc": False,
         "numrun": True,
         "circsent2": True,
         "circsent": True,
         "circfam2": True,
         "circfam": True,
         "notebox": True,
         "brkcirc2": True,
         "tlhead": True,
         "brkcirc": True,
         "sumcirc": True,
         "sumnest": True,
         "circlast": True,
         "circrole": True,
         "angleh": True,
         "cellgap": True,
         "ownrows": True,
         "hwpmainlook": True,
         "sibtitle": True,
         "circown": True,
         "handled": True,
         "subtitles": True,
         "markrow1": True,
         "nextnumber": True,
         "runtype": True,
         "handlines": True,
         "itemrun": True,
         "sameclass": True,
         "samenumber": True,
         "glyphs": True,
         "notelook": True,
         "brksent": True,
         "hmergenum": True,
         "bandnote": True,
         "mastkeep": True,
         "listladder": True,
         "lastannex": True,
         "labelrow": True,
         "divrun": True,
         "bands": True,
         "numroleatt": True,
         "titlepic": True,
         "titlebox": True,
         "odtheavy": False,
         "heavyface": True,
         "markrank": True,
         "letterx": True,
         "letter": True,
         "grpstrip": True,
         "famgap2": True,
         "closing": True,
         "raised": True,
         "tabnames": True,
         "tabnames2": False,
         "hwpfront": True,
         "deeplevels": True,
         "samelook": True,
         "invismerge": True,
         "mastline": False,
         "invisspan": True,
         "bandmerge": True,
         "viscell": False,
         "tabheadseg": True,
         "rtfeqruby": True,
         "rtfchk": True,
         "circkid": True,
         "attkid": True,
         "hwpcapside": True,
         "kvparen": True,
         "attsib": True,
         "plainsolo": True,
         "rtfnum": True,
        "rtfauth": False,
        "rtfboldalign": True,
        "rtfslivervm": True,
        "rtfpagecut": True,
        "tocstyle": True,
        "toctabs": True,
        "drawtext": True,
        "addrline": True,
        "rtfface": True,
        "rtfulhead": True,
        "rtfhfbody": True,
        "rtfdemote": True,
        "rtflblval": True,
        "rtfsecdot": True,
        "rtfboldcolon": True,
        "rtfuskip": True,
        "rtfvmdup": True,
        "rtfbv": True,
        "rtftypedtab": True,
        "rtfshp": True,
        "rtfstyname2": True,
        "rtfpn": True,
        "rtfstylefs": True,
        "rtfbslnl": True,
         "coverorg": True,
         "arabenum": True,
         "mirrorhead": True,
         "captab": True, "leadcaps2": True,
         "leadtitle": True, "encl": True,
         "encl_bullet": True,
         "webamp": True,
         "epubsty": True,
         "iso2022": True,
         "mailbr": True,
         "mailquotepara": True,
         "mailhead": False,
         "quoteprefix": True,
         "linkword": True,
         "rtflead": True,
         "celllist": True,
         "odpedge": True,
         "odpgrid": True,
         "pptown": True,
         "slidetile": True,
         "slideedge": True,
         "ruledtab": True,
         "headkids": True,
         "webguess": True,
         "weblevels": True,
         "lethead": True,
         "framelead": True,
         "boxcue": True,
         "boxtitle": True,
         "boxhead": True,
         "circfont": False,
         "famfill": True,
         "bigsec": False,
         "titleshift": True,
         "masthead": True,
         "sizestack": True,
         "tabhead": True,
         "hmerge2": True,
         "formbanner": True,
         "titlelead": True,
         "dotfam": True,
         "nnfam": True,
         "mhmerge": True,
         "notelist": True,
         "anglecap": True,
         "lblsib": True,
         "dashsub": True,
         "boldfaq": True,
         "ulrank": True,
         "slidegrid": True,
         "titlelabel": True,
         "leadlabel": True,
         "numseqlong": True,
         "obullet": True,
         "odfsig": False,
         "scriptmirror": True,
         "subtitleph": True,
         "msent": True,
         "tiercollapse": True,
         "tabheadnum0": True,
         "tspeer": False,
         "famgap": True,
         "puanum": True,
         "tocleafss": False,
         "sibpost": True,
         "numsibss": True,
         "nnpar": False,
         "olsame": False,
         "italicsub": True,
         "edgeblank": True,
         "zipcrc": True,
         "bigplain": True,
         "numseq": True,
         "tiergap": True,
         "anglecap2": True,
         "localbold": True,
         "tabprose": True,
         "pdfmarkdec": True,
         "pdfcidbullet": True,
         "pdfwrapstack": True,
         "pdfitshort": True,
         "pdfdecattach": True,
         "pdfstemv": True,
         "pdfwordgap": True,
         "pdfkvline": True,
         "pdfjosa": True,
         "pdfromanpar": True,
         "pdffnote": True,
         "pdfhalfpt": True,
         "pdfnohead": True,
         "pdftabcap": True,
         "pdfoffmargin": False,
         "pdfleadlabel": True,
         "pdfeqline": True,
         "pdfcarryitem": True,
         "pdfolonce": True,
         "pdfcaphead": True,
         "pdfbandcell": True,
         "pdfrowjoin": True,
         "pdfsubtitle": True,
         "pdfheadband": False,
         "pdfheadless": True,
         "pdfsidecol": False,
         "pdfstarnote": True,
         "pdfdotwrap": True,
         "pdfinlinenum": True,
         "pdfrunhead": True,
         "pdfgrouprows": True,
         "pdfeqtable": True,
         "pdfreadon": True,
         "pdfbasebox": True,
         "pdfcjkitem": True,
         "pdfletsub": True,
         "pdffragkids": True,
         "pdfcarryx": True,
         "pdfchrome1": True,
         "pdfchrome2": True,
         "pdflistglyph3": True,
         "pdfcollist": True,
         "pdfsidefig": True,
         "pdfcolright": True,
         "pdfissuer": True,
         "pdflabelpair": True,
         "pdfobullet": True,
         "pdftitlecell": False,
         "pdflistx": True,
         "pdfcheckbox": True,
         "pdftabtail": True,
         "pdfruletop": True,
         "pdfgrid": True,
         "pdfbandtab": True,
         "pdfradical": True,
        "pdfleader": True,
        "pdftitlenum": True,
        "pdfbanner": True,
        "pdfstamp": True,
        "pdfscripts": True,
        "pdfrange": True,
        "pdfforms": True,
        "pdffieldrows": True,
        "pdfactualtext": True,
        "pdfrowsplit": True,
        "pdffigrow": True,
        "pdfshadow": True,
        "pdftocform": True,
        "pdfendhead": True,
        "pdfcarryfig": True,
        "pdfcoljoin": True,
        "pdftextgrid": True,
        "pdfgutter": True,
         "pdftitleroot": True,
         "pdfgluemark": False,
         "pdfnotepar": True,
         "pdfrunin": True,
         "pdfsigline": True,
         "pdfbulind": True,
         "pdfrestart1": True,
         "pdfhangwrap": True,
         "pdfcolover": True,
         "pdfvecbullet2": True,
         "pdfvecbullet": True,
         "pdfmarkcol": True,
         "row1keep3": True,
         "rowkeep4": True,
         "titlemerge": True,
         "leadtitle2": True,
         "tslead": True,
         "rtflisttext": True,
         "cardhead": True,
         "phgeom": True,
         "boldcolon": True,
         "boldover": False,
         "phlabel": True,
         "titletail2": True,
         "starfn": True,
         "notelist_hwp": True,
         "cardlabel": True,
         "leadtitle3": True,
         "puasym": True,
         "bheadlist": True,
         "tocreflist": True,
         "tocref": False,
         "tocreflv": False,
         "pgmerge": True,
         "outkv2": True,
         "outkv": True,
         "tabhead3": True,
         "tabheadnum2": True,
        "tabheadnum": True,
         "titlesz": True,
         "leadplain": True,
         "boldlead": True,
         "r13guards": True,
         "capstier": True,
         "logo2": True,
         "r15chrome": True,
         "imgattach": True,
         "imgtight": True,
         "titletail": True,
         "front": True,
         "front_dup": True,
         "caps": True,
         "odtscaps": True,
         "smallcaps": True,
         "boldpara": True,
         "solotitle": True,
         "decktitle": True,
         "rtfsliver": True,
         "rtfstyname": True,
         "tocleaf": True,
         "bbhead": True,
         "mastpre": True,
         "numrunbox": False,
         "tocrem": True,
         "row1bold": True,
         "attdup": True,
         "subhead": True,
         "subheadall": True,
         "subheadtrail": False,
         "chartraw": True,
         "chartcat": True,
         "odfval": True,
         "smartgrid": True,
         "tmerge3": True,
         "tmerge2": True,
         "mast2": True,
         "tablestack": True,
         "gridlong": True,
         "fieldtitle": True,
         "puarule": True,
         "solonotab": True,
         "lbjoin": True,
         "leftclu": True,
         "cbmark": True,
         "puabu": True,
         "bucont": True,
         "otherbu": True,
         "hwpemptyrow": True,
         "famlong": True,
         "solohead": True,
         "leadcaps": True,
         "attachss": True,
         "glyphbu": True,
         "odfsliver": True,
         "bflead": True,
         "sliver3": True,
         "rtfsliver3": True,
         "arrowbu": True,
         "capfold": True,
         "pseudofn": True,
         "pseudoraise": True,
         "titleph": True,
         "leadslide": True,
         "hwpcovrow": True,
         "hwpemptycol": True,
         "hwpsplit2": True,
         "tbhdrall": True,
         "gapsplitx": True,
        "gapsplit": True,
         "masttitle": True,
         "pptx_spacecols": True,
         "rtfshptxt": True,
         "puacell": True,
         "tabfn": True,
         "toctab": True,
         "bodysent": False,
         "listcont": True,
         "hookbu": False,
         "numboldrun": True,
         "sigblock": True,
         "addrbold": True,
         "numsib": True,
         "dashsublist": True,
         "lbsplit2": True,
         "pptxdate": True,
         "lbsplit4": True,
         "lbsplit3": True,
         "numhead": True,
         "inhhead": True,
         "wrapcomma": True,
         "subshort": True,
         "lbsplit": True}


def _hwx_bandlabel(txt):
    t = _rx30.sub(" ", txt or "").strip()
    core = _rx30.sub(" ", _rx31.sub(" ", t)).strip()
    flat = core.replace(" ", "")
    if flat and t[0] == "※" and len(_rx32.sub("", t)) <= 40 and not SENT_END.search(t):
        return True
    if not flat or _rx33.search(t) or SENT_END.search(core) or core[0] in "※*＊○●-·":
        return False
    if _rx34.fullmatch(core) and len(flat) >= 3:
        return True
    return len(flat) <= 8

_HWX_CATMARK = _rx35


def _hwx_catrow(txt):
    t = _rx30.sub(" ", txt or "").strip()
    if not t or len(t) > 120 or not _HWX_CATMARK.match(t) or _rx36.search(t):
        return False
    core = _rx30.sub(" ", _rx31.sub(" ", t)).strip()
    return not (SENT_END.search(t) or SENT_END.search(core) or _rx37.search(t))


def _hwx_firsttitle(txt):
    t = _rx30.sub(" ", txt or "").strip()
    if not (2 <= len(t) <= 50 and _rulea_titleok(t) and not SENT_END.search(t) and t[0] not in "※*＊-·"):
        return False
    flat = _rx30.sub("", _rx38.sub(" ", t))
    return bool(_rx39.search(flat) or _rx40.search(flat))

def t2p_ok(ta, tb):
    ta, tb = (ta or "").strip(), (tb or "").strip()
    if not ta or not tb or _rx41.search(ta + tb):
        return False
    if _rx42.search(ta) or _rx43.search(ta):
        return False
    if _rx43.search(tb) or _rx44.search(tb):
        return False
    if _rx45.match(tb):
        return False
    return True


def org_line(ta, tb=""):
    ta, tb = (ta or "").strip(), (tb or "").strip()
    if not ta or "\n" in ta or len(ta) > 40 or _rx41.search(ta):
        return False
    if len(ta.split()) > 5 or _rx46.search(ta) or _rx47.match(ta):
        return False
    return not tb or len(tb) > len(ta) + 8


_HF_DATE = _rx48
_HF_SIG = _rx49
_HF_PAPER = _rx50
_HF_FORMID = _rx51
_HF_NOTE = _rx52
_HF_CLOSE = _rx53
_HF_BULLET = _rx54


def _hf_row(row):
    ts = []
    first = None
    n = 0
    c0t = ""
    for c in row:
        if not _has_content(c):
            continue
        n += 1
        if n == 1:
            c0t = " ".join(_rx30.sub(" ", k.get("text", "")).strip() for k in c.get("kids", []) if k["t"] == "p").strip()
        for k in c.get("kids", []):
            if k["t"] != "p" or k.get("outline") or k.get("_tocref") or HEADSTYLE_RE.search((k.get("pinfo") or {}).get("style_name") or ""):
                return "", n, False, None, ""
            t = _rx30.sub(" ", k.get("text", "")).strip()
            if t:
                ts.append(t)
                if first is None:
                    first = k
    return " ".join(ts), n, True, first, c0t


def _hf_fieldrow(row):
    if sum(1 for c in row if _has_content(c)) < 2:
        return False
    return any(not _has_content(c) for c in row) or any(c["rs"] > 1 for c in row)


_PEEL_LI = _rx55


def _peel_tight(ps):
    out = []
    for q in ps:
        if out and not out[-1].get("_rulea_h") and _PEEL_LI.match(q.get("text", "")) and _PEEL_LI.match(out[-1].get("text", "")):
            out.append(dict(q, _tight=True))
        else:
            out.append(q)
    return out


def _hf_runs(rows, nc):
    n = len(rows)
    if n < 2 or nc < 2:
        return {}
    spans = lambda ri: any(c["r"] < ri < c["r"] + c["rs"] for r2 in rows for c in r2)
    info = []
    for ri, row in enumerate(rows):
        t, k, ok, fp, c0t = _hf_row(row)
        good = ok and 1 <= k <= 2 and (nc >= 3 or (k == 1 and [c for c in row if _has_content(c)][0]["cs"] >= nc)) and fp is not None and all(c["rs"] == 1 for c in row) and not spans(ri) and \
            not any(c["r"] <= ri < c["r"] + c["rs"] and c["r"] != ri for r2 in rows for c in r2)
        info.append((t, k, good, fp, row, c0t))
    lead = []
    i = 0
    title_done = False
    while i < n:
        t, k, good, fp, row, c0t = info[i]
        if not good:
            break
        c = "formid" if _HF_FORMID.match(t) else ("note" if _HF_NOTE.match(t) else None)
        if c is None and not title_done and all(x == "formid" or x == "note" for x in lead):
            full = k == 1 and len(row) == 1 and [x for x in row if _has_content(x)][0]["cs"] >= nc
            if full and nc >= 3 and len(t) <= 60 and not _HF_BULLET.match(t) and not _rx56.match(t) and not _HF_CLOSE.search(t) and not t.endswith((":", "：")) and n >= 3 and i + 1 < n and info[i + 1][1] >= 2 and not _hf_fieldrow(rows[i + 1]):
                c = "title"
        if c is None:
            break
        if c == "title":
            title_done = True
        lead.append(c)
        i += 1
    j = n - 1
    tail = []
    while j >= i:
        t, k, good, fp, row, c0t = info[j]
        if not good:
            break
        if _HF_NOTE.match(t):
            c = "note"
        elif _rx57.match(t):
            c = None
        elif _HF_PAPER.search(t):
            c = "paper"
        elif _HF_SIG.search(t):
            c = "sig"
        elif _HF_DATE.search(t) and (k == 1 or (nc >= 3 and _HF_DATE.search(c0t))):
            c = "date"
        elif k == 1 and _HF_CLOSE.search(t) and len(t) > 12:
            c = "statement"
        else:
            c = None
        if c is None:
            break
        tail.append(j)
        j -= 1
    _fl = set()
    if hconv(None, "hwxtailfw"):
        while j >= i:
            t, k, good, fp, row, c0t = info[j]
            if good and k == 1 and len(row) == 1 and [x for x in row if _has_content(x)][0]["cs"] >= nc and not _rx57.match(t):
                tail.append(j)
                _fl.add(j)
                j -= 1
            else:
                break
    idx = list(range(len(lead))) + tail
    if len(idx) >= n:
        return {}
    res = {x: dict(info[x][3], text=info[x][0], _fwrow=True) for x in idx}
    for x in _fl:
        ps = []
        for c in info[x][4]:
            for k in c.get("kids", []):
                if k["t"] != "p":
                    continue
                for ln in [y for y in _rx58.split(k.get("text", "")) if y.strip()]:
                    if hconv(None, "hwxdash") and _rx59.fullmatch(ln.strip()):
                        continue
                    q = dict(k, text=ln.strip(), in_cell=False, _fwrow=True, mail_nolist=True)
                    if q.get("list") is not None:
                        mk = (q["list"] or {}).get("marker") or ""
                        if mk and not q["text"].startswith(mk):
                            q["text"] = mk + " " + q["text"]
                        q.pop("list", None)
                    q.pop("outline", None)
                    ps.append(q)
        if ps:
            res[x]["_ps"] = _peel_tight(ps)
    return res


_HC_CACHE = {}


def _hconv_env(name, v, fk, env):
    if v and name in HCONV_FMT_OFF.get(fk, ()):
        v = False
    for tok in env.split(","):
        tok = tok.strip()
        if tok in ("-" + name, "-all"):
            v = False
        elif tok in ("+" + name, "+all"):
            v = True
    return v


try:
    _ENVD = os.environ._data
    _ENVK = os.fsencode("ATPARSER_HCONV")
    _ENVD.get(_ENVK, b"").decode  # noqa: B018
except Exception:  # noqa: BLE001
    _ENVD = None


def context_marks(cfg):
    v = (cfg or {}).get("context_marks")
    if v is None:
        v = hconv(cfg, "context_marks")
    return "" if not v or v == "off" else "title" if v == "title" else "cover"


def hconv(cfg, name):
    if cfg:
        v = cfg.get("hc_" + name)
        if v is not None:
            return bool(v)
    v = HCONV.get(name, False)
    if _ENVD is not None:
        env = _ENVD.get(_ENVK, b"")
    else:
        env = os.environ.get("ATPARSER_HCONV", "")
    key = (name, v, _RFMT[-1] if _RFMT else _FMT[0], env)
    r = _HC_CACHE.get(key)
    if r is None:
        r = _HC_CACHE[key] = _hconv_env(name, v, key[2], os.fsdecode(env) if _ENVD is not None else env)
    return r


try:
    from . import _nat as _NAT
    if _NAT.engine is not None and _ENVD is not None and "hconv" not in _NAT.OFF:
        _hconv_py = hconv
        _hconv_nb = _NAT.engine.make_hconv(HCONV, HCONV_FMT_OFF, _FMT, _RFMT, _ENVD, _ENVK, hconv)
        if _hconv_nb is not None:
            hconv = _hconv_nb
except Exception:  # noqa: BLE001
    pass


_TOC_TAIL = _rx60


def _tocref_ids(seq):
    def key(t):
        return _rx61.sub("", t).lower()
    flat = [b for b, _ in _iter_paras(seq)]
    lines = [(_rx58.sub(" ", b.get("text", "")).strip(), b) for b in flat]
    hit = [(_TOC_TAIL.match(t) if t and not b.get("list") else None) for t, b in lines]
    toc = {}
    i = 0
    while i < len(lines):
        if hit[i]:
            j = i
            while j < len(lines) and hit[j]:
                j += 1
            if j - i >= 4 and len({int(m.group("n")) for m in hit[i:j]}) >= 3:
                for k in range(i, j):
                    toc[k] = key(hit[k].group("t"))
            i = j
        else:
            i += 1
    if not toc:
        return set()
    keys = {v for v in toc.values() if len(v) >= 4}
    out = set()
    for k, (t, b) in enumerate(lines):
        if k in toc or not t or len(t) > 150 or b.get("list"):
            continue
        m = _TOC_TAIL.match(t)
        kk = key(m.group("t")) if m else key(t)
        if len(kk) >= 4 and any(q < k for q in toc) and (kk in keys or any(
                q[:3] == kk[:3] and difflib.SequenceMatcher(None, q[:24], kk[:24]).ratio() >= 0.85 for q in keys)):
            out.add(id(b))
    return out


def page_cut_keep(grid, cuts):
    if not hconv(None, "pgmerge"):
        return list(cuts)

    def sig(row):
        return {x for c in row for x in (c["c"], c["c"] + c["cs"])}
    odt = hconv(None, "odtcut") and (_RFMT[-1] if _RFMT else _FMT[0]) == "odt"
    nc = max((x["c"] + x["cs"] for g in grid for x in g), default=0)
    def band(row):
        return nc > 1 and len(row) == 1 and row[0]["cs"] >= nc
    def prose_tail(k):
        if odt:
            return all(sum(1 for c in row if _has_content(c)) <= 1 and (len(row) == 1 or nc <= 1) for row in grid[k:])
        return all(sum(1 for c in row if _has_content(c)) <= 1 for row in grid[k:])
    def above(k):
        j = k - 1
        if odt:
            while j > 0 and grid[j] and band(grid[j]):
                j -= 1
        return grid[j]
    return [k for k in cuts if prose_tail(k) or not (grid[k - 1] and grid[k] and above(k) and sig(above(k)) == sig(grid[k]))]


def num_family(text):
    t = text.strip()
    for fam, rx in NUM_PATTERNS[::-1] if False else NUM_PATTERNS:
        if rx.match(t):
            return fam
    return None


def _iter_paras(blocks, top=True):
    for b in blocks:
        if b["t"] == "p":
            yield b, top
        elif b["t"] == "box":
            yield from _iter_paras(b["kids"], top)
        elif b["t"] == "table":
            for row in b["rows"]:
                for c in row:
                    yield from _iter_paras(c["kids"], False)


def body_style(blocks):
    if _NAT.engine is not None and "body" not in _NAT.OFF:
        _r = _NAT.engine.body_style(blocks, bool(hconv(None, "bodysent")))
        if _r is not None:
            return _r
    cnt = collections.Counter()
    cnt_top = collections.Counter()
    for b, top in _iter_paras(blocks):
        st = b.get("style") or {}
        if b.get("_tabnote"):
            top = False
        elif b.get("role", "paragraph") != "paragraph":
            continue
        n = len((b.get("text") or "").strip())
        cnt[(round(st.get("size", 10) * 2) / 2, bool(st.get("bold")))] += n
        if top:
            cnt_top[(round(st.get("size", 10) * 2) / 2, bool(st.get("bold")))] += n
    if sum(cnt_top.values()) >= 300 and sum(cnt_top.values()) >= 0.25 * sum(cnt.values()) and cnt and             cnt_top.most_common(1)[0][0][0] != cnt.most_common(1)[0][0][0]:
        cnt = cnt_top
    if not cnt:
        return 10.0, False
    (sz, bold), _ = cnt.most_common(1)[0]
    if bold and hconv(None, "bodysent"):
        sent = collections.Counter()
        for b, top in _iter_paras(blocks):
            if b.get("role", "paragraph") != "paragraph":
                continue
            t = (b.get("text") or "").strip()
            if t and SENT_END.search(t):
                st = b.get("style") or {}
                sent[(round(st.get("size", 10) * 2) / 2, bool(st.get("bold")))] += len(t)
        if sent:
            (sz2, bold2), _ = sent.most_common(1)[0]
            if not bold2:
                fire("s-bodysent", "", was=[sz, bold], now=[sz2, bold2])
                return sz2, bold2
    return sz, bold


def _join_cells(cells):
    if all(len(c["kids"]) <= 1 and all(k["t"] == "p" for k in c["kids"]) for c in cells):
        parts = [c["kids"][0] for c in cells if c["kids"] and c["kids"][0].get("text", "").strip()]
        if not parts:
            return []
        notes = [p for p in parts[1:] if NOTE_RE.match(p["text"])]
        parts = [p for p in parts if p not in notes]
        p0 = dict(parts[0])
        p0["text"] = " ".join(p["text"].strip() for p in parts)
        return [p0] + notes
    return [k for c in cells for k in c["kids"]]


def _cell_text(c):
    return " ".join(k.get("text", "") for k in c.get("kids", []) if k["t"] == "p")[:40]


def _hwx_src(sub):
    return _FMT[0] == "hwpx" and (hconv(None, "hwx_" + sub) or (hconv(None, "hwpxsrcgrid") and sub in HWPX_SRC_RULES))


HWPX_SRC_RULES = ("invis",)
HWX_ROW_GUARD = 8


def merge_invisible_columns(t):
    if not hconv(None, "invismerge"):
        return t
    gap = _FMT[0] in ("hwp", "hwpx") and hconv(None, "cellgap") and len(t["rows"]) > 1
    src = _hwx_src("invis")
    if src and not gap:
        return t
    cells = [c for row in t["rows"] for c in row]
    if not cells or any(c.get("bv") is None for c in cells):
        return t
    nc = t.get("ncols") or max(c["c"] + c["cs"] for c in cells)
    if hconv(None, "robust86") and any(c["c"] < 0 or c["cs"] < 1 or c["c"] + c["cs"] > nc for c in cells):
        return t
    nr = len(t["rows"])
    if nc < 2:
        return t
    occ = {}
    for c in cells:
        for a in range(c["rs"]):
            for b in range(c["cs"]):
                occ[(c["r"] + a, c["c"] + b)] = c
    if not any(any(c["bv"]) for c in cells):
        return t
    if not any(c["bv"][0] or c["bv"][1] for c in cells):
        return t
    remove = set()
    for j in range(1, nc):
        seen, ok, pairs = False, True, []
        for r in range(nr):
            L, R = occ.get((r, j - 1)), occ.get((r, j))
            if L is None or R is None or L is R:
                continue
            seen = True
            if L["bv"][1] or R["bv"][0] or L["r"] != R["r"] or L["rs"] != R["rs"] or L.get("fill") != R.get("fill"):
                ok = False
                break
            if gap and _cell_text(L).strip() and _cell_text(R).strip():
                pairs.append((L, R))
        if seen and ok and gap:
            one = cellgap.one_text(pairs)
            ok = one is not False and not (src and one is None)
        if seen and ok:
            remove.add(j)
    if not remove:
        return t
    newc = {}
    k = 0
    for j in range(nc):
        if j > 0 and j not in remove:
            k += 1
        newc[j] = k
    rows = []
    for row in t["rows"]:
        out, i = [], 0
        row = sorted(row, key=lambda c: c["c"])
        while i < len(row):
            grp = [row[i]]
            while i + 1 < len(row) and newc[row[i + 1]["c"]] == (newc[grp[-1]["c"] + grp[-1]["cs"] - 1] if hconv(None, "invisspan") and _FMT[0] in ("hwp", "hwpx") else newc[grp[0]["c"]]):
                i += 1
                grp.append(row[i])
            i += 1
            c0 = dict(grp[0])
            last = grp[-1]
            c0["c"] = newc[grp[0]["c"]]
            c0["cs"] = newc[last["c"] + last["cs"] - 1] - c0["c"] + 1
            c0["kids"] = (gap and cellgap.join_lines(grp) or _join_cells(grp)) if len(grp) > 1 else grp[0]["kids"]
            if len(grp) > 1 and len(c0["kids"]) == 1 and c0["kids"][0]["t"] == "p":
                sts = [k.get("style") or {} for g in grp for k in g["kids"] if k["t"] == "p"]
                if sts:
                    big = max(sts, key=lambda x: (x.get("size", 0), bool(x.get("bold"))))
                    c0["kids"][0] = dict(c0["kids"][0], style=dict(big, bold=any(x.get("bold") for x in sts)))
            out.append(c0)
        rows.append(out)
    t = dict(t)
    t["rows"] = rows
    t["ncols"] = newc[nc - 1] + 1
    t["merged_invisible"] = len(remove)
    fire("s-invis", " | ".join(_cell_text(c) for c in t["rows"][0])[:160], removed=len(remove), ncols=t["ncols"])
    return t


def _cell_full(c):
    return " ".join(k.get("text", "") for k in c.get("kids", []) if k["t"] == "p")[:300]


def _fig_only(c):
    return not c.get("kids") or all(k["t"] == "figure" for k in c["kids"])


def merge_band_row(t):
    if not hconv(None, "bandmerge") or _FMT[0] not in ("hwp", "hwpx"):
        return t
    rows = t.get("rows") or []
    if len(rows) < 2:
        return t
    row = sorted(rows[0], key=lambda c: c["c"])
    if len(row) < 3 or any(c.get("bv") is None for c in row):
        return t
    if not (_fig_only(row[0]) and _fig_only(row[-1])) or all(_fig_only(c) for c in row):
        return t
    if any(c["r"] != row[0]["r"] or c["rs"] != 1 for c in row):
        return t
    for a, b in zip(row, row[1:]):
        if a["c"] + a["cs"] != b["c"] or a["bv"][1] or b["bv"][0]:
            return t
    n = dict(row[0])
    n["cs"] = row[-1]["c"] + row[-1]["cs"] - row[0]["c"]
    n["kids"] = _join_cells(row)
    n["bv"] = (row[0]["bv"][0], row[-1]["bv"][1], all(c["bv"][2] for c in row), all(c["bv"][3] for c in row))
    t = dict(t)
    t["rows"] = [[n]] + [list(r) for r in rows[1:]]
    t["merged_invisible"] = t.get("merged_invisible", 0) + len(row) - 1
    fire("s-bandmerge", " | ".join(_cell_text(c) for c in row)[:160], merged=len(row) - 1)
    return t


def merge_invisible_cells(t):
    if not hconv(None, "invismerge") or _hwx_src("cell"):
        return t
    t = merge_band_row(t)
    if not hconv(None, "viscell"):
        return t
    cells = [c for row in t["rows"] for c in row]
    if not cells or any(c.get("bv") is None for c in cells):
        return t
    if not any(c["bv"][0] or c["bv"][1] for c in cells):
        return t
    merged = 0
    pairs = []
    rows = []
    for row in t["rows"]:
        row = sorted(row, key=lambda c: c["c"])
        out = []
        for c in row:
            L = out[-1] if out else None
            if L is not None and L["c"] + L["cs"] == c["c"] and L["r"] == c["r"] and L["rs"] == c["rs"] and \
                    not L["bv"][1] and not c["bv"][0] and L.get("fill") == c.get("fill"):
                n = dict(L)
                n["cs"] = L["cs"] + c["cs"]
                pairs.append([_cell_full(L), _cell_full(c)])
                n["kids"] = _join_cells([L, c])
                n["bv"] = (L["bv"][0], c["bv"][1], L["bv"][2] and c["bv"][2], L["bv"][3] and c["bv"][3])
                out[-1] = n
                merged += 1
            else:
                out.append(c)
        rows.append(out)
    if not merged:
        return t
    t = dict(t)
    t["rows"] = rows
    t["merged_invisible"] = t.get("merged_invisible", 0) + merged
    fire("s-viscell", " | ".join(_cell_text(c) for c in rows[0])[:160], merged=merged, pairs=pairs)
    return t

def _inv_row_loop(start, own={}):
    merged = 0
    changed = True
    while changed:
        changed = False
        for c in sorted(start.values(), key=lambda x: (x["r"], x["c"])):
            low = start.get((c["r"] + c["rs"], c["c"]))
            if low is None or low is c or low["cs"] != c["cs"] or low["c"] >= own.get(low["r"], 1 << 30):
                continue
            a, b = c["bv"], low["bv"]
            if a[0] and a[1] and b[0] and b[1] and not a[3] and not b[2]:
                if _FMT[0] == "hwpx" and hconv(None, "hwxrowtext") and _cell_text(c).strip() and _cell_text(low).strip():
                    continue
                c["kids"] = c["kids"] + low["kids"]
                c["rs"] += low["rs"]
                c["bv"] = (a[0], a[1], a[2], b[3])
                del start[(low["r"], low["c"])]
                merged += 1
                changed = True
                break
    return merged


def merge_invisible_rows(t):
    if not hconv(None, "invismerge") or _hwx_src("row"):
        return t
    cells = [c for row in t["rows"] for c in row]
    if not cells or any(c.get("bv") is None for c in cells):
        return t
    if not any(any(c["bv"]) for c in cells):
        return t
    own = cellgap.own_rows(t["rows"], t.get("ncols") or max(c["c"] + c["cs"] for c in cells)) if _FMT[0] in ("hwp", "hwpx") and hconv(None, "ownrows") else {}
    t_src = None
    if _FMT[0] == "hwpx" and hconv(None, "hwpxsrcrow"):
        t_src = t
        _st0 = {(c["r"], c["c"]): dict(c) for c in cells}
        _m0 = _inv_row_loop(_st0, own)
        if not _m0:
            return t_src
        if _m0 >= HWX_ROW_GUARD:
            fire("r-hwxsrcrow", " | ".join(_cell_text(c) for c in t_src["rows"][0])[:160], merged=_m0)
            return t_src
        t = copy.deepcopy(t)
        cells = [c for row in t["rows"] for c in row]
    start = {(c["r"], c["c"]): c for c in cells}
    merged = _inv_row_loop(start, own)
    if not merged:
        return t_src if t_src is not None else t
    if t_src is not None and merged >= HWX_ROW_GUARD:
        fire("r-hwxsrcrow", " | ".join(_cell_text(c) for c in t_src["rows"][0])[:160], merged=merged)
        return t_src
    rows_used = sorted({c["r"] for c in start.values()})
    nr = len(t["rows"])
    empty = [r for r in range(nr) if r not in rows_used]
    for r in sorted(empty, reverse=True):
        for c in start.values():
            if c["r"] < r < c["r"] + c["rs"]:
                c["rs"] -= 1
            if c["r"] > r:
                c["r"] -= 1
    rows = {}
    for c in start.values():
        rows.setdefault(c["r"], []).append(c)
    t = dict(t)
    t["rows"] = [sorted(rows[r], key=lambda x: x["c"]) for r in sorted(rows)]
    fire("s-invis-row", " | ".join(_cell_text(c) for c in t["rows"][0])[:160], merged=merged, dropped_rows=len(empty))
    return t


FILL_LINE = _rx62
MARK_ONLY = _rx63


def marker_column_list(t):
    rows = t["rows"]
    if not rows or any(len(r) != 2 for r in rows):
        return None
    if len(rows) < 2 and not " ".join(k.get("text", "") for k in sorted(rows[0], key=lambda c: c["c"])[0]["kids"]
                                      if k["t"] == "p").strip():
        return None
    items = []
    glyphs = 0
    for r in rows:
        a, b = sorted(r, key=lambda c: c["c"])
        at = " ".join(k.get("text", "") for k in a["kids"] if k["t"] == "p")
        bt = [k for k in b["kids"] if k["t"] == "p" and k.get("text", "").strip()]
        if not MARK_ONLY.match(at) or any(k["t"] != "p" for k in a["kids"]) or not bt or \
                any(k["t"] not in ("p",) for k in b["kids"]):
            return None
        glyphs += bool(at.strip())
        mk = at.strip() or "•"
        for k in bt:
            txt = k["text"]
            if mk in "☐☑☒":
                txt = mk + " " + txt
            items.append(dict(k, text=txt, list={"level": 0, "ordered": False, "marker": mk, "explicit": True}))
    if glyphs < len(rows) / 2:
        return None
    if hconv(None, "cbmark"):
        if len(items) >= 2:
            items = [dict(k, text=k["text"][2:]) if k["list"]["marker"] == "☐" and k["text"].startswith("☐ ") else k for k in items]
        elif len(items) == 1 and items[0]["list"]["marker"] == "☐":
            items = [{kk: vv for kk, vv in items[0].items() if kk != "list"}]
    return items


def _tab_cell(c):
    c = c.strip()
    if not c:
        return "empty"
    if _rx64.fullmatch(c):
        return "fill"
    if len(c) <= 2 and _rx65.fullmatch(c):
        return "mark"
    if _rx66.search(c):
        return "link"
    if _rx67.fullmatch(c):
        return "num"
    if ENUM_RE.match(c + " ") and len(c) <= 5 or _rx68.fullmatch(c):
        return "enum"
    return "prose" if len(c.split()) >= 8 else "short"


def _tab_score(rows):
    n = len(rows[0])
    cols = [[r[j] if j < len(r) else "" for r in rows] for j in range(n)]
    types = [[_tab_cell(x) for x in col] for col in cols]

    def uni(t):
        t = [x for x in t if x not in ("fill", "empty")]
        return max(t.count(k) for k in set(t)) / len(t) if t else 1.0
    why = {}
    s = sum(uni(t) for t in types) / n
    s += 0.4 if len(rows) >= 3 else -0.4
    if all(t == "enum" or (BULLET_RE.match(c or "-") and len(c) <= 2) or MARK_ONLY.match(c)
           for t, c in zip(types[0], cols[0])):
        s -= 2
        why["list"] = 1
    last = types[-1]
    if all(t in ("num", "empty") for t in last) and any(t == "num" for t in last) and \
            any(t in ("short", "prose") for col in types[:-1] for t in col):
        s -= 2
        why["toc"] = 1

    if any(all(t == "empty" for t in col) for col in types):
        s -= 1.5
        why["empty_col"] = 1
    if any(sum(t == "prose" for t in col) >= 0.5 * len(col) for col in types):
        s -= 1
        why["prose"] = 1
    allc = [c for col in cols for c in col if c.strip()]
    if allc and sum(1 for c in allc if _rx69.match(c)) >= 0.5 * len(allc):
        s -= 1
        why["keyvalue"] = 1
    if any(t in ("link", "fill") for col in types for t in col):
        s += 0.5
        why["special"] = 1
    return s, why


_NOTE_MARK = re.compile(r"[*\u2020\u2021]{1,3}")


def _tab_kinds(rows):
    return [(collections.Counter(_tab_cell(r[j]) for r in rows if j < len(r) and r[j].strip()).most_common(1) or [("", 0)])[0][0] for j in range(len(rows[0]))]


def _tab_fit(b, full, head=False):
    from . import tabstops
    cells, n = b.get("cols") or [], len(full[0]["cols"])
    if not _r7("tabshort"):
        return None
    if len(cells) == n + 1:
        at = [k for k, c in enumerate(cells) if k and _NOTE_MARK.fullmatch(c.strip())]
        return cells[:at[0] - 1] + [cells[at[0] - 1].rstrip() + " " + cells[at[0]].strip()] + cells[at[0] + 1:] if len(at) == 1 else None
    row = tabstops.row(b, tabstops.columns(full)) if len(cells) < n or head and len(cells) == n else None
    if row is None or len(row) != n:
        return None
    if head and len(cells) >= 2 and not any(_tab_cell(x) == "prose" for x in row):
        return row
    kinds, near = _tab_kinds([x["cols"] for x in full]), full[-1]["cols"]
    return row if all(not x.strip() or _tab_cell(x) in (k, _tab_cell(y)) for x, k, y in zip(row, kinds, near)) else None


_TAB_ENUM = re.compile(r"\(?(?:\d{1,3}(?:\.\d{1,4})*|[A-Za-z]|[ivxlcIVXLC]{1,6})[.)]|\d{1,3}(?:\.\d{1,4})+")


_AMOUNT = re.compile(r"[(+\u2013-]?\s*(?:[\u20a9$\u00a3\u20ac\u00a5]\s?\d[\d.,]*\s?(?:k|m|bn)?|\d[\d.,]*\s?(?:\uc6d0|[\u20a9$\u00a3\u20ac\u00a5]))\s*\)?", re.I)


def _amount_line(b):
    c = b.get("cols") or []
    if len(c) < 2 or not _r7("amountline") or b.get("_authlv") or not _AMOUNT.fullmatch(c[-1].strip()):
        return False
    fire("s-amountline", " | ".join(c)[:100])
    return True


def _tab_item(b):
    c = b.get("cols") or []
    return len(c) == 2 and _r7("tabenum") and _TAB_ENUM.fullmatch(c[0].strip()) is not None and _tab_cell(c[1]) in ("short", "prose")


def _toc_styled(b):
    from .headtree import TOC_STYLE
    p = b.get("pinfo") or {}
    return any(TOC_STYLE.match(str(p.get(k) or "").strip()) for k in ("style_name", "pstyle"))


def tab_tables(blocks):
    out, i = [], 0
    known = []
    while i < len(blocks):
        b = blocks[i]
        if b["t"] == "p" and b.get("cols") and len(b["cols"]) >= 2 and b.get("role", "paragraph") == "paragraph" and not _tab_item(b) and not (_r7("tocstyle") and _toc_styled(b)):
            j = i
            n = len(b["cols"])
            idx, fills = [], {}
            made = {}
            while j < len(blocks) and blocks[j]["t"] == "p" and not _tab_item(blocks[j]) and not (_r7("tocstyle") and _toc_styled(blocks[j])):
                cj = blocks[j].get("cols") or []
                if len(cj) == n:
                    idx.append(j)
                elif idx and not cj and FILL_LINE.match(blocks[j].get("text", "")) and blocks[j].get("role", "paragraph") == "paragraph":
                    fills.setdefault(len(idx) - 1, []).append(blocks[j])
                elif idx and (len(cj) >= 2 or (blocks[j].get("tabs") or {}).get("lead")) and blocks[j].get("role", "paragraph") == "paragraph" and _tab_fit(blocks[j], [blocks[k] for k in idx if k not in made]):
                    made[j] = _tab_fit(blocks[j], [blocks[k] for k in idx if k not in made])
                    idx.append(j)
                else:
                    break
                j += 1
            cells = {k: made.get(k) or blocks[k]["cols"] for k in idx}
            rows_ = [[cells[k][0].rstrip("\n").split("\n")[-1].strip()] + cells[k][1:] for k in idx]
            sc, why = _tab_score(rows_) if len(idx) >= 2 else (0.0, {})
            if why.get("toc"):
                sc = 1.0 if len(idx) >= 3 else sc
            kinds = _tab_kinds(rows_) if _r7("tabshort") and len(idx) >= 2 else None
            if sc < 1.0 and kinds and n >= 3 and kinds in known:
                sc, why = 1.0, dict(why, known=1)
            if sc >= 1.0:
                known.append(kinds)
                own = [blocks[k] for k in idx if k not in made]
                while out and out[-1] is blocks[i - 1] and out[-1]["t"] == "p" and out[-1].get("role", "paragraph") == "paragraph" and _tab_fit(out[-1], own, head=True):
                    i -= 1
                    cells[i] = made[i] = _tab_fit(out.pop(), own, head=True)
                    idx.insert(0, i)
                    fills = {k + 1: v for k, v in fills.items()}
                if made:
                    fire("s-tabshort", " / ".join(" | ".join(made[k]) for k in sorted(made))[:300], cols=n, rows=len(made))
                rows = [[{"r": r, "c": c, "rs": 1, "cs": 1, "header": False,
                          "kids": [{"t": "p", "text": x, "role": "paragraph", "style": blocks[k].get("style") or {}}] if x else []}
                         for c, x in enumerate(cells[k])] for r, k in enumerate(idx)]
                for r, fl in fills.items():
                    rows[r][-1]["kids"].extend({"t": "p", "text": f["text"], "role": "paragraph", "style": f.get("style") or {}} for f in fl)
                out.append({"t": "table", "rows": rows, "ncols": n, "kind": "tabs", "page": b.get("page")})
                fire("s-tabcols", " | ".join(b["cols"])[:160], rows=len(idx), cols=n, fills=len(fills), score=round(sc, 2),
                     **why)
                i = j
                continue
        if b["t"] == "box":
            b["kids"] = tab_tables(b["kids"])
        out.append(b)
        i += 1
    return out


_TOC_LABEL = re.compile(r"(?i)(?:[^\W\d_]{2,12}\s+)?(?:\d{1,3}(?:\.\d{1,3})*|[a-z]\d{0,2}|[ivxl]{1,6})[.):]?")


def _tab_contents(t):
    rows = [[" ".join(k.get("text") or "" for k in c["kids"]).strip() for c in sorted(r, key=lambda c: c["c"])] for r in t["rows"]]
    if t.get("kind") != "tabs" or len(rows) < 4 or not all(2 <= len(r) <= 3 for r in rows) or not _r7("toctabs"):
        return None
    pages = [int(r[-1]) for r in rows if re.fullmatch(r"\d{1,3}", r[-1])]
    if len(pages) < 3 or pages != sorted(pages) or pages[0] == pages[-1] or not rows[0][-1]:
        return None
    for r in rows:
        if r[-1] and not re.fullmatch(r"\d{1,3}|[ivxl]{1,6}", r[-1]) or not r[-1] and r[0] and r is not rows[-1] or len(re.findall(r"[^\W\d_]", " ".join(r[:-1]))) < 3 or len(r) == 3 and r[0] and r[1] and not _TOC_LABEL.fullmatch(r[0]):
            return None
    out = []
    for r, cells in zip(rows, t["rows"]):
        k = next(k for c in cells for k in c["kids"] if (k.get("text") or "").strip())
        out.append(dict(k, text=" ".join(x for x in r if x), toc_line=True, _toctab=True, **({"page": t["page"]} if t.get("page") is not None else {})))
    return out


def toc_table_lines(t):
    return _toc_grid(t) or _tab_contents(t)


def _toc_grid(t):
    rows = t["rows"]
    if len(rows) < 3 or t.get("ncols", 0) > 3:
        return None
    pages, items = [], []
    for r in rows:
        r = sorted(r, key=lambda c: c["c"])
        if len(r) < 2 or len(r) > 3 or any(c.get("rs", 1) > 1 or c.get("cs", 1) > 1 or c.get("header") for c in r):
            return None
        if any(k["t"] != "p" for c in r for k in c["kids"]):
            return None
        tx = [" ".join(k.get("text", "") for k in c["kids"]).strip() for c in r]
        if not _rx70.fullmatch(tx[-1]):
            return None
        lab = tx[:-1]
        if not any(len(_rx71.findall(x)) >= 2 for x in lab):
            return None
        if len(lab) == 2 and not (_rx72.fullmatch(lab[0]) or not lab[0]):
            return None
        if len(lab) == 2 and _rx73.fullmatch(lab[0]) and not (hconv(None, "r158Btoc") and t.get("kind") == "tabs" and _FMT[0] in ("docx", "doc", "odt", "rtf")):
            return None
        pages.append(int(tx[-1]))
        items.append((lab, " ".join(x for x in tx if x), r))
    if any(b < a for a, b in zip(pages, pages[1:])):
        return None
    out = []
    for lab, line, r in items:
        k = next(k for c in r for k in c["kids"] if k["t"] == "p" and k.get("text", "").strip())
        b = dict(k, text=line)
        b.pop("list", None)
        b["toc_line"] = True
        b["_toctab"] = True
        if t.get("page") is not None:
            b["page"] = t["page"]
        if len(lab) == 2 and _rx74.fullmatch(lab[0]) and not (hconv(None, "r158Btoc") and t.get("kind") == "tabs" and _FMT[0] in ("docx", "doc", "odt", "rtf") and any(
                len(x[0]) == 2 and _rx73.fullmatch(x[0][0]) for x in items)):
            b["list"] = {"level": 0, "ordered": True, "marker": lab[0], "explicit": True}
        out.append(b)
    return out


def _merge_label_row(b, nxt, title=False):
    cells = [c for row in b["rows"] for c in row]
    full = [c for c in cells if _has_content(c)]
    nr = len(b["rows"])
    if title:
        if nr != 1 or not (2 <= len(cells) <= 5) or sum(len(k.get("text", "")) for c in cells for k in c["kids"] if k["t"] == "p") > 30 \
                or not all(all(k["t"] in ("p", "figure", "img", "image") or k["t"] != "table" for k in c["kids"]) for c in cells):
            return None
        full = cells
    elif nr != 1 or len(full) < 3 or len(full) != len(cells):
        return None
    if title:
        pass
    elif True:
        if not all(all(k["t"] == "p" for k in c["kids"]) and len(c["kids"]) <= 3 for c in full):
            return None
        if sum(len(k.get("text", "")) for c in full for k in c["kids"]) > 150:
            return None
    else:
        if not all(len(c["kids"]) == 1 and c["kids"][0]["t"] == "p" and "\n" not in c["kids"][0].get("text", "") for c in full):
            return None
        if sum(len(c["kids"][0].get("text", "")) for c in full) > 120:
            return None
    import copy
    nxt = copy.deepcopy(nxt)
    for c in [c for row in nxt["rows"] for c in row]:
        c["kids"] = degen_tables(c["kids"], nested=True)
    nxt = merge_invisible_rows(merge_invisible_cells(merge_invisible_columns(nxt)))
    nc2cells = [c for row in nxt["rows"] for c in row]
    if title:
        nc2cells = [c for row in nxt["rows"][1:] for c in row] or nc2cells
    if len(nxt["rows"]) < 2 or not nc2cells:
        return None
    if any(sum(1 for c in row if _has_content(c)) < 2 for row in nxt["rows"]) and not any(
            c.get("rs", 1) > 1 for c in nc2cells):
        return None
    nc2 = nxt.get("ncols") or max(c["c"] + c.get("cs", 1) for c in nc2cells)
    nc = len(full)
    if nc2 < nc or nc2 < 4:
        return None
    spans = [1] * nc
    spare = nc2 - nc
    order = sorted(range(nc), key=lambda i: -sum(len(k.get("text", "")) for k in full[i]["kids"]))
    k = 0
    while spare > 0:
        spans[order[k % nc]] += 1
        spare -= 1
        k += 1
    if title and hconv(None, "bandmerge") and _FMT[0] in ("hwp", "hwpx"):
        fs = sorted(full, key=lambda c: c["c"])
        if len(fs) >= 3 and all(c.get("bv") is not None for c in fs) and _fig_only(fs[0]) and _fig_only(fs[-1]) \
                and not all(_fig_only(c) for c in fs) and all(not a["bv"][1] and not b2["bv"][0] for a, b2 in zip(fs, fs[1:])):
            n = dict(fs[0])
            n["r"], n["c"], n["cs"], n["rs"] = 0, 0, nc2, 1
            n["kids"] = _join_cells(fs)
            n["bv"] = (fs[0]["bv"][0], fs[-1]["bv"][1], all(c["bv"][2] for c in fs), all(c["bv"][3] for c in fs))
            fire("s-bandmerge", " | ".join(_cell_text(c) for c in fs)[:160], merged=len(fs) - 1)
            rows = [[n]] + [[dict(c, r=c["r"] + 1) for c in r] for r in nxt["rows"]]
            out = dict(nxt)
            out["rows"] = rows
            out["ncols"] = nc2
            return out
    row, col = [], 0
    for i, c in enumerate(sorted(full, key=lambda c: c["c"])):
        n = dict(c)
        n["r"], n["c"], n["cs"], n["rs"] = 0, col, spans[i], 1
        col += spans[i]
        row.append(n)
    rows = [row]
    for r in nxt["rows"]:
        rows.append([dict(c, r=c["r"] + 1) for c in r])
    out = dict(nxt)
    out["rows"] = rows
    out["ncols"] = nc2
    return out


def _title_row_ok(b):
    if len(b["rows"]) != 1:
        return False
    cells = b["rows"][0]
    if not 1 <= len(cells) <= 5:
        return False
    figs = sum(1 for c in cells for k in c["kids"] if k["t"] in ("figure", "img", "image"))
    txt = [c for c in cells if any(k["t"] == "p" and k.get("text", "").strip() for k in c["kids"])]
    if any(k["t"] == "table" for c in cells for k in c["kids"]):
        return False
    return figs >= 1 and len(txt) == 1 and len(_cell_text(txt[0])) <= 30


def _hwp_titlecell(blocks):
    out = []
    for bi, b in enumerate(blocks):
        if b["t"] != "table" or bi > 5 or any(x["t"] == "p" and len(x.get("text", "").strip()) > 60 for x in blocks[:bi]):
            out.append(b)
            continue
        rows = b.get("rows") or []
        ncol = max((c["c"] + c.get("cs", 1) for row in rows for c in row), default=1)
        cov = set()
        for i, row in enumerate(rows):
            for c in row:
                for k in range(i + 1, i + c.get("rs", 1)):
                    cov.add(k)
        cuts = [i for i, row in enumerate(rows) if 0 < i < len(rows) - 1 and i not in cov and
                all(c.get("rs", 1) == 1 and not _has_content(c) for c in row)]
        if ncol < 2 or not cuts or cuts[-1] < 2:
            out.append(b)
            continue
        cut = cuts[-1]
        head, tail = rows[:cut], rows[cut + 1:]
        if hconv(None, "tabnote") and len(tail) == 3 and all(len(r) == 1 and r[0].get("cs", 1) >= ncol and r[0].get("rs", 1) == 1 for r in tail):
            _p0 = [k for k in tail[0][0]["kids"] if k["t"] != "p" or k.get("text", "").strip()]
            _p1 = [k for k in tail[1][0]["kids"] if k["t"] != "p" or k.get("text", "").strip()]
            _szf = lambda k: (k.get("style") or {}).get("size") or 0
            if len(_p0) == 1 and len(_p1) == 1 and _p0[0]["t"] == "p" and _p1[0]["t"] == "p" and \
                    _rx75.fullmatch(_p0[0].get("text", "")) and \
                    (_p1[0].get("pinfo") or {}).get("align") == "CENTER" and _szf(_p1[0]) > _szf(_p0[0]) and _szf(_p1[0]) >= 14:
                fire("s-hwptitlecell", _p1[0].get("text", "")[:80], rows=3, tabnote=True)
                out.append(dict(b, rows=head))
                for part in (tail[:2], tail[2:]):
                    out.append(dict(b, rows=[[dict(c, r=ri, c=0, cs=1) for c in r] for ri, r in enumerate(part)], ncols=1))
                continue
        ok = 1 <= len(tail) <= 2 and all(len(r) == 1 and r[0].get("cs", 1) >= ncol and r[0].get("rs", 1) == 1 for r in tail)
        if ok:
            ps = [k for r in tail for k in r[0]["kids"] if k["t"] != "p" or k.get("text", "").strip()]
            if hconv(None, "titlepic"):
                ps = [k for k in ps if k["t"] != "figure"]
            ok = bool(ps) and all(k["t"] == "p" and not k.get("list") for k in ps)
        if ok:
            szf = lambda k: (k.get("style") or {}).get("size") or 0
            kp = max(ps, key=szf)
            tx = (kp.get("text") or "").strip()
            ok = (kp.get("pinfo") or {}).get("align") == "CENTER" and 8 <= len(tx) <= 200 and not tx.startswith("<") and "http" not in tx \
                and all(szf(kp) > szf(k) for k in ps if k is not kp)
        if not ok:
            out.append(b)
            continue
        fire("s-hwptitlecell", tx[:80], rows=len(tail))
        out.append(dict(b, rows=head))
        nt = dict(b, rows=[[dict(c, r=ri, c=0, cs=1) for c in r] for ri, r in enumerate(tail)], ncols=1)
        out.append(nt)
    return out


def _hwp_titletab(blocks):
    out = []
    done = False
    for bi, b in enumerate(blocks):
        if done or b["t"] != "table" or bi > 5 or any(x["t"] == "p" and len(x.get("text", "").strip()) > 60 for x in blocks[:bi]):
            out.append(b)
            continue
        rows = b.get("rows") or []
        ncol = max((c["c"] + c.get("cs", 1) for row in rows for c in row), default=1)
        if ncol != 1 or not 1 <= len(rows) <= 2 or any(len(r) != 1 or r[0].get("rs", 1) != 1 for r in rows):
            out.append(b)
            continue
        kids = [k for r in rows for k in r[0]["kids"]]
        if any(k["t"] not in ("p", "figure") for k in kids):
            out.append(b)
            continue
        ps = [k for k in kids if k["t"] == "p" and k.get("text", "").strip()]
        if not ps:
            out.append(b)
            continue
        szf = lambda k: (k.get("style") or {}).get("size") or 0
        kp = ps[0]
        if len(ps) > 2 and not (hconv(None, "titlebox") and len(ps) == 3 and _rx75.fullmatch(ps[0].get("text", ""))):
            out.append(b)
            continue
        if hconv(None, "tabnote") and len(ps) >= 2 and _rx75.fullmatch(ps[0].get("text", "")):
            kp = ps[1]
        tx = _rx30.sub(" ", kp.get("text", "")).strip()
        flat = _rx30.sub("", tx)
        ok = (kp.get("pinfo") or {}).get("align") == "CENTER" and szf(kp) >= 14 and all(szf(kp) >= szf(k) for k in ps) \
            and 9 <= len(flat) and len(tx) <= 200 and not tx.startswith(("<", "-", "(", "[")) and "http" not in tx \
            and not kp.get("list") and not _MASTLBL_RE.fullmatch(tx)
        if ok:
            rest = [x for x in blocks[:bi] if x["t"] == "p" and x.get("text", "").strip() and not x.get("_mast")]
            ok = all(szf(x) < szf(kp) for x in rest)
        if not ok:
            out.append(b)
            continue
        fire("s-hwptitletab", tx[:80], rows=len(rows), nps=len(ps))
        kp["_tabtitle"] = True
        if kp is not ps[0]:
            kp["_tsz"] = True
        out.append(b)
        done = True
    return out


_ART_RE = _rx76


def _hwp_artsplit(blocks, st=None):
    top = st is None
    if top:
        st = []
    out = []
    for b in blocks:
        if b["t"] == "box":
            b["kids"] = _hwp_artsplit(b["kids"], st)
            out.append(b)
            continue
        if b["t"] != "p" or b.get("list") or b.get("in_cell") or b.get("role", "paragraph") != "paragraph":
            out.append(b)
            continue
        m = _ART_RE.match(b.get("text", ""))
        rs = [(t, sz, bd) for (t, sz, bd) in ((b.get("pinfo") or {}).get("rsegs") or []) if t]
        if not m or not rs:
            out.append(b)
            continue
        n_head, acc, ok, hsz = m.end(), 0, True, 0
        txt = b["text"]
        head_txt = txt[:n_head].strip()
        k = 0
        for t, sz, bd in rs:
            if acc >= n_head:
                break
            if t.strip() and not bd:
                ok = False
            if t.strip():
                hsz = max(hsz, sz or 0)
            acc += len(t)
            k += 1
        rest_segs = [x for x in rs[k:] if x[0].strip()]
        tail_txt = txt[n_head:].strip()
        if not ok or not rest_segs or not tail_txt or any(bd for _, _, bd in rest_segs[:1]) or acc > n_head + 1 and False:
            if ok and not tail_txt and k:
                st.append(b)
                b["_art"] = True
            out.append(b)
            continue
        st.append(b)
        hb = dict({kk: v for kk, v in b.items() if kk not in ("text", "cols", "links", "rsegs")}, text=head_txt, _art=True,
                  style=dict(b.get("style") or {}, bold=True, **({"size": hsz} if hsz else {})))
        out.append(hb)
        out.append(dict({kk: v for kk, v in b.items() if kk not in ("text", "cols", "links", "rsegs")}, text=tail_txt, _nomerge=True))
        b["_artsrc"] = True
        fire("s-hwpart", head_txt[:60])
    if top and len(st) < 12:
        return _hwp_artundo(out)
    return out


def _hwp_artundo(blocks):
    out = []
    i = 0
    while i < len(blocks):
        b = blocks[i]
        if b.get("t") == "box":
            b["kids"] = _hwp_artundo(b["kids"])
        if b.get("t") == "p" and b.get("_art") and i + 1 < len(blocks) and blocks[i + 1].get("t") == "p" and blocks[i + 1].get("_nomerge") and blocks[i + 1].get("text"):
            nb = dict(b, text=b["text"] + " " + blocks[i + 1]["text"])
            nb.pop("_art", None)
            out.append(nb)
            i += 2
            continue
        if b.get("t") == "p":
            b.pop("_art", None)
        out.append(b)
        i += 1
    return out


def _hwp_titlesplit(blocks, body_sz, st=None, top=None):
    out = []
    st = st if st is not None else [False]
    top = top if top is not None else blocks
    for bi, b in enumerate(blocks):
        if b["t"] == "box" and not st[0]:
            b["kids"] = _hwp_titlesplit(b["kids"], body_sz, st, top)
            out.append(b)
            continue
        if st[0] or b["t"] != "p" or not b.get("text", "").strip():
            out.append(b)
            continue
        st[0] = True
        rs = [(t, sz, bd) for (t, sz, bd) in ((b.get("pinfo") or {}).get("rsegs") or []) if t.strip() and sz]
        if b.get("list") or b.get("role", "paragraph") != "paragraph" or len(rs) < 2 or any(x["t"] == "p" and len(x.get("text", "").strip()) > 60 for x in top[:top.index(b) if b in top else 0]):
            out.append(b)
            continue
        s1 = rs[0][1]
        k = 0
        while k < len(rs) and abs(rs[k][1] - s1) < 0.5:
            k += 1
        tail = rs[k:]
        head_n = sum(len(_rx32.sub("", t)) for t, _, _ in rs[:k])
        tail_n = sum(len(_rx32.sub("", t)) for t, _, _ in tail)
        if not tail or s1 < 1.1 * body_sz or head_n < 6 or tail_n < 4 or max(sz for _, sz, _ in tail) > s1 - 2.0:
            out.append(b)
            continue
        if any(x is not b and (x.get("style") or {}).get("size", 0) > s1 - 2.0 for x, _tp in _iter_paras(top) if _tp and x.get("text", "").strip()):
            out.append(b)
            continue
        txt = b["text"]
        cnt, pos = 0, 0
        while pos < len(txt) and cnt < head_n:
            if not txt[pos].isspace():
                cnt += 1
            pos += 1
        h, t = txt[:pos].strip(), txt[pos:].strip()
        if not h or not t or cnt != head_n or _rx77.match(t) and _rx78.search(t):
            out.append(b)
            continue
        fire("s-hwptsplit", h[:50], tail=t[:40], s1=s1, s2=max(sz for _, sz, _ in tail))
        nb = {kk: v for kk, v in b.items() if kk not in ("text", "cols", "links", "rsegs")}
        out.append(dict(nb, text=h, style=dict(b.get("style") or {}, size=s1)))
        out.append(dict(nb, text=t, _mast=True, _nomerge=True))
    return out


_MASTLBL_RE = _rx79


_MASTLBL2_RE = _rx80


def _hwp_mastlabel(blocks):
    n = 0
    for b, _top in _iter_paras(blocks):
        t = b.get("text", "").strip()
        if not t:
            continue
        n += 1
        if n > 6:
            break
        if len(t) <= 12 and (_MASTLBL_RE.fullmatch(_rx30.sub(" ", t)) or (hconv(None, "hwpmast2") and _MASTLBL2_RE.fullmatch(_rx30.sub(" ", t)))) and not b.get("list"):
            b["_mast"] = True
            fire("s-hwpmastlbl", t)
    return blocks


_EMBARGO_RE = _rx81


def _hwp_embargo(blocks):
    n = 0
    for b, _top in _iter_paras(blocks):
        t = _rx30.sub(" ", b.get("text", "")).strip()
        if not t:
            continue
        n += 1
        if n > 8:
            break
        if len(t) <= 80 and _EMBARGO_RE.search(t) and not b.get("list"):
            b["_mast"] = True
            fire("s-hwpembargo", t)
    return blocks


_CLOSE_DATE_RE = _rx82
_CLOSE_MONTH_RE = _rx83
_CLOSE_SIGN_RE = _rx84
_CLOSE_TO_RE = _rx85
_CLOSE_TAG_RE = _rx86
_CLOSE_SENT_RE = _rx87
_CLOSE_UNIT_RE = _rx88


_SIG_POST_RE = _rx89
_SIG_ORG_RE = _rx90


def _despace(t):
    tk = t.split()
    if len(tk) >= 3 and sum(1 for x in tk if len(x) == 1) >= 0.7 * len(tk):
        return "".join(tk)
    return t


def _hwp_closers(blocks, sig=False):
    _tail = {id(x) for x in [y for y, tp in _iter_paras(blocks) if tp and y.get("text", "").strip()][-8:]}
    for b, _top in _iter_paras(blocks):
        if not _top or b.get("list") or b.get("_mast"):
            continue
        t = _rx30.sub(" ", b.get("text", "")).strip()
        if not t or len(t) > 70 or "\n" in b.get("text", "").strip():
            continue
        k = None
        if _CLOSE_DATE_RE.match(_rx91.sub("", t) if sig else t) and _rx92.search(t) and not _CLOSE_MONTH_RE.match(t):
            k = "date"
        elif _CLOSE_MONTH_RE.match(t) and id(b) in _tail:
            k = "date"
        elif _CLOSE_SIGN_RE.search(t) and len(t) <= 50:
            k = "sign"
        elif _CLOSE_TO_RE.match(t) or (sig and _CLOSE_TO_RE.match(_despace(t))):
            k = "to"
        elif _CLOSE_TAG_RE.match(t):
            k = "tag"
        elif _CLOSE_UNIT_RE.match(t):
            k = "unit"
        elif (len(_rx93.findall(t)) >= 2 or _rx94.search(t)) and len(t) <= 70:
            k = "chk"
        elif _CLOSE_SENT_RE.match(t) and not b.get("outline") and len(t) <= 70:
            k = "sent"
        if k:
            b["_mast"] = True
            b["_closer"] = k
            fire("s-hwpclosers-" + k, t)
            if k == "tag":
                b["_formtag"] = True
    if sig:
        _txt = [x for x, tp in _iter_paras(blocks) if tp and x.get("text", "").strip()]
        for n, x in enumerate(_txt):
            t = _rx30.sub(" ", x.get("text", "")).strip()
            if x.get("_mast") or x.get("list") or x.get("outline") or len(t) > 32 or "\n" in x.get("text", "").strip() or BULLET_RE.match(t) \
                    or _rx95.match(t):
                continue
            near_date = any(0 <= m < len(_txt) and _txt[m].get("_closer") == "date" for m in (n - 1, n + 1)) or \
                any(0 <= m < len(_txt) and _txt[m].get("_closer") == "sig" and m < n for m in (n - 1,))
            tail = n >= len(_txt) - 4
            t = _despace(t)
            if _SIG_POST_RE.match(t) and (near_date or tail):
                pass
            elif _SIG_ORG_RE.match(t) and near_date and n > 0 and _txt[n - 1].get("_closer") in ("date", "sig") and (tail or n <= 3):
                pass
            elif tail and n > 0 and _txt[n - 1].get("_closer") in ("date", "sig") and _rx96.fullmatch(t):
                pass
            else:
                continue
            x["_mast"] = True
            x["_closer"] = "sig"
            fire("s-hwpsig", t)
    _lbl = _rx97
    _run = []
    _seqp = [x for x, tp in _iter_paras(blocks) if tp]
    for x in _seqp + [None]:
        t = _rx30.sub(" ", x.get("text", "")).strip() if x is not None else ""
        if x is not None and (not t or x.get("_mast") and _run):
            if not t:
                continue
        if x is not None and t and _lbl.match(t) and not x.get("list") and not x.get("outline") and len(_rx32.sub("", t)) <= 13:
            _run.append(x)
            continue
        if len(_run) >= 2:
            for y in _run:
                y["_mast"] = True
                fire("s-hwpclosers-field", y.get("text", ""))
        _run = []
    flat = []

    def _fl(bl):
        for x in bl:
            if x["t"] == "box":
                _fl(x.get("kids", []))
            else:
                flat.append(x)
    _fl(blocks)
    pend = False
    for x in flat:
        if x["t"] != "p":
            pend = False
            continue
        t = _rx30.sub(" ", x.get("text", "")).strip()
        if x.get("_formtag"):
            pend = True
            continue
        if not t:
            continue
        if pend and _rx98.match(t):
            continue
        if pend and 2 <= len(t) <= 50 and not x.get("list") and not x.get("_mast") and "\n" not in x.get("text", "").strip() and \
                not _rx99.search(t) and not BULLET_RE.match(t):
            x["_formtitle"] = True
            fire("s-formtitle", t)
        pend = False
    return blocks


_BRKTAB_RE = _rx100


def _hwp_brktab(blocks):
    out = []
    for bi, b in enumerate(blocks):
        if b["t"] != "table" or not b.get("rows"):
            out.append(b)
            continue
        rows = b["rows"]
        r0 = rows[0]
        if hconv(None, "brktab1") and len(rows) == 1 and len(r0) == 1 and r0[0].get("cs", 1) <= 1 and bi + 1 < len(blocks) and blocks[bi + 1]["t"] in ("table", "p"):
            ks1 = [k for k in r0[0]["kids"] if k["t"] != "p" or k.get("text", "").strip()]
            pv = out[-1] if out else None
            pfig = pv is not None and (pv["t"] == "figure" or (pv["t"] == "table" and any(k["t"] == "figure" for r in pv["rows"] for c in r for k in c["kids"])))
            tx1 = _rx30.sub(" ", ks1[0].get("text", "")).strip() if len(ks1) == 1 and ks1[0]["t"] == "p" and not ks1[0].get("list") else ""
            if tx1 and not pfig and _BRKTAB_RE.match(tx1) and "http" not in tx1 and not _rx101.search(tx1) and not tx1.rstrip("]>》】").rstrip().endswith((".", "다")):
                fire("s-brktab1", tx1[:80])
                kp = dict(ks1[0])
                kp.pop("in_cell", None)
                out.append(kp)
                continue
        if max((c["c"] + c.get("cs", 1) for r in rows for c in r), default=1) < 2:
            out.append(b)
            continue
        ne = [c for c in r0 if _has_content(c)]
        nsp = ne[0].get("rs", 1) if len(ne) == 1 else 1
        if len(ne) != 1 or any(c.get("rs", 1) != 1 for c in r0 if c is not ne[0]) or nsp > 2 or nsp > len(rows) or                 any(_has_content(c) or c.get("rs", 1) != 1 for r in rows[1:nsp] for c in r):
            out.append(b)
            continue
        ks = [k for k in ne[0]["kids"] if k["t"] != "p" or k.get("text", "").strip()]
        if len(ks) != 1 or ks[0]["t"] != "p" or ks[0].get("list"):
            out.append(b)
            continue
        tx = _rx30.sub(" ", ks[0].get("text", "")).strip()
        if not _BRKTAB_RE.match(tx) or "http" in tx or _rx101.search(tx) or tx.rstrip("]>》】").rstrip().endswith((".", "다")):
            out.append(b)
            continue
        rest = [[dict(c, r=c["r"] - nsp) for c in r] for r in rows[nsp:]]
        if not rest or not any(_has_content(c) for r in rest for c in r):
            out.append(b)
            continue
        rest, nc2 = _compact_cols(rest)
        if (nc2 or 0) < 2:
            out.append(b)
            continue
        fire("s-brktab", tx[:80], nr=len(rows))
        kp = dict(ks[0])
        kp.pop("in_cell", None)
        out.append(kp)
        out.append(dict(b, rows=rest, ncols=nc2))
    return out


def _ends_page(seq, i, later):
    page = seq[i].get("page")
    for x in seq[i:]:
        if later and page is not None and x.get("page") is not None and x["page"] > page:
            return True
        if x["t"] != "figure" and not (x["t"] == "p" and (x.get("_band") == "card" or not x.get("text", "").strip())):
            return False
    return True


def _band_class(kids, full, kind):
    ps = [k for k in kids if k["t"] != "p" or k.get("text", "").strip()]
    if len(full) == 3 and hwpband.of_card([_cell_text(c) for c in full]):
        for p in ps:
            if p["t"] == "p" and sum(k["t"] == "p" for k in ps) >= 2:
                p["_band"] = "card"
        return
    if not ps or any(k["t"] != "p" or k.get("list") or k.get("masthead") for k in ps):
        return
    if kind == "row1" or len(ps) == 1:
        k = hwpband.of_row([_cell_text(c) for c in full]) if len(full) > 1 else hwpband.of_box(ps[0]["text"])
    else:
        k = hwpband.of_row([_cell_text(c) for c in full]) if len(full) == 2 and len(_cell_text(full[0])) <= 12 else None
        k = k if k == "label" else None
    if k:
        for p in ps:
            p["_band"] = k


def _field_row(t):
    cells = sorted((c for row in t["rows"] for c in row if _has_content(c)), key=lambda c: (c["r"], c["c"]))
    if len(cells) < 2 or len(cells) % 2 or len(cells) != sum(map(len, t["rows"])) or len({c["r"] for c in cells}) != 1 or not all(c.get("bv") and any(c["bv"]) for c in cells):
        return False

    def look(c):
        ps = [k for k in c["kids"] if k["t"] == "p" and (k.get("text") or "").strip()]
        sty = [k.get("style") or {} for k in ps]
        return ps, bool(ps) and all(x.get("bold") for x in sty), max((x.get("size", 0) for x in sty), default=0)
    for lab, val in zip(cells[::2], cells[1::2]):
        ps, bold, size = look(lab)
        if len(ps) != 1 or len(ps) != len([k for k in lab["kids"] if k["t"] != "p" or (k.get("text") or "").strip()]):
            return False
        word = "".join(ps[0]["text"].split())
        if "\n" in ps[0]["text"].strip() or len(word) > 15 or any(x.isdigit() for x in word) or not any(x.isalpha() for x in word) or _rx102.fullmatch(word):
            return False
        _, vbold, vsize = look(val)
        tint = lab.get("tint")
        if not (bold or tint) or vsize > size + 0.3 or (val.get("tint") == tint and (vbold or not bold)):
            return False
    return True


def _mark_field_rows(blocks):
    found = []

    def walk(bl):
        for b in bl:
            if b["t"] == "table":
                if _field_row(b):
                    found.append(b)
                for row in b["rows"]:
                    for c in row:
                        walk(c.get("kids") or [])
            elif b["t"] == "box":
                walk(b.get("kids") or [])
    walk(blocks)
    def boxed(b):
        vals = [c for row in b["rows"] for c in row if _has_content(c)]
        ps = [k for k in vals[-1]["kids"] if k["t"] == "p" and (k.get("text") or "").strip()]
        return len(vals) == 2 and len(ps) >= 2 and len({(k.get("style") or {}).get("size", 0) for k in ps}) == 1 and sum(len(k["text"].strip()) for k in ps) >= 30
    if len(found) >= 2 or found and boxed(found[0]):
        for b in found:
            b["_field"] = True
            fire("s-fieldrow", " | ".join(_cell_text(c) for row in b["rows"] for c in row)[:160])


def degen_tables(blocks, nested=False):
    out = []
    skip = set()
    for bi, b in enumerate(blocks):
        if bi in skip:
            continue
        if b["t"] == "table":
            if b.get("_field"):
                for c in [c for row in b["rows"] for c in row]:
                    c["kids"] = degen_tables(c["kids"], nested=True)
                out.append(b)
                continue
            if hconv(None, "masttitle") and _FMT[0] in ("hwp", "hwpx") and bi + 1 < len(blocks) \
                    and blocks[bi + 1]["t"] == "table" and _title_row_ok(b):
                tgt, used = blocks[bi + 1], 1
                if bi + 2 < len(blocks) and blocks[bi + 2]["t"] == "table":
                    mg0 = _merge_label_row(tgt, blocks[bi + 2])
                    if mg0 is None and len(tgt["rows"]) > 1:
                        import copy as _cp
                        pre = merge_invisible_rows(merge_invisible_cells(merge_invisible_columns(_cp.deepcopy(tgt))))
                        if len(pre["rows"]) == 1:
                            mg0 = _merge_label_row(pre, blocks[bi + 2])
                    if mg0 is not None:
                        tgt, used = mg0, 2
                mg = _merge_label_row(b, tgt, title=True)
                if mg is not None:
                    skip.update(range(bi + 1, bi + 1 + used))
                    fire("s-masttitle", " | ".join(_cell_text(c) for row in mg["rows"][:2] for c in row)[:160])
                    out.append(mg)
                    continue
            if hconv(None, "mhmerge") and bi + 1 < len(blocks) and blocks[bi + 1]["t"] == "table":
                mg = _merge_label_row(b, blocks[bi + 1])
                if mg is None and hconv(None, "mastpre") and len(b["rows"]) > 1:
                    import copy as _cp
                    pre = merge_invisible_rows(merge_invisible_cells(merge_invisible_columns(_cp.deepcopy(b))))
                    if len(pre["rows"]) == 1:
                        mg = _merge_label_row(pre, blocks[bi + 1])
                if mg is not None:
                    skip.add(bi + 1)
                    fire("s-mastrow", " | ".join(_cell_text(c) for row in mg["rows"][:1] for c in row)[:160])
                    out.append(mg)
                    continue
            for c in [c for row in b["rows"] for c in row]:
                c["kids"] = degen_tables(c["kids"], nested=True)
            if not (b.get("slide_grid") and hconv(None, "slidekeep")):
                b = merge_invisible_rows(merge_invisible_cells(merge_invisible_columns(b)))
            ml = marker_column_list(b)
            if ml and len(ml) == 1 and ml[0].get("list") and ml[0]["list"]["marker"] in TOP_BULLETS and _FMT[0] in ("hwp", "hwpx") and hconv(None, "markrow1"):
                k = {x: v for x, v in ml[0].items() if x not in ("list", "in_cell")}
                k["text"] = ml[0]["list"]["marker"] + " " + k["text"].strip()
                fire("s-markrow1", k["text"][:80])
                out.append(k)
                continue
            if ml:
                fire("s-markcol", " | ".join(x["text"] for x in ml)[:160], items=len(ml))
                out.extend(ml)
                continue
            if hconv(None, "toctab") and _FMT[0] in ("docx", "doc", "odt", "rtf", "hwp", "hwpx"):
                tl = toc_table_lines(b)
                if tl:
                    fire("s-toctab", " | ".join(x["text"] for x in tl[:3])[:160], items=len(tl))
                    out.extend(tl)
                    continue
            cells = [c for row in b["rows"] for c in row]
            nr = len(b["rows"])
            nc = b.get("ncols") or max((c["c"] + c.get("cs", 1) for c in cells), default=1)
            full = [c for c in cells if _has_content(c)]
            per_row = collections.Counter(c["r"] for c in full)
            frame = bool(full) and max(per_row.values()) <= 1 and (not _form_like(b) or _lineless(b))
            if not full and nr >= 2 and nc >= 2:
                out.append(b)
                fire("s-emptygrid", "", shape="%dx%d" % (nr, nc))
                continue
            drawn = nr == 1 and (len(full) >= 3 or len(full) == 2 and all(len(_cell_text(c)) >= 20 for c in full)) and \
                all(c.get("bv") and any(c["bv"]) for c in full) and \
                not (sum(len(k.get("text", "")) for c in full for k in c["kids"] if k["t"] == "p") <= 120)
            _mastline = (hconv(None, "mastline") or hconv(None, "mastjoin")) and nr == 1 and len(full) >= 4 and \
                all(all(k["t"] == "p" for k in c["kids"]) for c in full) and \
                (not hconv(None, "mastjoin") or hconv(None, "mastjoin2") or hconv(None, "mastline") or
                 all(len(c["kids"]) == 1 and "\n" not in c["kids"][0].get("text", "") for c in full)) and \
                sum(len(k.get("text", "")) for c in full for k in c["kids"]) <= 160
            if not drawn and hconv(None, "rtffigrow") and _FMT[0] == "rtf" and nr == 1 and len(cells) >= 3 and full and \
                    any(k["t"] == "figure" for c in cells for k in c["kids"]) and all(c.get("bv") and all(c["bv"]) for c in cells):
                drawn = True
            if not drawn and hconv(None, "rowkeep4") and _FMT[0] == "hwp" and nr == 1 and len(full) >= 4 and \
                    not b.get("merged_invisible") and not _mastline:
                drawn = True
            if not drawn and hconv(None, "row1keep3") and _FMT[0] in ("docx", "doc") and nr == 1 and len(full) >= 3 and \
                    not b.get("merged_invisible") and all(len(c["kids"]) == 1 and c["kids"][0]["t"] == "p" for c in full):
                drawn = True
            if not drawn and nr == 1 and len(full) >= 2 and _FMT[0] == "hwpx" and hconv(None, "hwxrow1keep") and not _mastline and \
                    (len(full) - sum(all(k.get("small") for k in c["kids"]) for c in full) >= 3 or len(cells) >= 4) and \
                    not (len(full) == 2 and _rx102.fullmatch(_cell_text(full[0]))):
                drawn = True
            if not drawn and nr == 1 and (_FMT[0] == "html" and hconv(None, "htmlth1row") or _FMT[0] == "epub" and hconv(None, "epubth1row")) and len(full) >= 2 and any(c.get("header") for c in full) and not any(c.get("hrow") for c in full):
                drawn = True
            if not drawn and nr == 1 and _FMT[0] == "epub" and hconv(None, "epubrow2prose") and len(full) >= 2 and \
                    all(len(_rx30.sub("", " ".join(k.get("text", "") for k in c["kids"] if k["t"] == "p"))) >= 150 and all(k["t"] == "p" and not k.get("heading") for k in c["kids"]) for c in full):
                drawn = True
            if not drawn and nc == 1 and nr >= 2 and _FMT[0] == "epub" and hconv(None, "epub1colth") and any(c.get("header") for c in cells) and len(full) >= 2:
                drawn = True
            if not drawn and b.get("ruled") and hconv(None, "ruledtab") and len(full) >= 2 and (nr == 1 or nc == 1):
                drawn = True
            if not drawn and nc == 1 and not nested and _FMT[0] in ("docx", "doc", "odt", "rtf") and hconv(None, "ruledlist") and _ruled_list(b["rows"]):
                drawn = True
                fire("s-ruledlist", _cell_text(full[0])[:60], shape="%dx%d" % (nr, nc))
            if not drawn and nc == 1 and nr >= 2 and not nested and _FMT[0] in ("docx", "doc", "odt", "rtf") and hconv(None, "formbox") and _box_with_heads(b["rows"]):
                drawn = True
                fire("s-formbox", _cell_text(full[0])[:60], shape="%dx%d" % (nr, nc))
            if drawn:
                fire("s-row-keep", " | ".join(_cell_text(c) for c in full[:6]), shape="%dx%d" % (nr, nc))
                out.append(b)
                continue
            if b.get("slide_grid") and hconv(None, "slidegrid") and len(cells) > 1 and full and \
                    (nr >= 3 or max(per_row.values()) >= 2):
                fire("s-slidegrid", " | ".join(_cell_text(c) for c in full[:6]), shape="%dx%d" % (nr, nc))
                out.append(b)
                continue
            if hconv(None, "captab") and len(full) == 1 and _FMT[0] in ("docx", "doc", "odt", "rtf") and \
                    len([k for k in full[0]["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())]) == 1 and \
                    _rx103.match(_cell_text(full[0])) and len(_cell_text(full[0])) <= 150:
                _k1 = [k for k in full[0]["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())][0]
                if hconv(None, "tabpart") and nr == 1 and nc == 1 and _k1["t"] == "p" and full[0].get("shade") and _band_visible(full[0], _k1) and _banner_bold(full[0], _k1) and not _k1.get("list"):
                    _k1 = dict(_k1, _banner=True, text=_cell_text(full[0]))
                    fire("s-captab-band", _k1["text"][:80])
                    out.append(_k1)
                    continue
                fire("s-captab", _cell_text(full[0])[:80], shape="%dx%d" % (nr, nc))
                out.append(b)
                continue
            if len(cells) == 1 or nr == 1 or nc == 1 or frame or not full:
                _bn = None
                if hconv(None, "bandnote") and nr == 1 and len(full) == 2 and not nested and _FMT[0] in ("hwp", "hwpx"):
                    _bn = hwpband.with_note(*[[k for k in c["kids"] if k["t"] != "p" or (k.get("text") or "").strip()] for c in sorted(full, key=lambda c: c["c"])])
                    if _bn:
                        full = sorted(full, key=lambda c: c["c"])
                        full = [dict(full[0], kids=[k for k in full[0]["kids"] if k["t"] == "p" and k["text"].strip()]), dict(full[1], kids=[_bn[1]])]
                kids = [k for c in sorted(full, key=lambda c: (c["r"], c["c"])) for k in c["kids"]]
                kind = "frame" if frame and nr > 1 and nc > 1 else "table%dx%d" % (nr, nc)
                _mj = hconv(None, "mastjoin") and _FMT[0] in ("hwp", "hwpx") and nr == 1 and len(full) >= 4 and \
                    all(k["t"] == "p" for c in full for k in c["kids"]) and \
                    sum(len(k.get("text", "")) for c in full for k in c["kids"]) <= 160 and \
                    (hconv(None, "mastjoin2") or all(len(c["kids"]) == 1 and "\n" not in c["kids"][0].get("text", "") for c in full))
                if _mj or nr == 1 and len(full) > 1 and all(len(c["kids"]) == 1 and c["kids"][0]["t"] == "p" and
                                                      "\n" not in c["kids"][0].get("text", "") for c in full) \
                        and sum(len(c["kids"][0].get("text", "")) for c in full) <= 120:
                    p0 = dict(full[0]["kids"][0])
                    _mj2 = _mj and not all(len(c["kids"]) == 1 and "\n" not in c["kids"][0].get("text", "") for c in full)
                    if _mj:
                        p0["text"] = " ".join(_rx30.sub(" ", k.get("text", "")).strip() for c in full for k in c["kids"]
                                              if k.get("text", "").strip())
                        full = [dict(c, kids=[dict(c["kids"][0], text=" ".join(k.get("text", "") for k in c["kids"]))])
                                for c in full]
                    else:
                        p0["text"] = " ".join(c["kids"][0]["text"].strip() for c in full)
                    p0.pop("list", None)
                    sts = [c["kids"][0].get("style") or {} for c in full]
                    big = max(sts, key=lambda x: (x.get("size", 0), bool(x.get("bold"))))
                    p0["style"] = dict(big, bold=(all(x.get("bold") for x in sts) if hconv(None, "row1bold") and _FMT[0] in ("docx", "doc", "odt", "rtf") else any(x.get("bold") for x in sts)))
                    p0["banner"] = True
                    if _mj and (_FMT[0] == "hwp" or _mj2):
                        small = min(sts, key=lambda x: (x.get("size", 0), bool(x.get("bold"))))
                        p0["style"] = dict(small, bold=False)
                        p0.pop("banner", None)
                    if _mj:
                        p0["masthead"] = True
                    kids = [p0]
                    kind = "row1"
                elif nr == 1 and len(kids) == 1 and kids[0]["t"] == "p" and b.get("merged_invisible"):
                    kids = [dict(kids[0], banner=True)]
                    kind = "row1"
                if hconv(None, "degband") and not nested and nc == 1 and nr >= 2 and _FMT[0] in ("docx", "odt", "rtf") and kind.startswith("table") and full and full[0]["r"] == 0:
                    _c0 = full[0]
                    _k0 = [k for k in _c0["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())]
                    if len(_k0) == 1 and _k0[0]["t"] == "p" and _c0.get("shade") and _band_visible(_c0, _k0[0]) and _banner_bold(_c0, _k0[0]) \
                            and not _k0[0].get("list") and len((_k0[0].get("text") or "").strip()) <= 100 and "\n" not in (_k0[0].get("text") or "").strip():
                        kids = [dict(k, _banner=True, _degband=True, style=dict(k.get("style") or {}, bold=True)) if k is _k0[0] else k for k in kids]
                        fire("s-degband", (_k0[0].get("text") or "")[:80])
                if nr == 1 and not nested and _FMT[0] in ("hwp", "hwpx") and hconv(None, "bands"):
                    _band_class(kids, full, kind)
                if _bn:
                    fire("s-bandnote", _bn[1]["text"][:80])
                    kids = _bn[0] + kids + _bn[2]
                fire("s-degen" if kind not in ("frame", "row1") else ("s-frame" if kind == "frame" else "s-row1"),
                     " | ".join(_cell_text(c) for c in full[:6]), kind=kind, shape="%dx%d" % (nr, nc))
                out.append({"t": "box", "kids": kids, "page": b.get("page"), "from": kind,
                            "caption": b.get("caption")})
                continue
        elif b["t"] == "box":
            b["kids"] = degen_tables(b["kids"])
        out.append(b)
    return out


def _box_with_heads(rows):
    cells = [c for r in rows for c in r]
    if len(cells) != len(rows) or any(not c.get("bv") or not all(c["bv"]) for c in cells):
        return False
    fills = [_light_fill(c.get("fill") or c.get("shade")) for c in cells]
    if fills[0] is not True or any(f is False for f in fills):
        return False
    heads = [c for c, f in zip(cells, fills) if f]
    return all(len([k for k in c["kids"] if k["t"] != "p" or (k.get("text") or "").strip()]) == 1 and len(_cell_text(c).strip()) <= 150 for c in heads) and \
        any(_has_content(c) for c, f in zip(cells, fills) if f is None)


def _light_fill(v):
    v = str(v or "").lstrip("#").lower()
    if len(v) != 6 or v == "ffffff":
        return None
    try:
        r, g, b = (int(v[i:i + 2], 16) for i in (0, 2, 4))
    except ValueError:
        return None
    return 0.299 * r + 0.587 * g + 0.114 * b > 150


def _ruled_list(rows):
    cells = [c for r in rows for c in r]
    if len(rows) < 4 or len(cells) != len(rows) or any(not c.get("bv") or not c["bv"][0] or not c["bv"][1] for c in cells):
        return False
    if not cells[0]["bv"][2] or not cells[-1]["bv"][3] or not all(a["bv"][3] or b["bv"][2] for a, b in zip(cells, cells[1:])):
        return False
    kids = [[k for k in c["kids"] if k["t"] != "p" or (k.get("text") or "").strip()] for c in cells]
    if any(k["t"] != "p" for x in kids for k in x) or len(kids[0]) != 1 or {len(x) for x in kids[1:]} not in ({0}, {1}):
        return False
    return len({(c.get("fill"), bool(c.get("shade")), bool(x) and bool((x[0].get("style") or {}).get("bold"))) for c, x in zip(cells[1:], kids[1:])}) == 1


def _lineless(t):
    cells = [c for row in t["rows"] for c in row]
    return hconv(None, "undrawn") and not any(any(c.get("bv") or ()) or c.get("fill") or c.get("shade") for c in cells) and \
        (_FMT[0] in ("docx", "doc") or all(c.get("bv") is not None for c in cells))


def _form_like(t):
    rows_with = form = single = 0
    for row in t["rows"]:
        row = sorted(row, key=lambda c: c["c"])
        idx = [i for i, c in enumerate(row) if _has_content(c)]
        if len(idx) != 1:
            continue
        rows_with += 1
        if len(row) == 1:
            single += 1
        i = idx[0]
        if i == 0 and len(row) > 1:
            form += 1
    if rows_with > 0 and form >= max(1, rows_with / 2):
        return True
    return hconv(None, "formbanner") and form >= 3 and form >= max(1, (rows_with - single) / 2)


def _has_content(cell):
    for k in cell.get("kids", []):
        if k["t"] == "p" and k.get("text", "").strip() and k.get("role") not in ("comment",):
            return True
        if k["t"] in ("table", "figure", "eq"):
            return True
        if k["t"] == "box" and _has_content(k):
            return True
    return False


def _tph_ok(b, text):
    if _FMT[0] != "pptx" or not b.get("slide_title") or b.get("implicit_title"):
        return False
    t = text.strip()
    if not t or len(t) > 400 or "\n" in t or _rx104.search(t) or _rx105.match(t):
        return False
    if _rx106.search(t) or not _rx71.search(t):
        return False
    return True


def _ulsub_ok(b, text):
    t = " ".join((text or "").split())
    return bool((b.get("style") or {}).get("underline")) and not b.get("list") and not b.get("links") and \
        not t.endswith((":", "\uff1a")) and not _rx107.search(t)


_SECDOT_RE = _rx108


def _secdot(t):
    if not hconv(None, "rtfsecdot"):
        return False
    m = _SECDOT_RE.fullmatch(t)
    if not m:
        return False
    w = [x for x in m.group(1).split() if len(x) > 3]
    return len(m.group(1).split()) <= 9 and bool(w) and sum(1 for x in w if x[0].isupper()) >= 0.6 * len(w)


def _is_heading_text(text, maxlen=80, sent_ok=False):
    t = text.strip()
    if not t or len(t) > maxlen or "\n" in t.strip():
        return False
    if _rx109.search(t):
        return False
    if len(t) > 30 and (SENT_END.search(t) or NOMINAL_STMT.search(t)) and not sent_ok and not (_FMT[0] == "rtf" and _secdot(t)):
        return False
    if _rx110.fullmatch(t):
        return False
    if KV_RE.match(t) and not ATTACH_RE.match(t) and not (_r7("wordlabel") and titlekin.count_label(t)):
        return False
    if PHONE_RE.search(t):
        return False
    if not _rx111.search(t):
        return False
    return True


def _auth_ok(t):
    t = _rx30.sub(" ", t or "").strip()
    return 0 < len(t) <= 300 and _rx111.search(t) is not None


def _outkv2_ok(t):
    t = t.strip()
    m = _rx112.match(t)
    if not m or len(t) > 100 or len(m.group(1)) < 12 or len(m.group(1).split()) < 2:
        return False
    return _is_heading_text(t.replace(":", " -", 1).replace("：", " -", 1), 100, sent_ok=True)


ATT_TAG_RE = _rx113
ATTACH_RE = _rx114
TOP_BULLETS = "□■◆◇▣❏❑◼◻"
_MSENT_RE = re.compile("^\\s*[" + TOP_BULLETS + "○●◎❍\U000F02B0-\U000F02BF\u2460-\u2473\u2776-\u277F\u278A-\u2793]\\s*(.*\\S)\\s*$")
KV_RE = _rx115
PHONE_RE = _rx116
UNIT_KV_RE = _rx117


TITLE_LABEL_RE = _rx118


def _next_is_table(seq, i):
    j = i + 1
    while j < len(seq) and seq[j]["t"] == "p" and not seq[j].get("text", "").strip():
        j += 1
    return j < len(seq) and seq[j]["t"] in ("table", "multi")


def _arrow_led(t):
    import unicodedata
    c = t.lstrip()[:1]
    n = unicodedata.name(c, "") if c else ""
    return "ARROW" in n or "POINTING INDEX" in n and bool(hconv(None, "handled"))
_KV_NEST = _rx119


def _bhead_kv(rest, cfg):
    if not BHEAD_KV.search(rest):
        return False
    if not hconv(cfg, "kvparen") or _rx120.match(rest):
        return True
    if BHEAD_KV.search(_KV_NEST.sub(" ", rest)):
        return True
    return bool(_rx121.search(rest))


_BRKLEAD_RE = _rx122
_BRKLEAD_TOPIC = _rx123
_BRKLEAD_NOT = _rx124


def _label_colon(rest):
    r = _rx125.sub("", rest).strip()
    return bool(_rx126.match(r))


def _kv_nested(rest, cfg):
    return bool(hconv(cfg, "kvparen") and BHEAD_KV.search(rest) and not _bhead_kv(rest, cfg))


BHEAD_KV = _rx127


def _seq(blocks):
    for b in blocks:
        if b["t"] == "box":
            yield from _seq(b["kids"])
        else:
            yield b


_DECL = [False]
_HM2 = [False]


_TS = [False]
_CO = [False]


def _letter_spaced(t):
    tk = t.split()
    return len(tk) >= 4 and all(len(x) == 1 and x.isalpha() for x in tk)


def _opening_pair(out, a, b):
    if any(x["t"] == "p" and x.get("text", "").strip() for x in out[:-1]):
        return False
    pa, pb = a.get("pinfo") or {}, b.get("pinfo") or {}
    return len(b["text"]) <= 60 and pa.get("align") == pb.get("align") and pa.get("style_name") == pb.get("style_name") and pa.get("auto") == pb.get("auto") \
        and not (a.get("hinfo") or b.get("hinfo")) and a.get("pinfo") is not None


def _lax_pair_ok(ta, tb):
    a, b = ta.strip(), tb.strip()
    if num_family(a) or num_family(b) or NOTE_RE.match(a) or NOTE_RE.match(b) or _rx128.match(b):
        return False
    if _rx129.search(a) or _rx129.search(b):
        return False
    ch = _rx32.sub("", a)
    return not ch or sum(c.isdigit() for c in ch) / len(ch) < 0.4


def _second_copies(keys):
    n, cut = len(keys), None
    while cut != n:
        cut = n
        for p in range(2, cut // 2 + 1):
            i = cut - p
            while i > 0 and keys[i - 1] == keys[i - 1 + p]:
                i -= 1
            if cut - i >= 2 * p:
                n = min(n, i + p)
    return set(range(n, len(keys)))


def _box_repeats(blocks):
    for b in blocks:
        if b["t"] != "box":
            continue
        if _r7("boxcopies"):
            run, drop = [], set()
            for k in b["kids"] + [{"t": "end"}]:
                if k["t"] == "p" and k.get("_authlv") and (k.get("text") or "").strip():
                    run.append(k)
                elif k["t"] != "p" or (k.get("text") or "").strip():
                    drop.update(id(run[i]) for i in _second_copies([(x["_authlv"], x["text"].strip()) for x in run]))
                    run = []
            if drop:
                fire("s-boxcopies", next(k["text"] for k in b["kids"] if id(k) in drop)[:60], n=len(drop))
                b["kids"] = [k for k in b["kids"] if id(k) not in drop]
        kids = []
        for k in b["kids"]:
            p = kids[-1] if kids else None
            if p is not None and k["t"] == "p" and p["t"] == "p" and k.get("_authlv") and k["_authlv"] == p.get("_authlv") and re.search(r"[^\W\d_]", k.get("text") or "") and (k.get("text") or "").strip() == (p.get("text") or "").strip():
                fire("s-boxrepeat", k["text"][:60])
                continue
            kids.append(k)
        b["kids"] = kids
        _box_repeats(kids)


def _r7(name):
    return _FMT[0] in ("docx", "doc", "rtf", "odt", "hwp", "hwpx") and hconv(None, name)


def _join_dash_wrap(bl):
    out = []
    for b in bl:
        if b["t"] == "box":
            b["kids"] = _join_dash_wrap(b["kids"])
        elif b["t"] == "table":
            for row in b["rows"]:
                for c in row:
                    c["kids"] = _join_dash_wrap(c["kids"])
        a = out[-1] if out else None
        if a is not None and b["t"] == a["t"] == "p" and b.get("role", "paragraph") == a.get("role", "paragraph") == "paragraph" and not b.get("list") and not (a.get("list") or {}).get("ordered"):
            ta, tb = (a.get("text") or "").strip(), (b.get("text") or "").strip()
            mark = (a["list"].get("marker") or "")[:1] if a.get("list") else ta[:1]
            sa, sb = a.get("style") or {}, b.get("style") or {}
            if mark in ("-", "\u2013", "\u2014") and _DASH_CLOSE.search(tb) and not _DASH_CLOSE.search(ta) and (a.get("list") or _DASH_OPEN.match(ta)) and len(ta) + len(tb) <= 200 \
                    and not BULLET_RE.match(tb) and not re.match(r"\W?(?:\d{1,3}|\w)[.)]\s", tb) and not NOTE_RE.match(tb) and not SENT_END.search(ta) and "\t" not in ta + tb \
                    and 0.7 * sa.get("size", 0) <= sb.get("size", 0) < sa.get("size", 0) + 0.3 and bool(sa.get("bold")) == bool(sb.get("bold")):
                a["text"] = a["text"].rstrip() + " " + tb
                fire("s-dashwrap", a["text"][:80])
                continue
        out.append(b)
    for b in out if hconv(None, "dashframe") else ():
        ls, t = b.get("list") or {}, (b.get("text") or "").strip()
        mark = (ls.get("marker") or "").strip()
        if ls and not ls.get("ordered") and mark in ("-", "\u2013", "\u2014") and len(t) <= 200 and "\n" not in t and re.search(r"\S\s+%s$" % mark, t) and not re.search(r"\s%s\s" % mark, t[:-2]):
            b["text"] = mark + " " + t
            del b["list"]
            fire("s-dashframe", b["text"][:80])
    return out


_NUMROW = re.compile(r"[^\d]{1,40}(?:\s+(?:[\u00a3$\u20ac(+\u2212-]{0,2}\d[\d,]*(?:\.\d+)?[%)]{0,2}|\*+|[-\u2013]|n/a)){3,}$", re.I)
_DASH_OPEN = re.compile(r"[-\u2013\u2014]\s*[^\W\d_]|[-\u2013\u2014]\s+\S")
_DASH_CLOSE = re.compile(r"\S\s+[-\u2013\u2014]$|[^\W\d_)\]][-\u2013\u2014]$")
_ELLIPSIS_END = re.compile(r"(?:\.{2,}|\u2026|\u22ef)\s*$")


def contents_title(t):
    from .lookrank import _CONTENTS
    return _r7("titletoc") and _CONTENTS.match((t or "").strip()) is not None


_TITLE_STYLE = re.compile(r"^(?!.*sub)title(?!.*sub)", re.I)


def _title_pair(a, b):
    x, y = a.get("pinfo") or {}, b.get("pinfo") or {}
    sa, sb = a.get("style") or {}, b.get("style") or {}
    return bool(_TITLE_STYLE.match(x.get("style_name") or "")) and x.get("style_name") == y.get("style_name") and sa.get("size") == sb.get("size") and \
        bool(sa.get("bold")) == bool(sb.get("bold")) and not a.get("list") and not b.get("list") and bool(a["text"].strip()) and bool(b["text"].strip()) and \
        not SENT_END.search(a["text"]) and a["text"].rstrip()[-1] not in ":\uff1a" and len(a["text"]) + len(b["text"]) <= 100 and not (b.get("gap") or 0)


def _title_run(a, b, body_sz):
    x, y = a.get("pinfo") or {}, b.get("pinfo") or {}
    sa, sb = a.get("style") or {}, b.get("style") or {}
    runs = x.get("rsegs") or []
    return x.get("align") == "CENTER" == y.get("align") and len(runs) > 1 and abs(runs[-1][1] - (sb.get("size") or 0)) < 0.3 and \
        0.3 <= (sa.get("size") or 0) - (sb.get("size") or 0) <= 1.5 and (sb.get("size") or 0) >= 1.3 * body_sz and sa.get("font") == sb.get("font") and \
        bool(sa.get("bold")) == bool(sb.get("bold")) and not a.get("list") and not b.get("list") and not BULLET_RE.match(b["text"]) and \
        not SENT_END.search(a["text"]) and len(a["text"]) + len(b["text"]) <= 100


def _merge_title_lines(bl, body_sz, in_box=False):
    out = []
    for b in bl:
        if b["t"] == "box":
            b["kids"] = _merge_title_lines(b["kids"], body_sz, in_box=len(b["kids"]) <= 4)
        if out and b["t"] == "p" and out[-1]["t"] == "p" and b.get("role", "paragraph") == "paragraph" and \
                out[-1].get("role", "paragraph") == "paragraph" and not (_DECL[0] and not out[-1].get("_authlv") and not b.get("_authlv")):
            a = out[-1]
            if _CO[0] and _letter_spaced(a["text"].strip()) and _letter_spaced(b["text"].strip()) and "\n" not in a["text"].strip() \
                    and "\n" not in b["text"].strip():
                a["_cover"] = b["_cover"] = True
                fire("s-coverorg", a["text"])
                out.append(b)
                continue
            sa, sb = a.get("style") or {}, b.get("style") or {}
            if _FMT[0] == "odt" and hconv(None, "title2p") and not any(x["t"] == "p" and x.get("text", "").strip() and (x.get("style") or {}).get("size", 0) >= sa.get("size", 0) - 1 for x in out[:-1])                     and len(out) < 40 and sa.get("size", 0) >= 1.3 * body_sz and t2p_ok(a["text"], b["text"]) and a.get("outline") is None and b.get("outline") is None and a.get("inh_outline") is None and b.get("inh_outline") is None:
                out.append(b)
                continue
            lax = _TS[0] and ((in_box and _FMT[0] in ("hwp", "hwpx")) or (_HM2[0] and _opening_pair(out, a, b))) and \
                sa.get("size", 0) >= body_sz + 1.5 and _lax_pair_ok(a["text"], b["text"])
            if hconv(None, "titlepair") and _title_pair(a, b):
                a["text"] = a["text"].rstrip() + " " + b["text"].lstrip()
                a["merged_lines"] = a.get("merged_lines", 1) + 1
                fire("s-titlepair", a["text"])
                continue
            if in_box and hconv(None, "titlerun") and _title_run(a, b, body_sz):
                a["text"] = a["text"].rstrip() + " " + b["text"].lstrip()
                a["merged_lines"] = a.get("merged_lines", 1) + 1
                fire("s-titlerun", a["text"])
                continue
            ell = _r7("titleell") and _ELLIPSIS_END.search(a["text"]) is not None
            if sa.get("size", 0) >= (1.1 if lax else 1.3) * body_sz and abs(sa.get("size", 0) - sb.get("size", 0)) < 0.3 and \
                    (ell or bool(sa.get("bold")) == bool(sb.get("bold"))) and not a.get("list") and not b.get("list") and \
                    (ell or not SENT_END.search(a["text"].rstrip("!?")) or (in_box and _FMT[0] in ("hwp", "hwpx") and hconv(None, "titlesent") and sa.get("size", 0) >= 1.3 * body_sz)) and len(a["text"]) + len(b["text"]) <= 100 and \
                    not BULLET_RE.match(b["text"]) and not ATTACH_RE.match(b["text"]) and not b.get("_nomerge") and not contents_title(b["text"]) and \
                    not (_r7("coverlines") and (b.get("gap") or 0) >= 2) and \
                    not (hconv(None, "hmergeenum") and ENUM_RE.match(b["text"])) and \
                    not (hconv(None, "hmergenum") and _FMT[0] in ("hwp", "hwpx") and hwplevel.section_number(b["text"])) and \
                    not (hconv(None, "hmergecirc") and _FMT[0] in ("hwp", "hwpx") and _CIRC_ENUM.match(b["text"])) and \
                    not (hconv(None, "hwpmast2") and _FMT[0] in ("hwp", "hwpx") and _rx130.match(b["text"])) and \
                    (in_box or ((a.get("pinfo") or {}).get("align") == "CENTER" and (b.get("pinfo") or {}).get("align") == "CENTER")
                     or (_HM2[0] and _opening_pair(out, a, b)) or ell):
                a["text"] = a["text"].rstrip() + " " + b["text"].lstrip()
                a["merged_lines"] = a.get("merged_lines", 1) + 1
                fire("s-hmerge", a["text"])
                continue
        out.append(b)
    return out


def _bullet_ranks(seq):
    info = {}
    for i, b in enumerate(seq):
        if b["t"] != "p":
            continue
        m = BULLET_RE.match(b.get("text", ""))
        if m:
            mk = m.group(1)
            left = (b.get("pinfo") or {}).get("left", 0)
            if mk not in info:
                info[mk] = [left, i]
            else:
                info[mk][0] = min(info[mk][0], left)
    order = sorted(info, key=lambda k: (info[k][0], info[k][1]))
    return {k: r for r, k in enumerate(order)}


_NORM_W = _rx131
_NORM_MEMO = {}


_CN_SNAP = [None, None, None]


def _count_norm(paras, key, cap):
    if cap >= 1:
        texts = list(map(dict.get, paras, _itertools.repeat("text"), _itertools.repeat("")))
        flags = list(map(dict.get, paras, _itertools.repeat("_tocnest")))
        s = _CN_SNAP
        if s[0] is not None and s[0] == texts and s[1] == flags:
            return min(s[2].get(key, 0), cap)
        cnt = {}
        for t, f in zip(texts, flags):
            if f:
                continue
            if t.__class__ is not str:
                break
            v = _NORM_MEMO.get(t)
            if v is None:
                v = _NORM_MEMO[t] = _NORM_W.sub("", t).lower()
            cnt[v] = cnt.get(v, 0) + 1
        else:
            s[0], s[1], s[2] = texts, flags, cnt
            return min(cnt.get(key, 0), cap)
    return _count_norm0(paras, key, cap)


def _count_norm0(paras, key, cap):
    n = 0
    for x in paras:
        if x.get("_tocnest"):
            continue
        t = x.get("text", "")
        v = _NORM_MEMO.get(t)
        if v is None:
            v = _NORM_MEMO[t] = _NORM_W.sub("", t).lower()
        if v == key:
            n += 1
            if n >= cap:
                break
    return n


def _att_divider(seq, i, one):
    m = _rx132.match(one)
    if not m:
        return False
    pg = seq[i].get("page")
    if pg is None:
        return False
    only_fig = True
    for x in seq[i + 1:]:
        if x["t"] == "p" and not x.get("text", "").strip():
            continue
        if x.get("page") is None:
            return False
        if x["page"] == pg:
            if x["t"] != "figure":
                only_fig = False
            continue
        if x["page"] < pg:
            return False
        if x["t"] == "p":
            nt = x.get("text", "")
        elif x["t"] == "table" and x.get("rows"):
            nt = " ".join(_cell_text(c) for c in x["rows"][0])
        else:
            return False
        nt = _rx58.sub(" ", nt).strip()
        if ATTACH_RE.match(nt) is None:
            return False
        norm = lambda t: _rx133.sub("", t)
        t1 = norm(m.group(2))
        return only_fig or (len(t1) >= 6 and t1 in norm(nt))
    return False


def _att_listcont(seq, i, one):
    m = _rx134.match(one)
    if not m or int(m.group(1)) < 2:
        return False
    want = int(m.group(1)) - 1
    for x in reversed(seq[:i]):
        if x["t"] == "p" and not x.get("text", "").strip():
            continue
        if x["t"] != "p":
            return False
        t = _rx58.sub(" ", x.get("text", "")).strip()
        m2 = _rx135.match(t)
        if m2:
            return int(m2.group(2)) == want
        m3 = _rx134.match(t)
        if m3 and int(m3.group(1)) == want and want >= 2:
            want -= 1
            continue
        return False
    return False


_TOC_HEAD = _rx136
_TOC_ENTRY = _rx137


def _toc_group(seq, i):
    nxt = next((x for x in seq[i + 1:i + 6] if x["t"] == "p" and x.get("text", "").strip()), None)
    if nxt is None or not _TOC_ENTRY.match(nxt.get("text", "").strip()):
        return False
    n = 0
    for x in reversed(seq[:i]):
        if x["t"] != "p":
            return False
        t = (x.get("text") or "").strip()
        if not t:
            continue
        if _TOC_HEAD.match(t):
            return True
        n += 1
        if n > 40 or not (_TOC_ENTRY.match(t) or ANGLE_T_RE.match(t.lstrip("- "))):
            return False
    return False


def _sumbox_run(seq, i, mk, cands):
    j, n = i - 1, 0
    while j >= 0:
        x = seq[j]
        if x["t"] == "p" and not x.get("text", "").strip():
            j -= 1
            continue
        m = BULLET_RE.match(x.get("text", "")) if x["t"] == "p" else None
        if m and m.group(1) == mk:
            n += 1
            j -= 1
            continue
        break
    if n < 1 or j < 0 or not cands:
        return False
    return cands[-1] is seq[j] and cands[-1]["hinfo"]["src"] in ("style", "bold")


_NOTE_SUB = _rx138


def _in_note_block(seq, i):
    def kind(x):
        if x["t"] != "p":
            return "stop"
        t = (x.get("text") or "").strip()
        if not t:
            return "skip"
        if x.get("hinfo") or x.get("outline"):
            return "stop"
        m = BULLET_RE.match(t)
        if m and m.group(1) in TOP_BULLETS:
            return "top"
        if m and m.group(1) == "※":
            return "note"
        if m and not _NOTE_SUB.match(t):
            return "stop"
        if not m and _rx139.match(t):
            return "stop"
        return "sub"
    j, n = i - 1, 0
    while j >= 0 and n < 400:
        k = kind(seq[j])
        if k == "skip":
            j -= 1
            continue
        n += 1
        if k == "note":
            break
        if k == "stop":
            return False
        j -= 1
    else:
        return False
    if j < 0:
        return False
    lt = (seq[j].get("text") or "").strip()
    body = BULLET_RE.sub("", lt, count=1)
    if SENT_END.search(lt) or len(body) > 30 or _rx140.search(body):
        return False
    tops, q = 0, j + 1
    while q < len(seq) and q - j < 400:
        k = kind(seq[q])
        if k == "top":
            tops += 1
        elif k in ("stop", "note"):
            break
        q += 1
    return tops >= 2


def _lstparent_dec(seq, i, one, b):
    m = _rx141.match(one)
    if not m or b.get("outline") or b.get("list") or b.get("in_cell") or b.get("inh_outline") or b.get("title_style"):
        return False
    n = int(m.group(1))
    nx = _next_content(seq, i)
    if nx is None or nx["t"] != "p" or nx.get("outline"):
        return False
    nt = (nx.get("text") or "").strip()
    kids = bool(nx.get("list")) or re.match(r"^%d\.\d{1,3}(?![\d.])" % n, nt) is not None or \
        (BULLET_RE.match(nx.get("text") or "") is not None and (nx.get("text") or "")[:1] in " \t")
    if not kids:
        return False
    for x in seq[i + 1:]:
        if x["t"] == "p" and re.match(r"^\s*%d\.\s*\S" % (n + 1), x.get("text") or ""):
            if not x.get("outline") and not (x.get("style") or {}).get("bold"):
                return True
            break
    chain = re.compile(r"^\s*%d\.(?!\d)" % (n - 1)) if hconv(None, "lpchain") else None
    for x in seq[:i]:
        if x["t"] == "p" and (x.get("_lp") or (isinstance(x.get("list"), dict) and x["list"].get("ordered") and x["list"].get("level") == 0)) and \
                (chain is None or chain.match(x["list"].get("marker") or "" if isinstance(x.get("list"), dict) and x["list"].get("explicit") else x.get("text") or "")):
            return True
    return False


_TYPP_RE = [("dash", _rx142), ("dot", _rx143),
            ("rpar", _rx144), ("par", _rx145)]


def _typparent(bl):
    def typed(b):
        if b["t"] != "p" or b.get("role", "paragraph") != "paragraph" or b.get("outline") or b.get("in_cell") or b.get("pre"):
            return None
        li = b.get("list")
        if li and (li.get("explicit") or li.get("note") or not li.get("ordered")):
            return None
        for kd, rx in _TYPP_RE:
            m = rx.match(b.get("text") or "")
            if m:
                return kd, int(m.group(1))
        return None

    def decl(b):
        li = b.get("list") if b["t"] == "p" else None
        return bool(li and li.get("explicit") and not li.get("note") and b.get("role", "paragraph") == "paragraph")

    n = len(bl)
    items = []
    for i, b in enumerate(bl):
        if b["t"] == "p" and not (b.get("text") or "").strip():
            continue
        ty = typed(b)
        if ty:
            items.append((i,) + ty)
    chains, cur, sec_prev = [], [], -1
    for it in items:
        i, kd, num = it
        brk = any(x["t"] == "p" and (x.get("outline") or x.get("role") == "heading") for x in bl[sec_prev + 1:i]) if sec_prev >= 0 else False
        if cur and (brk or kd != cur[-1][1] or num != cur[-1][2] + 1):
            chains.append(cur)
            cur = []
        cur.append(it)
        sec_prev = i
    if cur:
        chains.append(cur)
    plan = []
    for ch in chains:
        if len(ch) < 2:
            continue
        kids = {}
        for k, (i, kd, num) in enumerate(ch):
            end = ch[k + 1][0] if k + 1 < len(ch) else n
            grp = []
            for j in range(i + 1, end):
                b = bl[j]
                if b["t"] == "p" and not (b.get("text") or "").strip():
                    continue
                if decl(b):
                    grp.append(b)
                else:
                    break
            pl = (bl[i].get("pinfo") or {}).get("left", 0)
            if grp and all((g.get("pinfo") or {}).get("left", 0) > pl for g in grp):
                kids[i] = grp
        plan.append((ch, kids))
    kinds = {ch[0][1] for ch, kids in plan if kids}
    for ch, kids in plan:
        if not kids and not (hconv(None, "typparent2") and ch[0][1] in kinds):
            continue
        for i, kd, num in ch:
            b = bl[i]
            if not b.get("list"):
                if kd == "dash":
                    b["text"] = _rx146.sub(r"\1. ", b["text"], count=1)
                b["list"] = {"level": 0, "ordered": True, "marker": "%d." % num}
            fire("s-typparent", b.get("text", "")[:40], kids=len(kids.get(i, ())))
            g = kids.get(i)
            if g:
                mn = min(x["list"].get("level", 0) for x in g)
                for x in g:
                    x["list"]["level"] = min(b["list"].get("level", 0) + 1 + x["list"].get("level", 0) - mn, 5)


def _repeat_title(seq, i):
    key = _rx131.sub("", seq[i].get("text", "")).lower()
    if not key or seq[i].get("list") or seq[i].get("cols") or seq[i]["text"].rstrip()[-1] in ":\uff1a":
        return False
    n, between = 0, True
    for k, x in enumerate(seq):
        if x["t"] != "p" or not (x.get("style") or {}).get("bold"):
            continue
        if _rx131.sub("", x.get("text", "")).lower() != key:
            between = True
            continue
        nx = _next_content(seq, k)
        if not between or nx is None or nx["t"] != "p" or len(nx.get("text", "").strip()) < 60 and not nx.get("list"):
            return False
        n, between = n + 1, False
    if n < (2 if (seq[i].get("style") or {}).get("underline") else 3):
        return False
    fire("s-hrepeatsub", seq[i]["text"][:60], n=n)
    return True


def repeated_parts(heads, norm):
    at = {}
    for n, b in enumerate(heads):
        at.setdefault(norm(b.get("text")), []).append(n)
    return {k for k, v in at.items() if len(v) >= 2 and sum(q - p > 1 for p, q in zip(v, v[1:])) >= 0.8 * (len(v) - 1)}


def _next_content(seq, i):
    return next((x for x in seq[i + 1:] if not (x["t"] == "p" and not x.get("text", "").strip())), None)


def _tbl_sizes_le(t, lim):
    szs = [(k.get("style") or {}).get("size") for row in t.get("rows", []) for c in row for k in c.get("kids", []) if k["t"] == "p" and (k.get("text") or "").strip()]
    return bool(szs) and all(x is not None and x <= lim for x in szs)


def _empty_after(seq, i):
    nx = _next_content(seq, i)
    if nx is None:
        return True
    if nx["t"] != "table":
        return False
    cells = [c for row in nx.get("rows", []) for c in row]
    if not cells or any((_cell_text(c) or "").strip() or any(k["t"] != "p" for k in c.get("kids", [])) for c in cells):
        return False
    n2 = _next_content(seq, seq.index(nx))
    return n2 is None or n2["t"] == "table" or (n2["t"] == "p" and bool((n2.get("style") or {}).get("bold")))


def _angle_tag(seq, i, sz, body_sz):
    if any(not (x["t"] == "p" and not x.get("text", "").strip()) for x in seq[:i]):
        return False
    nx = _next_content(seq, i)
    if not nx or nx["t"] != "p" or ANGLE_T_RE.match(_rx58.sub(" ", nx.get("text", "")).strip()):
        return False
    return (nx.get("style") or {}).get("size", body_sz) > sz * 1.05


def _bold_run(seq, i, body_bold, body_sz):
    sz0 = (seq[i].get("style") or {}).get("size", body_sz)

    def bold(x):
        st = x.get("style") or {}
        if not (x["t"] == "p" and bool(st.get("bold")) and not body_bold and abs(st.get("size", body_sz) - sz0) < 0.3):
            return False
        if hconv(None, "brunlbl") and len(_rx30.sub(" ", x.get("text", "")).strip()) > 80:
            return False
        if _r7("brunface") and (bool(st.get("underline")) != bool((seq[i].get("style") or {}).get("underline")) or x.get("_authlv") and not seq[i].get("_authlv")):
            return False
        if _FMT[0] == "rtf" and hconv(None, "rtfboldalign") and (x.get("pinfo") or {}).get("align") != (seq[i].get("pinfo") or {}).get("align"):
            return False
        if _FMT[0] == "rtf" and hconv(None, "rtfboldcolon") and (x.get("text", "").rstrip().endswith(":") and not seq[i].get("text", "").rstrip().endswith(":")):
            return False
        return True
    j, k = i, i
    while j - 1 >= 0 and bold(seq[j - 1]):
        j -= 1
    while k + 1 < len(seq) and bold(seq[k + 1]):
        k += 1
    if k - j + 1 < 3:
        return False
    if _r7("brungap") and any(x.get("gap") for x in seq[j + 1:k + 1]):
        part = max((n for n in range(j + 1, k + 1) if seq[n].get("gap")))
        nx = _next_content(seq, k)
        if part <= i and k - part + 1 < 3 and nx is not None and (nx["t"] != "p" or not (nx.get("style") or {}).get("bold")):
            fire("s-brungap", seq[i].get("text", "")[:60])
            return False
    return True


def _division_line(seq, i, fam):
    if fam not in ("pyeon", "jang", "jeol", "gwan"):
        return False
    rx = dict(NUM_PATTERNS)[fam]
    near = [next((x for x in part if x["t"] != "p" or x.get("text", "").strip()), None) for part in (reversed(seq[:i]), seq[i + 1:])]
    return not any(x is not None and x["t"] == "p" and rx.match(x["text"].strip()) for x in near)


def _lbl_transp(x):
    if x["t"] == "p":
        return not x.get("text", "").strip()
    if x["t"] == "table":
        cells = [c for row in x.get("rows", []) for c in row]
        return bool(cells) and not any((_cell_text(c) or "").strip() or any(k["t"] != "p" for k in c.get("kids", [])) for c in cells)
    return False


def _lbl_run(seq, i, body_bold, body_sz):
    sz0 = (seq[i].get("style") or {}).get("size", body_sz)

    def lab(x):
        st = x.get("style") or {}
        if _FMT[0] == "rtf" and hconv(None, "rtfboldcolon") and x["t"] == "p" and (x.get("text", "").rstrip().endswith(":") and not seq[i].get("text", "").rstrip().endswith(":")):
            return False
        return x["t"] == "p" and bool(st.get("bold")) and not body_bold and abs(st.get("size", body_sz) - sz0) < 0.3 and not x.get("list") and \
            not x.get("in_cell") and not (x.get("outline") or x.get("inh_outline") or x.get("xf_outline")) and \
            0 < len(_rx30.sub(" ", x.get("text", "")).strip()) <= 80
    if not lab(seq[i]):
        return None
    prev = nxt = 0
    j = i - 1
    while j >= 0:
        if lab(seq[j]):
            prev += 1
        elif not _lbl_transp(seq[j]):
            break
        j -= 1
    if not any((x["t"] == "p" and x.get("text", "").strip()) or (x["t"] == "table" and not _lbl_transp(x)) for x in seq[:j + 1]):
        return None
    j = i + 1
    while j < len(seq):
        if lab(seq[j]):
            nxt += 1
        elif not _lbl_transp(seq[j]):
            break
        j += 1
    if prev + nxt + 1 < 3 or prev + nxt + 1 > 4:
        return None
    e = seq[j] if j < len(seq) else None
    if e is None or not (e["t"] == "table" or _rx147.match(e.get("text", "") or "")):
        return None
    return "last" if nxt == 0 else "mid"


SECNUM_RE = _rx148


def _bold_run_numbered(seq, i, body_bold, body_sz):
    sz0 = (seq[i].get("style") or {}).get("size", body_sz)

    def bold(x):
        st = x.get("style") or {}
        return x["t"] == "p" and bool(st.get("bold")) and not body_bold and abs(st.get("size", body_sz) - sz0) < 0.3
    j, k = i, i
    while j - 1 >= 0 and bold(seq[j - 1]):
        j -= 1
    while k + 1 < len(seq) and bold(seq[k + 1]):
        k += 1
    mem = [_rx58.sub(" ", x.get("text", "")).strip() for x in seq[j:k + 1] if x.get("text", "").strip()]
    ms = [SECNUM_RE.match(x) for x in mem]
    toks = [_rx149.match(x).group(1) for x, m in zip(mem, ms) if m]
    me = _rx58.sub(" ", seq[i].get("text", "")).strip()
    return SECNUM_RE.match(me) is not None and _rx150.search(me[:5]) is not None and len(toks) >= 0.6 * len(mem) and \
        len(set(toks)) == len(toks) and len(toks) >= 3 and all(len(x) <= 120 for x in mem)


LETTER_CLOSE_RE = _rx151
LETTER_DEAR_RE = _rx152
LETTER_SUBJ_RE = _rx153


def _letter_filter(cands, seq, cfg):
    idx = {id(b): n for n, b in enumerate(seq)}
    txt = lambda x: _rx58.sub(" ", x.get("text", "")).strip() if x["t"] == "p" else None
    closes = [n for n, x in enumerate(seq) if x["t"] == "p" and (txt(x) or "") and len(txt(x)) <= 30 and LETTER_CLOSE_RE.match(txt(x))]
    dears = [n for n, x in enumerate(seq) if x["t"] == "p" and (txt(x) or "") and len(txt(x)) <= 80 and LETTER_DEAR_RE.match(txt(x))]
    if not closes or not dears or min(dears) > closes[-1]:
        return cands
    drop = set()
    if hconv(cfg, "sigblock"):
        for c in closes:
            if c < min(dears):
                continue
            pg = seq[c].get("page")
            for n in range(c + 1, len(seq)):
                x = seq[n]
                if x["t"] != "p" or x.get("page") != pg:
                    break
                t = txt(x)
                if not t:
                    continue
                if len(t) > 60:
                    break
                if id(x) in idx and any(x is cc for cc in cands) and (x.get("hinfo") or {}).get("src") in ("bold", "style", None):
                    drop.add(id(x))
    if hconv(cfg, "addrbold"):
        d0 = min(dears)
        first = next((n for n, x in enumerate(seq) if x["t"] == "p" and (txt(x) or "")), None)
        for x in cands:
            n = idx.get(id(x))
            if n is None or n == first or (x.get("hinfo") or {}).get("src") != "bold" or x.get("outline"):
                continue
            t = txt(x)
            if n < d0:
                between = [txt(y) for y in seq[n + 1:d0]]
                if all(y is not None and len(y) <= 60 for y in between) and len([y for y in between if y]) <= 4 and len(t) <= 60:
                    drop.add(id(x))
            elif n < d0 + 4 and LETTER_SUBJ_RE.match(t) and all(y["t"] == "p" for y in seq[d0 + 1:n]):
                drop.add(id(x))
    if drop:
        for x in cands:
            if id(x) in drop:
                fire("s-sigblock" if idx.get(id(x), 0) > min(dears) and seq[idx[id(x)]].get("page") is not None and idx[id(x)] > closes[0] else "s-addrbold", txt(x)[:60])
        cands = [x for x in cands if id(x) not in drop]
    return cands


_CIRC_ENUM = _rx154
_TL_CLAUSE = _rx155


_SENT_LEAD_RE = _rx156


def _sent_lead_bullet(t):
    m = BULLET_RE.match(t)
    if not m or m.group(1) not in "□■":
        return False
    body = t[m.end():].strip()
    return bool(_rx157.search(body) or _SENT_LEAD_RE.match(body))


_TOPIC_CLAUSE = _rx158


def _blen(one, bm, cfg, bold=False, wide=False):
    t = one[len(bm.group(0)):]
    if hconv(cfg, "bparen") and not bold and not wide and _FMT[0] in ("hwp", "hwpx"):
        t = t[:1] + _rx160.sub("", t[1:]) if not _rx159.match(t) else t
    return len(t)


def _bhead_peers(seq, cands, cfg, branks, body_sz):
    def face(b, g):
        s_ = b.get("style") or {}
        return (g, round(s_.get("size", 0) * 2), bool(s_.get("bold")), s_.get("font"))
    cnt = collections.Counter()
    have = set()
    for c in cands:
        have.add(id(c))
        h = c.get("hinfo") or {}
        m = BULLET_RE.match(c.get("text", "") or "")
        if c["t"] == "p" and h.get("src") == "bullet" and not h.get("plain") and m and m.group(1) in TOP_BULLETS:
            cnt[face(c, m.group(1))] += 1
    add = []
    for i, b in enumerate(seq):
        if b["t"] != "p" or id(b) in have or b.get("in_cell") or b.get("outline") or b.get("role", "paragraph") != "paragraph":
            continue
        li = b.get("list")
        if li and not (li.get("level") == 0 and not li.get("ordered")):
            continue
        one = _rx58.sub(" ", b.get("text", "") or "").strip()
        m = BULLET_RE.match(one)
        if not m or m.group(1) not in TOP_BULLETS or cnt[face(b, m.group(1))] < 2:
            continue
        body = one[len(m.group(0)):]
        if len(body) > 24 or _rx109.search(body) or _rx159.match(body) or _TOPIC_CLAUSE.search(body) or SENT_END.search(one) or NOMINAL_END.search(one) \
                or _label_colon(body) or _bhead_kv(body, cfg):
            continue
        nxt = _next_content(seq, i)
        if nxt is None:
            continue
        if nxt["t"] == "p":
            m2 = BULLET_RE.match(nxt.get("text", "") or "")
            if m2 and m2.group(1) == m.group(1):
                continue
        b["text"] = one
        b["hinfo"] = {"src": "bullet", "fam": None, "plain": False}
        add.append(b)
        fire("s-bpeer", one[:60])
    if add:
        order = {id(x): n for n, x in enumerate(seq)}
        cands.extend(add)
        cands.sort(key=lambda c: order.get(id(c), 0))
    return cands


def _sibling_titles(cands, seq, cfg, branks):
    def no_title(body):
        return bool(_rx109.search(body) or _rx159.match(body) or _TOPIC_CLAUSE.search(body) or SENT_END.search(body) or NOMINAL_END.search(body) or _label_colon(body) or _bhead_kv(body, cfg))

    def has_child(seq, i, ranks):
        n, m = _next_content(seq, i), BULLET_RE.match(seq[i]["text"])
        if n is None or n["t"] != "p":
            return n is not None
        m2 = BULLET_RE.match(n.get("text") or "")
        return ranks.get(m2.group(1), 0) > ranks.get(m.group(1), 0) if m2 else bool(_CIRC_ENUM.match(n.get("text") or ""))
    add = [b for b in hwplook.siblings(seq, cands, branks, BULLET_RE, no_title, has_child) if BULLET_RE.match(b["text"]).group(1) in TOP_BULLETS and not b.get("outline")]
    for b in add:
        b["text"] = _rx58.sub(" ", b["text"]).strip()
        b["hinfo"] = {"src": "bullet", "fam": None, "plain": False}
        fire("s-sibtitle", b["text"][:60])
    order = {id(x): n for n, x in enumerate(seq)}
    return sorted(cands + add, key=lambda c: order.get(id(c), 0)) if add else cands


def _bhead_style_ok(b, seq, i, branks=None):
    nxt = _next_content(seq, i)
    if nxt is None:
        return False
    if nxt["t"] in ("table", "figure", "eq"):
        return True
    if nxt["t"] != "p":
        return False
    a, c = b.get("style") or {}, nxt.get("style") or {}
    if a.get("size", 0) >= c.get("size", 0) + 0.5 or (bool(a.get("bold")) and not c.get("bold")):
        return True
    if a.get("font") and c.get("font") and a["font"] != c["font"] and a.get("size", 0) >= c.get("size", 0) and \
            len(_rx32.sub("", b.get("text", ""))) <= 16:
        return True
    m1, m2 = BULLET_RE.match(b.get("text", "")), BULLET_RE.match(nxt.get("text", ""))
    if hconv(None, "tlhead") and _FMT[0] in ("hwp", "hwpx") and m1 and not m2 and _CIRC_ENUM.match(nxt.get("text", "")) and not _TL_CLAUSE.search((b.get("text") or "")[m1.end():]):
        return True
    if m1 and m2 and m1.group(1) != m2.group(1):
        r1, r2 = (branks or {}).get(m1.group(1), 0), (branks or {}).get(m2.group(1), 0)
        l1, l2 = (b.get("pinfo") or {}).get("left", 0), (nxt.get("pinfo") or {}).get("left", 0)
        return r2 > r1 or l2 > l1
    return False


_ASIDE = re.compile(r"(\S.{0,23}?)\s+\u203b\s*\S")


def _aside_title(rest, mark, b, seq, i, branks, cfg):
    m = _ASIDE.match(rest) if _r7("asidehead") else None
    if not m or SENT_END.search(m.group(1)) or NOMINAL_END.search(m.group(1)) or _label_colon(m.group(1)) or _bhead_kv(m.group(1), cfg):
        return False
    nxt = _next_content(seq, i)
    same = BULLET_RE.match(nxt.get("text", "")) if nxt is not None and nxt["t"] == "p" else None
    return not (same and same.group(1) == mark) and _bhead_style_ok(b, seq, i, branks)


def _body_font(blocks, body_sz):
    cnt = collections.Counter()
    for b, _top in _iter_paras(blocks):
        st = b.get("style") or {}
        if b.get("role", "paragraph") == "paragraph" and st.get("font") and abs(st.get("size", body_sz) - body_sz) < 0.3:
            cnt[st["font"]] += len((b.get("text") or "").strip())
    return cnt.most_common(1)[0][0] if cnt else None


HEADSTYLE_RE = _rx161


def _script_of(t):
    rtl = sum(1 for ch in t if "\u0590" <= ch <= "\u08ff")
    lat = sum(1 for ch in t if ch.isascii() and ch.isalpha())
    if rtl + lat < 4:
        return None
    return "rtl" if rtl > 2 * lat else ("latin" if lat > 2 * rtl else None)


def _script_flip(a, b):
    x, y = _script_of(a), _script_of(b)
    return bool(x and y and x != y)


TABBOX0_RE = _rx162


def _fill_lum(shade):
    m = _rx163.fullmatch((shade or "").strip())
    if not m:
        return None
    v = []
    for i in (0, 2, 4):
        x = int(m.group(1)[i:i + 2], 16) / 255.0
        v.append(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4)
    return 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2]


def _luma601(hexc):
    m = _rx163.fullmatch((hexc or "").strip())
    if not m:
        return None
    r, g, b = (int(m.group(1)[i:i + 2], 16) for i in (0, 2, 4))
    return (0.299 * r + 0.587 * g + 0.114 * b) / 255.0


def _band_visible(cell, k):
    y = _luma601(cell.get("shade"))
    if y is None:
        return True
    if y < 0.86:
        return True
    tc = _luma601((k.get("style") or {}).get("color"))
    return tc is not None and tc > 0.9 and y < 0.97


def _banner_bold(cell, k):
    if (k.get("style") or {}).get("bold"):
        return True
    if hconv(None, "tabdark"):
        lum = _fill_lum(cell.get("shade"))
        return lum is not None and lum < 0.25
    return False


def _bold_band(rows, ri, cell, k, nc):
    if _FMT[0] not in ("docx", "doc") or not 0 < ri < len(rows) - 1 or k.get("list"):
        return False
    st = k.get("style") or {}
    t = _rx30.sub(" ", k.get("text", "")).strip()
    sz = st.get("size")
    if not st.get("bold") or not sz or not (2 <= len(t) <= 80) or SENT_END.search(t) or t.endswith((":", "：")) or _rx164.fullmatch(t):
        return False
    if not any(_has_content(c) for r in rows[:ri] for c in r) or not any(_has_content(c) for r in rows[ri + 1:] for c in r):
        return False
    cnt = collections.Counter()
    mx = 0.0
    for r2 in rows:
        for c in r2:
            if c is cell:
                continue
            for kk in c.get("kids", []):
                if kk["t"] == "p" and kk.get("text", "").strip():
                    z = (kk.get("style") or {}).get("size")
                    if z:
                        cnt[round(z * 2) / 2] += len(kk["text"].strip())
                        mx = max(mx, z)
    if not cnt:
        return False
    mode = cnt.most_common(1)[0][0]
    return sz >= mode * 1.1 and sz >= mode + 1.0 and sz >= mx - 0.01


def _shade_banner(rows, ri, cell, k, nc):
    if ri != 0 or not (_FMT[0] in ("docx", "odt") or (_FMT[0] == "rtf" and hconv(None, "rtfshade"))) or not cell.get("shade") or len(rows) < 2:
        return False
    if hconv(None, "bandlum") and not _band_visible(cell, k):
        return False
    if not _banner_bold(cell, k) or k.get("list"):
        return False
    rest = rows[1:]
    nfull = [sum(1 for c in r if _has_content(c)) for r in rest]
    if not (len(rest) >= 2 or (len(rest) == 1 and nfull[0] >= 3)):
        return False
    nban = 0
    for r in rest:
        f = [c for c in r if _has_content(c)]
        if len(f) == 1 and f[0].get("shade") and f[0]["cs"] >= nc and not (hconv(None, "bandhead") and (f[0].get("shade") or "").lower() != (cell.get("shade") or "").lower()):
            ks2 = [x for x in f[0]["kids"] if not (x["t"] == "p" and not x.get("text", "").strip())]
            if len(ks2) == 1 and ks2[0]["t"] == "p" and _banner_bold(f[0], ks2[0]) and \
                    len(ks2[0].get("text", "").strip()) <= 150 and not SENT_END.search(ks2[0].get("text", "").strip()):
                nban += 1
    return nban < 2


def _edge_trim(seg, lead, trail, trail1=False):
    def _emptyrow(r, one=False):
        return bool(r) and not any(_has_content(c) for c in r) and all(c["rs"] == 1 for c in r) and (not one or len(r) == 1)
    if lead:
        while len(seg) > 1 and _emptyrow(seg[0]):
            seg = seg[1:]
    if trail or trail1:
        while len(seg) > 1 and _emptyrow(seg[-1], one=not trail):
            seg = seg[:-1]
    return [[dict(c, r=i) for c in r] for i, r in enumerate(seg)]


_RA_DATE = _rx165


_UNIT_ROW = re.compile(r"\W*\ub2e8\s*\uc704\s*[:\uff1a]")


def _brk_sentence(t):
    return bool(hconv(None, "brksent")) and bool(SENT_END.search((t or "").strip(" \t\u00a0<>\u3008\u3009\uff1c\uff1e\u300a\u300b\u226a\u226b[]\u3010\u3011\u3014\u3015")))


def _rulea_titleok(t):
    t = (t or "").strip()
    if hconv(None, "brksent") and (SENT_END.search(t) or _UNIT_ROW.match(t)):
        return False
    return len(_rx166.findall(t)) >= 2 and not _RA_DATE.match(t)


def _mark_body_tables(blocks):
    if hconv(None, "mastkeep"):
        _mark_head_table(blocks)
    top = [b for b in blocks if b.get("t") == "p" and (b.get("text") or "").strip() and b.get("role", "paragraph") == "paragraph" and not b.get("list")]
    decl = {id(b) for b in top if _declared_shaped(b)}
    declared = len(decl) >= 2
    if not declared:
        body = body_style(blocks)[0]
        decl = {id(b) for b in top if (b.get("style") or {}).get("size", 0) >= body + 1 and _is_heading_text(_rx58.sub(" ", b["text"]), 80)}
        if len(decl) < 2:
            return
    seen, text = False, declared or len(decl) >= 3
    for b in blocks:
        if id(b) in decl:
            seen = True
        elif seen and b.get("t") == "p" and len((b.get("text") or "").strip()) >= 30 and SENT_END.search(b["text"].strip()):
            text = True
        elif seen and text and b.get("t") == "table":
            b["_inbody"] = True


def _mark_head_table(blocks):
    head = next((b for b in blocks if b["t"] != "figure" and not (b["t"] == "p" and not (b.get("text") or "").strip())), None)
    if head is None or head["t"] != "table" or len(head["rows"]) < 3:
        return
    size = lambda ps: sum(len(p.get("text") or "") for p in ps if p["t"] == "p")
    if size(blocks) > size(k for r in head["rows"] for c in r for k in c["kids"]) and sum(1 for b in blocks if b["t"] == "p" and SENT_END.search((b.get("text") or "").strip())) >= 3:
        head["_inbody"] = "middle"


def _off_frame(b, ri):
    v = [[c.get("bv") for c in r] for r in b["rows"]]
    return all(x is not None and not any(x[:3]) for r in v[:ri + 1] for x in r) and any(x is not None and any(x[:3]) for r in v[ri + 1:] for x in r)


def _keep_row(b, ps, ri=None):
    if b.get("_inbody") and ri is not None and _off_frame(b, ri):
        return False
    if b.get("_inbody") == "middle" and (ri is None or not all(any(_has_content(c) for r in part for c in r) for part in (b["rows"][:ri], b["rows"][ri + 1:]))):
        return False
    ps = [k for k in ps if k["t"] != "p" or (k.get("text") or "").strip()]
    if not b.get("_inbody") or len(ps) != 1 or ps[0]["t"] != "p" or ps[0].get("outline"):
        return False
    t = ps[0]["text"].strip()
    return len(t) <= 60 and "\n" not in t and not SENT_END.search(t) and not NOTE_RE.match(t)


def _rulea_peel(blocks):
    out = []
    for b in blocks:
        if b["t"] == "box":
            b["kids"] = _rulea_peel(b["kids"])
        if b["t"] != "table" or len(b["rows"]) < 2:
            out.append(b)
            continue
        rows = b["rows"]
        nc = b.get("ncols") or max(c["c"] + c["cs"] for r in rows for c in r)
        if nc < 2 or any(c["rs"] != 1 for r in rows for c in r):
            out.append(b)
            continue
        kind = []
        for r in rows:
            fc = [c for c in r if _has_content(c)]
            if not fc:
                kind.append("e")
            elif len(fc) == 1 and fc[0]["cs"] >= nc and _keep_row(b, fc[0]["kids"], len(kind)):
                kind.append("o")
            elif len(fc) == 1 and fc[0]["cs"] >= nc and all(k["t"] == "p" or (k["t"] == "box" and _row_flat(k) is not None and all(x["t"] == "p" for x in _row_flat(k))) for k in fc[0]["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())):
                kind.append("f")
            else:
                kind.append("o")
        if "o" not in kind:
            out.append(b)
            continue
        i0 = kind.index("o")
        i1 = len(kind) - 1 - kind[::-1].index("o")
        head = [i for i in range(i0) if kind[i] == "f"]
        foot = [i for i in range(i1 + 1, len(kind)) if kind[i] == "f"]
        if not head and not foot:
            out.append(b)
            continue
        def _paras(ri):
            ks = _row_flat(rows[ri][[bool(_has_content(c)) for c in rows[ri]].index(True)]) or []
            res = []
            for k in ks:
                for ln in [x for x in _rx58.split(k.get("text", "")) if x.strip()]:
                    if hconv(None, "hwxdash") and _rx59.fullmatch(ln.strip()):
                        continue
                    x = dict(k, text=ln.strip(), in_cell=False, _fwrow=True, mail_nolist=True)
                    if x.get("list") is not None:
                        mk = (x["list"] or {}).get("marker") or ""
                        if mk and not x["text"].startswith(mk):
                            x["text"] = mk + " " + x["text"]
                        x.pop("list", None)
                    res.append(x)
            return res
        hp = []
        for n, ri in enumerate(head):
            ps = _paras(ri)
            if n == 0 and len(ps) == 1 and 2 <= len(ps[0]["text"]) <= 50 and "\n" not in ps[0]["text"] and (_rulea_titleok(ps[0]["text"]) or not hconv(None, "hwxdate")):
                ps[0]["_rulea_h"] = True
            hp.extend(ps)
        fp = [x for ri in foot for x in _paras(ri)]
        if hconv(None, "hwxtailfw"):
            hp, fp = _peel_tight(hp), _peel_tight(fp)
        rest = [r for i, r in enumerate(rows) if i not in head and i not in foot]
        while rest and kind[rows.index(rest[0])] == "e":
            rest = rest[1:]
        while rest and kind[rows.index(rest[-1])] == "e":
            rest = rest[:-1]
        rest = [[dict(c, r=i) for c in r] for i, r in enumerate(rest)]
        from .trace import fire
        fire("s-hwxformrow", (hp or fp)[0]["text"][:60], head=len(head), foot=len(foot))
        out.extend(hp)
        out.append(dict(b, rows=rest))
        out.extend(fp)
    return out


class _LazySpan:
    __slots__ = ("rows", "s")

    def __init__(self, rows):
        self.rows = rows
        self.s = None

    def __contains__(self, ri):
        if self.s is None:
            n = len(self.rows)
            s = set()
            for r2 in self.rows:
                for c in r2:
                    s.update(range(max(c["r"] + 1, 0), min(c["r"] + c["rs"], n)))
            self.s = s
        return ri in self.s


def _lift_head_rows(blocks):
    out = []
    for b in blocks:
        if b["t"] == "box":
            b["kids"] = _lift_head_rows(b["kids"])
        if b["t"] != "table" or len(b["rows"]) < 2:
            out.append(b)
            continue
        rows = b["rows"]
        _spn = _LazySpan(rows)
        nc = b.get("ncols") or max(c["c"] + c["cs"] for r in rows for c in r)
        cuts = []
        _frc = set()
        _fwr = []
        for _row in rows:
            _fc = [c for c in _row if _has_content(c)]
            _fwr.append(len(_fc) == 1 and _fc[0]["cs"] >= nc and _fc[0]["rs"] == 1)
        _fwrun = [0] * len(rows)
        _a = 0
        while _a < len(rows):
            if _fwr[_a]:
                _b = _a
                while _b + 1 < len(rows) and _fwr[_b + 1]:
                    _b += 1
                for _x in range(_a, _b + 1):
                    _fwrun[_x] = _b - _a + 1
                _a = _b + 1
            else:
                _a += 1
        _hf = _hf_runs(rows, nc) if (hconv(None, "hwxheadfoot") and _FMT[0] == "hwpx") else {}
        if _hf and b.get("_inbody"):
            _hf = {r_: p_ for r_, p_ in _hf.items() if not (len([c for c in rows[r_] if _has_content(c)]) == 1 and _keep_row(b, [c for c in rows[r_] if _has_content(c)][0]["kids"], r_))}
        for ri, row in enumerate(rows):
            _hfk = _hf.get(ri)
            if _hfk is not None and len([c for c in row if _has_content(c)]) == 1:
                _c0 = [c for c in row if _has_content(c)][0]
                _p0 = [k for k in _c0["kids"] if k["t"] == "p" and k.get("text", "").strip()]
                if len(_p0) == 1 and ((hconv(None, "tabshade") and _shade_banner(rows, ri, _c0, _p0[0], nc)) or (hconv(None, "tabboldband") and _bold_band(rows, ri, _c0, _p0[0], nc))):
                    _hfk = None
            if _hfk is not None and ri == 0 and hconv(None, "tabbox0") and TABBOX0_RE.match(_hfk.get("text", "")) and len(_hfk.get("text", "")) <= 80 and not SENT_END.search(_hfk.get("text", "")):
                _hfk = None
            if _hfk is not None:
                _hk = dict(_hf[ri])
                _hk.pop("list", None)
                _hk.pop("outline", None)
                _frc.add(ri)
                _hps = _hk.pop("_ps", None)
                cuts.append((ri, _hps if _hps else [_hk]))
                fire("s-hwxheadfoot", _hk.get("text", "")[:60])
                continue
            full = [c for c in row if _has_content(c)]
            if hconv(None, "tabheadnum2") and len(full) == 2 and len(row) == 2 and (ri > 0 or hconv(None, "tabheadnum0")) and ri < len(rows) - 1:
                c0, c1 = full
                k0 = [k for k in c0["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())]
                k1 = [k for k in c1["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())]
                if c0["cs"] + c1["cs"] >= nc and c0["rs"] == 1 and c1["rs"] == 1 and len(k0) == 1 and k0[0]["t"] == "p" and                         k1 and all(k["t"] == "p" for k in k1) and _rx167.fullmatch(k0[0].get("text", "").strip()) and                         (k1[0].get("outline") or HEADSTYLE_RE.search((k1[0].get("pinfo") or {}).get("style_name") or "")) and                         (k0[0].get("outline") or HEADSTYLE_RE.search((k0[0].get("pinfo") or {}).get("style_name") or "")) and                         2 <= len(k1[0].get("text", "").strip()) <= 150 and not (ri in _spn):
                    h = dict(k1[0], text=k0[0]["text"].strip() + " " + k1[0]["text"].strip())
                    h.pop("list", None)
                    cuts.append((ri, [h] + k1[1:]))
                continue
            if hconv(None, "tabhead3") and len(full) >= 2 and len(full) == len(row) and sum(c["cs"] for c in row) >= nc and all(c["rs"] == 1 for c in row) \
                    and not (ri in _spn):
                def _figonly(c):
                    return all(k["t"] == "figure" or (k["t"] == "p" and not k.get("text", "").strip()) for k in c["kids"]) and any(k["t"] == "figure" for k in c["kids"])
                txc = [c for c in full if not _figonly(c)]
                if len(txc) == 1 and len(full) - 1 == sum(1 for c in full if _figonly(c)):
                    ks3 = [k for k in txc[0]["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())]
                    if 1 <= len(ks3) <= 3 and all(k["t"] == "p" and (k.get("outline") or HEADSTYLE_RE.search((k.get("pinfo") or {}).get("style_name") or "")) for k in ks3):
                        txt3 = " ".join(_rx30.sub(" ", k.get("text", "")).strip() for k in ks3).strip()
                        if 2 <= len(txt3) <= 150 and not SENT_END.search(txt3) and not ks3[0].get("list"):
                            h3 = dict(ks3[0], text=txt3)
                            lst = []
                            for c in sorted(row, key=lambda c: c["c"]):
                                if c is txc[0]:
                                    lst.append(h3)
                                else:
                                    lst.extend(k for k in c["kids"] if k["t"] == "figure")
                            cuts.append((ri, lst))
                            continue
            if hconv(None, "tabbox0") and ri == 0 and len(full) == 1 and _FMT[0] in ("hwp", "hwpx") and full[0]["rs"] == 1 and \
                    all(c["rs"] == 1 for c in row):
                _ks0 = [k for k in full[0]["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())]
                if len(_ks0) == 1 and _ks0[0]["t"] == "p" and not _ks0[0].get("list") and not _ks0[0].get("outline"):
                    _t0 = _rx30.sub(" ", _ks0[0].get("text", "")).strip()
                    _figtab = all(k["t"] == "figure" or (k["t"] == "p" and len(k.get("text", "").strip()) <= 12 and not _rx150.search(k.get("text", "")))
                                  for r2 in rows[1:] for c in r2 for k in c["kids"]) and any(k["t"] == "figure" for r2 in rows[1:] for c in r2 for k in c["kids"]) and \
                        sum(1 for r2 in rows[1:] for c in r2 for k in c["kids"] if k["t"] == "p" and k.get("text", "").strip()) <= 2
                    if TABBOX0_RE.match(_t0) and len(_t0) <= (80 if _t0[0] not in "□❑■❏◆◇▣" else 45) and not SENT_END.search(_t0) and not _figtab and \
                            _t0[0] not in "■❏◆◇▣" and not _rx168.search(_t0) and \
                            not _rx169.search(_t0) and not (ri in _spn):
                        _k0 = dict(_ks0[0])
                        _k0["text"] = _t0
                        cuts.append((ri, _k0))
                        fire("s-tabbox0", _t0[:60])
                        continue
            if hconv(None, "hwp3p") and _FMT[0] == "hwp" and nc >= 2 and len(full) == 1 and full[0]["cs"] >= nc and full[0]["rs"] == 1 and _fwrun[ri] < 4 and \
                    not (ri in _spn) and not any(k["t"] == "figure" for r2 in rows for c in r2 for k in c["kids"]):
                _f3 = _row_flat(full[0])
                if _f3 and len(_f3) >= 3 and all(k["t"] == "p" for k in _f3) and not any(k.get("outline") or k.get("_tocref") for k in _f3) and \
                        sum(len(_rx32.sub("", k.get("text", ""))) for k in _f3) >= 80 and not any(k.get("list") for k in _f3[:1]) and \
                        not _rx170.search((_f3[0].get("text") or "").strip()):
                    _frc.add(ri)
                    cuts.append((ri, [dict(k, _fwrow=True) for k in _f3]))
                    fire("s-hwp3p", _f3[0].get("text", "")[:60], paras=len(_f3))
                    continue
            if hconv(None, "mastband") and all(not any(_has_content(c) for c in r2) for r2 in rows[:ri]) and len(full) == 1 and _FMT[0] in ("hwp", "hwpx") and full[0]["cs"] >= nc and full[0]["rs"] == 1 \
                    and len(rows) >= 3 and not (ri in _spn):
                _fl = _row_flat(full[0])
                if _fl and sum(1 for k in _fl if k["t"] == "figure") >= 1 and sum(1 for k in _fl if k["t"] == "p") == 1 and \
                        len(_fl) == sum(1 for k in _fl if k["t"] in ("figure", "p")):
                    _pk = [k for k in _fl if k["t"] == "p"][0]
                    _pt = _rx30.sub(" ", _pk.get("text", "")).strip()
                    if 2 <= len(_rx32.sub("", _pt)) <= 12 and not SENT_END.search(_pt) and not _pk.get("list") and \
                            not _rx171.search(_pt) and                             _rx173.search(_rx32.sub("", _pt) if _rx172.search(_pt) else _pt):
                        _pk2 = dict(_pk, text=_pt)
                        _pk2.pop("outline", None)
                        cuts.append((ri, [dict(k, text=_pt, _mast=True) if k is _pk else k for k in _fl]))
                        fire("s-mastband", _pt[:40])
                        continue
            if hconv(None, "hwfullrow") and (_FMT[0] == "hwp" or (_FMT[0] == "hwpx" and hconv(None, "hwxfullrow"))) and nc >= 2 and len(full) == 1 and full[0]["cs"] >= nc and full[0]["rs"] == 1 and _fwrun[ri] < 4 and ri < len(rows) - 1 and \
                    not (ri in _spn):
                _fk = [k for k in full[0]["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())]
                if _keep_row(b, _fk, ri):
                    continue
                if len(_fk) == 1 and all(k["t"] == "p" for k in _fk) and not _fk[0].get("list") and not any(k.get("outline") or k.get("_tocref") or HEADSTYLE_RE.search((k.get("pinfo") or {}).get("style_name") or "") for k in _fk) and \
                        len(_rx32.sub("", "".join(k.get("text", "") for k in _fk))) >= 4 and \
                        (not _rx174.match(_fk[0].get("text", "")) or
                         (_FMT[0] == "hwp" and hconv(None, "hwfwlongnum") and len(_rx32.sub("", _fk[0].get("text", ""))) >= 60 and SENT_END.search(_fk[0].get("text", "").strip()))) and \
                        not _rx175.match(_fk[0].get("text", "")):
                    _ft0 = _fk[0].get("text", "")
                    _rcut = {c0 for c0, _k in cuts}
                    _ftitle = _FMT[0] == "hwpx" and hconv(None, "hwxfwtitle") and ri > 0 and (all(sum(1 for c in r2 if _has_content(c)) == 0 or (sum(1 for c in r2 if _has_content(c)) == 1 and not any(c["cs"] >= nc and _has_content(c) for c in r2)) for j, r2 in enumerate(rows[:ri])) or (not any(_has_content(c) for c in rows[ri - 1]) and any(sum(1 for c in r2 if _has_content(c)) >= 2 for r2 in rows[:ri]))) \
                        and any(_has_content(c) for r2 in rows[ri + 1:] for c in r2) and _hwx_firsttitle(_ft0) and \
                        not (hconv(None, "tabshade") and _shade_banner(rows, ri, full[0], _fk[0], nc)) and not (hconv(None, "tabboldband") and _bold_band(rows, ri, full[0], _fk[0], nc))
                    if _FMT[0] == "hwpx" and hconv(None, "hwxfwcat") and ri > 0 and _hwx_catrow(_ft0):
                        _pr = [r2 for r2 in rows[:ri] if any(_has_content(c) for c in r2)]
                        _nx = [r2 for r2 in rows[ri + 1:] if any(_has_content(c) for c in r2)]
                        _dat = lambda r2: len(r2) >= 2 and not any(c["cs"] >= nc for c in r2)
                        if _pr and _nx and _dat(_pr[-1]) and _dat(_nx[0]) and [(c["c"], c["cs"]) for c in _pr[-1]] == [(c["c"], c["cs"]) for c in _nx[0]]:
                            fire("s-hwxfwcat", _ft0[:40])
                            continue
                    if _ftitle:
                        if _hwx_bandlabel(_ft0):
                            fire("s-hwxfwtitle", _ft0[:40])
                    elif _FMT[0] == "hwpx" and hconv(None, "hwxfwband") and ri > 0 and _hwx_bandlabel(_ft0):
                        fire("s-hwxfwband", _ft0[:40])
                        continue
                    _frc.add(ri)
                    cuts.append((ri, [dict(k, _fwrow=True) for k in _fk]))
                    continue
            _part = hconv(None, "tabpart") and ri == 0 and len(full) == 1 and full[0]["cs"] < nc and full[0].get("shade") and full[0]["c"] == min(c["c"] for c in row) and all(c.get("shade") for c in row) and _FMT[0] in ("docx", "odt", "rtf")
            _relax = len(full) == 1 and hconv(None, "tabboldband") and _FMT[0] in ("docx", "doc") and full[0]["cs"] < nc and \
                full[0]["cs"] + sum(c["cs"] for c in row if c is not full[0]) >= nc and all(c["rs"] == 1 for c in row) and full[0]["c"] == min(c["c"] for c in row)
            if len(full) != 1 or (nc < 2 and not b.get("_nc_ok")) or (full[0]["cs"] < nc and not _part and not _relax) or full[0]["rs"] != 1:
                continue
            ks = [k for k in full[0]["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())]
            if len(ks) != 1 or ks[0]["t"] != "p":
                continue
            k = ks[0]
            if _relax and full[0]["cs"] < nc and not _part and not (hconv(None, "tabboldband") and _bold_band(rows, ri, full[0], k, nc)):
                continue
            txt = _rx30.sub(" ", k.get("text", "")).strip()
            if not (k.get("outline") or k.get("_tocref") or HEADSTYLE_RE.search((k.get("pinfo") or {}).get("style_name") or "")):
                if not (hconv(None, "tabshade") and _shade_banner(rows, ri, full[0], k, nc)) and not (hconv(None, "tabboldband") and _bold_band(rows, ri, full[0], k, nc)):
                    continue
            if _part and txt.rstrip().endswith((":", "：")):
                continue
            _bhend = hconv(None, "bandhead") and ri == 0 and txt.endswith(".") and not SENT_END.search(txt[:-1]) and len(txt.split()) >= 3 and                 not (k.get("outline") or HEADSTYLE_RE.search((k.get("pinfo") or {}).get("style_name") or "")) and                 not any(x["t"] not in ("p", "figure") or (x["t"] == "p" and x.get("text", "").strip() and x.get("role") not in ("header", "footer")) for x in out)
            if len(txt) > 150 or len(txt) < 2 or (SENT_END.search(txt) and not _bhend) or (k.get("list") and not hconv(None, "tabheadnum")):
                continue
            if (ri in _spn):
                continue
            kk = dict(k)
            if _bhend:
                kk["_bnd"] = True
            if ri == 0 and not (k.get("outline") or k.get("_tocref") or HEADSTYLE_RE.search((k.get("pinfo") or {}).get("style_name") or "")):
                if hconv(None, "tabpart"):
                    kk["_banner"] = True
                kk["_shcut"] = True
                if hconv(None, "tabdark") and not (k.get("style") or {}).get("bold"):
                    kk["style"] = dict(k.get("style") or {}, bold=True)
            if k.get("list") and k["list"].get("marker"):
                kk.pop("list", None)
                kk["_num"] = True
            cuts.append((ri, kk))
        if not cuts:
            out.append(b)
            continue
        last = 0
        numcut = hconv(None, "tabheadnum") and any((isinstance(k0, list) and ri0 not in _frc) or (isinstance(k0, dict) and k0.get("_num")) for ri0, k0 in cuts)
        for ri, k in cuts + [(len(rows), None)]:
            seg = [[dict(c, r=c["r"] - last) for c in r] for r in rows[last:ri]]
            if hconv(None, "tabedge25") and cuts and seg:
                seg = _edge_trim(seg, last > 0, k is not None, hconv(None, "tabedge25e"))
            if seg and hconv(None, "hwxtailfw") and _FMT[0] == "hwpx":
                seg = [[dict(c, rs=len(seg) - c["r"]) if c["r"] + c.get("rs", 1) > len(seg) and len(seg) > c["r"] else c for c in r] for r in seg]
            if seg and any(_has_content(c) for r in seg for c in r):
                _kg = hconv(None, "keepgrid25") and _FMT[0] in ("docx", "odt", "rtf", "doc")
                seg, nc2 = _compact_cols(seg, _kg)
                nt = dict(b, rows=seg, ncols=nc2 or b.get("ncols"), **({"_keepcols": True} if _kg else {}))
                if last == 1 and len(seg) == 1 and cuts and isinstance(cuts[0][1], dict) and cuts[0][1].get("_shcut"):
                    out.append(nt)
                    cuts[0][1].pop("_shcut", None)
                else:
                    out.extend(degen_tables([nt]) if (numcut or hconv(None, "tabheadseg")) else [nt])
            if k is not None:
                if isinstance(k, list):
                    fire("s-tabhead2", k[0].get("text", "")[:80])
                    out.extend(k)
                    last = ri + 1
                    continue
                fire("s-tabhead", k.get("text", "")[:80])
                out.append(k)
            last = ri + 1
    return out


def _row_flat(cell):
    out = []
    for k in cell.get("kids", []):
        if k["t"] == "p":
            if k.get("text", "").strip():
                out.append(k)
        elif k["t"] == "figure":
            out.append(k)
        elif k["t"] == "box":
            sub = _row_flat({"kids": k["kids"]})
            if sub is None:
                return None
            out.extend(sub)
        else:
            return None
    return out


def _compact_cols(rows, keep=False):
    cells = [c for r in rows for c in r]
    if not cells:
        return rows, 0
    if keep:
        return rows, max(c["c"] + c["cs"] for c in cells)
    used = sorted({c["c"] for c in cells} | {c["c"] + c["cs"] for c in cells})
    idx = {b: i for i, b in enumerate(used)}
    rows = [[dict(c, c=idx[c["c"]], cs=idx[c["c"] + c["cs"]] - idx[c["c"]]) for c in r] for r in rows]
    return rows, len(used) - 1


def _head_look(row):
    for c in row:
        ps = [k for k in c.get("kids") or [] if k["t"] != "p" or (k.get("text") or "").strip()]
        if len(ps) != 1 or ps[0]["t"] != "p" or ps[0].get("list") or len(ps[0]["text"].strip()) > 40:
            return False
        if not ((ps[0].get("style") or {}).get("bold") or ((ps[0].get("pinfo") or {}).get("align") or "").upper() == "CENTER" or c.get("shade") or c.get("fill")):
            return False
    return bool(row)


def _bar_pic(k):
    g = k.get("geom") or {}
    w, h = g.get("w_pt") or 0, g.get("h_pt") or 0
    return bool(k.get("_bar")) or w > 0 and h > 0 and w >= 10 * h


def _pic_row(row):
    n = 0
    if all(_bar_pic(k) for c in row for k in c.get("kids") or [] if k["t"] == "figure"):
        return False
    for c in row:
        ks = [k for k in c.get("kids") or [] if k["t"] != "p" or (k.get("text") or "").strip()]
        if not ks:
            continue
        if sum(1 for k in ks if k["t"] == "figure") != 1 or any(k["t"] not in ("p", "figure") for k in ks) or \
                any(k["t"] == "p" and not CAPTION_RE.match(k["text"]) for k in ks):
            return False
        n += 1
    return n > 0


def _cap_row(row, above, body):
    pics = {j for c in above if any(k["t"] == "figure" for k in c.get("kids") or []) for j in range(c["c"], c["c"] + c["cs"])}
    n = 0
    for c in row:
        ks = [k for k in c.get("kids") or [] if k["t"] != "p" or (k.get("text") or "").strip()]
        if not ks:
            continue
        if len(ks) != 1 or ks[0]["t"] != "p" or len(ks[0]["text"].strip()) > 100 or c["c"] not in pics or \
                (ks[0].get("style") or {}).get("size", 0) >= body + 2 and not CAPTION_RE.match(ks[0]["text"].strip()):
            return False
        n += 1
    return n > 0


def _drawn(row):
    v = {any(c["bv"]) for c in row if c.get("bv") is not None}
    return v.pop() if len(v) == 1 and all(c.get("bv") is not None for c in row) else None


def _undrawn(rows, k):
    d = _drawn(rows[k])
    if d is not None:
        return not d
    if any(c.get("bv") is not None for c in rows[k]):
        return False
    ps = [q for r in rows[max(0, k - 1):k + 2] if r and all(c.get("bv") is None for c in r) for c in r for q in c.get("kids") or [] if q["t"] == "p" and (q.get("text") or "").strip()]
    return bool(ps) and all(CAPTION_RE.match(q["text"]) for q in ps)


def _pic_layout(blocks, body=None):
    out = []
    if body is None:
        body = body_style(blocks)[0] or 10.0
    for b in blocks:
        if b["t"] == "box":
            b["kids"] = _pic_layout(b["kids"], body)
        if b["t"] != "table" or not b["rows"] or not b["rows"][0] or not _pic_row(b["rows"][0]) or not _undrawn(b["rows"], 0):
            out.append(b)
            continue
        rows, k = b["rows"], 0
        while k < len(rows) and rows[k] and _undrawn(rows, k) and all(c["rs"] == 1 for c in rows[k]) and (_pic_row(rows[k]) or (k and _pic_row(rows[k - 1]) and _cap_row(rows[k], rows[k - 1], body))):
            k += 1
        if k == 0 or (k < len(rows) and (_FMT[0] not in ("doc", "rtf") or _drawn(rows[k]) is not True)):
            out.append(b)
            continue
        r = 0
        while r < k:
            cap = rows[r + 1] if r + 1 < k and not _pic_row(rows[r + 1]) else []
            for c in rows[r]:
                ks = [x for x in c["kids"] if x["t"] != "p" or (x.get("text") or "").strip()]
                for d in cap:
                    under = [q for q in rows[r] if d["c"] <= q["c"] < d["c"] + d["cs"]] or [q for q in rows[r] if q["c"] <= d["c"] < q["c"] + q["cs"]]
                    if under and under[-1] is c:
                        ks += [x for x in d["kids"] if x["t"] != "p" or (x.get("text") or "").strip()]
                for x in ks:
                    if x["t"] == "p" and x.get("role", "paragraph") == "paragraph":
                        x["role"] = "caption"
                    x.pop("in_cell", None)
                    x.setdefault("page", b.get("page", 1))
                    out.append(x)
            r += 2 if cap else 1
        fire("s-piclayout", "", rows=k, rest=len(rows) - k)
        if k < len(rows):
            seg, nc2 = _compact_cols([[dict(c, r=c["r"] - k) for c in r_] for r_ in rows[k:]])
            out.append(dict(b, rows=seg, ncols=nc2))
    return out


def _wide_block(rows):
    return all(len(r) >= 2 and all(c["cs"] >= 2 for c in r) for r in rows)


def _grid_cut(blocks):
    out = []
    for b in blocks:
        if b["t"] == "box":
            b["kids"] = _grid_cut(b["kids"])
        if b["t"] != "table" or len(b["rows"]) < 4:
            out.append(b)
            continue
        rows = b["rows"]
        nc = b.get("ncols") or max(c["c"] + c["cs"] for r in rows for c in r)
        edges = [set() for _ in rows]
        cross = set()
        for r in rows:
            for c in r:
                for k in range(c["r"], min(len(rows), c["r"] + c["rs"])):
                    edges[k] |= {c["c"], c["c"] + c["cs"]}
                    if k > c["r"]:
                        cross.add(k)
        edges = [e - {0, nc} for e in edges]
        cut = None
        for ri in range(2, len(rows) - 1):
            if ri in cross or not rows[ri]:
                continue
            key = [(c["c"], c["cs"], _cell_key(c)) for c in rows[ri]]
            if len(key) >= 2 and key == [(c["c"], c["cs"], _cell_key(c)) for c in rows[0]] and all(k[2] for k in key) and \
                    not all(_rx110.fullmatch(k[2]) for k in key) and all(c["rs"] == 1 for c in rows[ri]):
                cut = ri
                break
            up = set().union(*edges[:ri])
            dn = edges[ri]
            if not up or not dn or edges[ri + 1] != dn or edges[ri - 1] != up or edges[ri - 2] != up or not all(_has_content(c) for c in rows[ri]):
                continue
            if not (up & dn):
                if (len(up) >= 2 and len(dn) >= 2) or (len(up) + len(dn) >= 3 and _head_look(rows[ri]) and not _head_look(rows[ri + 1])):
                    cut = ri
                    break
                continue
            if ri < 3 or ri + 2 >= len(rows) or edges[ri - 3] != up or edges[ri + 2] != dn or any(_rx110.fullmatch(_cell_key(c)) for c in rows[ri]):
                continue
            if (len(up - dn) >= 2 and len(dn - up) >= 2) or (all(e == dn for e in edges[ri:]) and _wide_block(rows[ri:]) != _wide_block(rows[:ri])):
                cut = ri
                break
        if cut is None:
            out.append(b)
            continue
        parts = []
        for x, y in ((0, cut), (cut, len(rows))):
            seg, nc2 = _compact_cols([[dict(c, r=c["r"] - x) for c in r] for r in rows[x:y]])
            if nc2 > 1 and all(not _has_content(c) and c["cs"] == 1 for r in seg for c in r if c["c"] + c["cs"] == nc2):
                seg = [[c for c in r if c["c"] + c["cs"] != nc2] for r in seg]
                nc2 -= 1
            parts.append(dict(b, rows=seg, ncols=nc2, _gapafter=1))
        out.append(parts[0])
        out.extend(_grid_cut([parts[1]]))
        fire("s-gridcut", "", row=cut)
    return out


def _gap_split(blocks):
    out = []
    for b in blocks:
        if b["t"] == "box":
            b["kids"] = _gap_split(b["kids"])
        if b["t"] != "table" or len(b["rows"]) < 3:
            out.append(b)
            continue
        rows = b["rows"]

        def _vb(r):
            return any(c.get("bv") and (c["bv"][0] or c["bv"][1]) for c in r)
        cuts = []
        for ri in range(1, len(rows) - 1):
            r = rows[ri]
            if not r or any(_has_content(c) or c.get("bv") is None or c["bv"][0] or c["bv"][1] for c in r):
                continue
            if any(c["r"] < ri < c["r"] + c["rs"] for r2 in rows for c in r2) or any(c["rs"] > 1 for c in r):
                continue
            if _vb(rows[ri - 1]) and _vb(rows[ri + 1]):
                cuts.append(ri)
        if cuts and cuts[0] < 2:
            cuts = cuts[1:]
        if cuts and len(rows) - cuts[-1] - 1 == 1 and sum(1 for c in rows[-1] if _has_content(c)) >= 3:
            cuts = cuts[:-1]
        if cuts:
            bnd = [-1] + cuts + [len(rows)]
            lens = [bnd[i + 1] - bnd[i] - 1 for i in range(len(bnd) - 1)]
            if sum(1 for x in lens if x == 1) * 2 > len(lens):
                cuts = []
        if not cuts:
            out.append(b)
            continue
        last = 0
        for ri in cuts + [len(rows)]:
            seg = [[dict(c, r=c["r"] - last) for c in r] for r in rows[last:ri]]
            if seg and any(_has_content(c) for r in seg for c in r):
                _kg = hconv(None, "keepgrid25") and _FMT[0] in ("docx", "odt", "rtf", "doc")
                seg, nc2 = _compact_cols(seg, _kg)
                out.append(dict(b, rows=seg, ncols=nc2 or b.get("ncols"), _gapseg=(last == 0), **({"_keepcols": True} if _kg else {})))
            last = ri + 1
        fire("s-gapsplit", "", cuts=len(cuts))
    return out


def _lift_prose_rows(blocks):
    out = []
    for b in blocks:
        if b["t"] == "box":
            b["kids"] = _lift_prose_rows(b["kids"])
        if b["t"] != "table" or len(b["rows"]) < 2:
            out.append(b)
            continue
        rows = b["rows"]
        nc = b.get("ncols") or max(c["c"] + c["cs"] for r in rows for c in r)
        cuts = []
        for ri, row in enumerate(rows):
            full = [c for c in row if _has_content(c)]
            if len(full) != 1 or nc < 2 or full[0]["cs"] < nc or full[0]["rs"] != 1:
                continue
            flat = _row_flat(full[0])
            if not flat or len(flat) < 3 or not all(k["t"] == "p" for k in flat) or not any(k.get("list") for k in flat):
                continue
            if any(c["r"] < ri < c["r"] + c["rs"] for r2 in rows for c in r2):
                continue
            _l0 = (flat[0].get("text") or "").strip()
            if _rx170.search(_l0) and len(_l0.split()) <= 3:
                continue
            cuts.append((ri, flat))
        if not cuts:
            out.append(b)
            continue
        last = 0
        for ri, flat in cuts + [(len(rows), None)]:
            seg = [[dict(c, r=c["r"] - last) for c in r] for r in rows[last:ri]]
            if hconv(None, "tabedge25") and seg:
                seg = _edge_trim(seg, last > 0, flat is not None, hconv(None, "tabedge25e"))
            if seg and any(_has_content(c) for r in seg for c in r):
                _kg = hconv(None, "keepgrid25") and _FMT[0] in ("docx", "odt", "rtf", "doc")
                seg, nc2 = _compact_cols(seg, _kg)
                out.append(dict(b, rows=seg, ncols=nc2 or b.get("ncols"), **({"_keepcols": True} if _kg else {})))
            if flat is not None:
                fire("s-tabprose", flat[0].get("text", "")[:80], paras=len(flat))
                out.extend(flat)
            last = ri + 1
    return out


def _t0ok(b, ri, out, run, first):
    k = run[0]
    return ri == 0 and len(run) == 1 and _FMT[0] in ("docx", "odt", "rtf", "doc") and first.endswith(".") and not SENT_END.search(first[:-1]) and \
        (k.get("style") or {}).get("bold") and (k.get("pinfo") or {}).get("align") in ("CENTER", "CENTRE", "center", "centre") and \
        not any(x["t"] != "p" or (x.get("text", "").strip() and x.get("role") not in ("header", "footer")) for x in out) and \
        not any(c.get("shade") for c in b["rows"][0])


def _lift_title_rows(blocks, body_sz):
    out = []
    for b in blocks:
        if b["t"] == "box":
            b["kids"] = _lift_title_rows(b["kids"], body_sz)
        if b["t"] == "table" and (len(b["rows"]) >= 3 or (len(b["rows"]) == 2 and b.get("_gapseg") and hconv(None, "gapsplitx"))):
            nc = b.get("ncols") or max(c["c"] + c["cs"] for r in b["rows"] for c in r)
            nr = len(b["rows"])
            for ri in (nr - 1, 0):
                row = b["rows"][ri]
                if ri > 0 and _FMT[0] == "odt" and hconv(None, "odtttlast"):
                    _ab = b["rows"][ri - 1]
                    if len(_ab) == nc and all(c["cs"] == 1 and c["rs"] == 1 for c in _ab):
                        continue
                logo = ri == 0 and len(row) == 2 and all(c["rs"] == 1 for c in row) and nc >= (2 if hconv(None, "logo2") else 4) and \
                    sum(1 for c in row if any(k["t"] == "p" and k.get("text", "").strip() for k in c["kids"])) == 1 and \
                    sum(1 for c in row if any(k["t"] == "figure" for k in c["kids"]) and not any(k["t"] == "p" and k.get("text", "").strip() for k in c["kids"])) == 1 and \
                    all(_row_flat(c) is not None for c in row)
                if not logo and (len(row) != 1 or row[0]["cs"] < nc or nc < 2 or row[0]["rs"] != 1):
                    continue
                flat = [k for c in sorted(row, key=lambda c: c["c"]) for k in (_row_flat(c) or [])] if logo else _row_flat(row[0])
                if not flat:
                    continue
                if hconv(None, "bandmerge") and ri == 0 and not logo and _FMT[0] in ("hwp", "hwpx") and len(flat) >= 3 \
                        and flat[0]["t"] == "figure" and flat[-1]["t"] == "figure":
                    continue
                sz_of = lambda k: (k.get("style") or {}).get("size", 0)
                big = [k for k in flat if k["t"] == "p" and sz_of(k) >= SZ_TITLE * body_sz]
                if not big:
                    continue
                i0 = flat.index(big[0])
                if _FMT[0] == "odt" and hconv(None, "odttbold") and not (big[0].get("style") or {}).get("bold"):
                    continue
                run = []
                for k in flat[i0:]:
                    if k["t"] == "p" and sz_of(k) >= SZ_TITLE * body_sz and abs(sz_of(k) - sz_of(big[0])) < 0.3:
                        run.append(k)
                    else:
                        break
                if logo and nc < 4:
                    run = run[:1]
                    for k in flat[i0 + 1:]:
                        if k["t"] == "p":
                            k["_nomerge"] = True
                first = _rx30.sub(" ", " ".join(k["text"].split("\n")[0] for k in run)).strip()
                if len(first) > 100 or len(first) < 4 or (SENT_END.search(first) and not (hconv(None, "tabtitle0") and _t0ok(b, ri, out, run, first))) or len(run) > 3:
                    continue
                if hconv(None, "captab") and _rx176.match(first):
                    continue
                if logo and nc < 4 and (len(_rx30.sub("", first)) <= 8 and not _rx150.search(first)):
                    continue
                if logo and nc >= 4 and hconv(None, "hwplogolbl") and _FMT[0] in ("hwp", "hwpx") and len(_rx30.sub("", first)) <= 8 and not _rx150.search(first):
                    fire("tabtitle-keep", first)
                    continue
                if hconv(None, "tabtitlepos") and ri == 0 and not logo and _FMT[0] in ("docx", "odt", "rtf", "doc") and not any(c.get("shade") for c in row) and \
                        (any(x["t"] == "table" for x in out) or
                         any(x["t"] == "p" and (len(x.get("text", "").split()) >= 8 or SENT_END.search(x.get("text", "").strip())) and not x.get("outline") and not x.get("banner") for x in out)):
                    fire("tabtitle-keep", first)
                    continue
                head = dict(run[0], banner=True)
                if len(run) > 1:
                    head["text"] = " ".join(k["text"].strip() for k in run)
                    head["merged_lines"] = len(run)
                tail = [k for k in flat if k not in run]
                rest = [r for j, r in enumerate(b["rows"]) if j != ri]
                if ri == 0:
                    for r in rest:
                        for c in r:
                            c["r"] -= 1
                rest, nc2 = _compact_cols(rest)
                t2 = dict(b, rows=rest, ncols=nc2 or b.get("ncols"))
                fire("s-tabtitle", first, prev=[(x["t"], (x.get("text") or "")[:50]) for x in out[-4:]], npre=len(out), ri=ri, nr=nr, nc=nc, shade=[c.get("shade") for c in row], size=sz_of(run[0]), body=body_sz, bold=bool((run[0].get("style") or {}).get("bold")), fmt=_FMT[0])
                pre = [k for k in flat[:i0]]
                grp = pre + [head] + [k for k in flat[i0 + len(run):]]
                t2s = [t2]
                if logo and hconv(None, "logo2"):
                    t2s = [x for y in _lift_head_rows([dict(t2, _nc_ok=True)]) for x in (degen_tables([y]) if y["t"] == "table" else [y])]
                out.extend(grp + t2s if ri == 0 else t2s + grp)
                b = None
                break
            if b is None:
                continue
        out.append(b)
    return out


SZ_TITLE = 1.15


NUM_ONLY_RE = _rx177


def _merge_number_only(bl):
    out = []
    for b in bl:
        if b["t"] == "box":
            b["kids"] = _merge_number_only(b["kids"])
        if out and b["t"] == "p" and out[-1]["t"] == "p" and NUM_ONLY_RE.match(out[-1].get("text", "")) and \
                b.get("role", "paragraph") == "paragraph" and out[-1].get("role", "paragraph") == "paragraph" and \
                not out[-1].get("list") and not b.get("list") and 0 < len(b["text"].strip()) <= 40 and "\n" not in b["text"] and \
                not SENT_END.search(b["text"]):
            sa, sb = out[-1].get("style") or {}, b.get("style") or {}
            if abs(sa.get("size", 0) - sb.get("size", 0)) < 0.3 and bool(sa.get("bold")) == bool(sb.get("bold")) and \
                    (out[-1].get("pinfo") or {}).get("align") == (b.get("pinfo") or {}).get("align"):
                out[-1]["text"] = out[-1]["text"].strip() + " " + b["text"].strip()
                fire("s-hnumjoin", out[-1]["text"])
                continue
        out.append(b)
    return out


def split_item_lines(blocks):
    out = []
    for b in blocks:
        if b["t"] == "box":
            b["kids"] = split_item_lines(b["kids"])
        if b["t"] != "p" or b.get("list") or b.get("outline") or b.get("role", "paragraph") != "paragraph" or \
                "\n" not in b.get("text", "").strip():
            out.append(b)
            continue
        lines = b["text"].split("\n")
        segs = [[lines[0]]]
        for x in lines[1:]:
            y = x.replace("\t", " ")
            if (ENUM_RE.match(y) or BULLET_RE.match(y) and y.strip()[:1] not in "-–—*+") and not NOTE_RE.match(y):
                segs.append([x])
            else:
                segs[-1].append(x)
        segs = [g for g in segs if "".join(g).strip()]
        y0 = segs[0][0].replace("\t", " ") if segs else ""
        opens = bool(ENUM_RE.match(y0) or BULLET_RE.match(y0))
        if len(segs) < 2 or (not opens and len(segs) < 3):
            out.append(b)
            continue
        fire("s-brkitems", b["text"][:160], parts=len(segs))
        for g in segs:
            raw = "\n".join(g).strip("\n")
            nb = {k: v for k, v in b.items() if k not in ("text", "cols", "links")}
            nb["text"] = raw.strip()
            if "\t" in raw.strip("\t \n"):
                nb["cols"] = [x.strip() for x in _rx178.split(raw.strip())]
            out.append(nb)
    return out


def _lift_lead_title(blocks, body_sz):
    for bi, b in enumerate(blocks):
        if b["t"] == "p" and b.get("text", "").strip() and b.get("role", "paragraph") not in ("footer", "header"):
            return blocks
        if b["t"] != "table":
            continue
        rows = b["rows"]
        if len(rows) < 3:
            return blocks
        row = rows[0]
        if any(c["rs"] != 1 for c in row):
            return blocks
        txt = [c for c in row if any(k["t"] == "p" and k.get("text", "").strip() for k in c["kids"])]
        if len(txt) != 1 or any(_row_flat(c) is None for c in row):
            return blocks
        if hconv(None, "mastkeep") and _FMT[0] in ("hwp", "hwpx") and all(all(c.get("bv") or (False,)) for c in row):
            return blocks
        flat = _row_flat(txt[0])
        ps = [k for k in flat if k["t"] == "p"]
        if not (2 <= len(ps) <= 4) or len(ps) != len(flat):
            return blocks
        for k in ps:
            st = k.get("style") or {}
            t = _rx30.sub(" ", k["text"]).strip()
            if not (st.get("bold") or st.get("size", 0) >= SZ_TITLE * body_sz) or len(t) > 100 or len(t) < 3 or \
                    SENT_END.search(t) or k.get("list") or "\n" in k["text"].strip():
                return blocks
        rest = [[dict(c, r=c["r"] - 1) for c in r] for r in rows[1:]]
        fig = [k for c in row for k in c["kids"] if k["t"] == "figure"]
        rest, nc2 = _compact_cols(rest)
        t2 = dict(b, rows=rest, ncols=nc2 or b.get("ncols"))
        fire("s-leadtitle", _rx30.sub(" ", ps[0]["text"]).strip()[:80], lines=len(ps))
        ps = [dict(k, leadline=i + 1) for i, k in enumerate(ps)]
        if hconv(None, "leadfigord"):
            tc = txt[0]["c"]
            figb = [k for c in sorted(row, key=lambda c: c["c"]) if c["c"] < tc for k in c["kids"] if k["t"] == "figure"]
            figa = [k for c in sorted(row, key=lambda c: c["c"]) if c["c"] > tc for k in c["kids"] if k["t"] == "figure"]
            return blocks[:bi] + figb + ps + figa + [t2] + blocks[bi + 1:]
        return blocks[:bi] + ps + fig + [t2] + blocks[bi + 1:]
    return blocks


def _cell_key(cell):
    out = []

    def walk(kids):
        for k in kids:
            if k["t"] == "p":
                out.append(_rx30.sub("", k.get("text", "")))
            elif k["t"] == "figure":
                out.append("<fig>")
            elif k["t"] == "box":
                walk(k["kids"])
            else:
                out.append("<" + k["t"] + ">")
    walk(cell.get("kids", []))
    return "".join(out)


_TS24 = [False]
_ODTSEP = [False]


def _new_card(ra, rb):
    def labels(rows):
        out = [_rx179.sub("", _cell_key(c)) for r in rows[1:] for c in r if c["c"] == 0]
        return [x for x in out if re.search(r"[^\W\d_]", x)]
    la, lb = labels(ra), labels(rb)
    if len(set(lb)) < 2 or len(set(lb)) < 0.6 * len(lb) or len(set(la)) < 0.6 * len(la):
        return False
    k = n = 0
    for x in lb:
        if x in la[k:]:
            k += la[k:].index(x) + 1
            n += 1
    return 3 * n >= 2 * len(lb)


def _tab_cont(blocks):
    out = []
    for b in blocks:
        if b["t"] == "box":
            b["kids"] = _tab_cont(b["kids"])
        if b["t"] == "table" and len(b["rows"]) >= 2 and not (_ODTSEP[0] and not b.get("cont")):
            j = len(out) - 1
            while j >= 0 and out[j]["t"] == "p" and not out[j].get("text", "").strip() and not out[j].get("list"):
                j -= 1
            a = out[j] if j >= 0 else None
            if a is not None and a["t"] == "table" and len(a["rows"]) >= 2 and _TS24[0]:
                gap = out[j + 1:]
                gapn = len(gap) + (b.get("gapn") or 0)
                pb = any(e.get("pbrk") for e in gap) or bool(b.get("gappb")) or bool(b.get("pbrk"))
                ra, rb = a["rows"], b["rows"]
                nca = a.get("ncols") or max(c["c"] + c["cs"] for r in ra for c in r)
                ncb = b.get("ncols") or max(c["c"] + c["cs"] for r in rb for c in r)
                def _sg(row):
                    return {x for c in row for x in (c["c"], c["c"] + c["cs"])}
                if (gapn == 0 or (gapn == 1 and pb)) and nca == ncb and nca >= 2 and pb and len(rb[0]) >= 2 and not (hconv(None, "tabcard") and _new_card(ra, rb)) and                         _sg(ra[-1]) == _sg(rb[0]) and                         not any(c["r"] + c["rs"] > len(ra) for r in ra for c in r) and                         not any(c["r"] + c["rs"] > len(rb) for r in rb for c in r):
                    n0 = len(ra)
                    skip = 0
                    if len(rb) >= 2 and all(c["rs"] == 1 for c in rb[0]) and                             [(c["c"], c["cs"], _cell_key(c)) for c in ra[0]] == [(c["c"], c["cs"], _cell_key(c)) for c in rb[0]]:
                        skip = 1
                    rest = [[dict(c, r=c["r"] + n0 - skip) for c in r] for r in rb[skip:]]
                    out[j] = dict(a, rows=ra + rest)
                    del out[j + 1:]
                    fire("s-tabsep24", "pagejoin", rows=len(rb))
                    continue
                if gapn >= 1 and not (gapn == 1 and pb):
                    out.append(b)
                    continue
            if a is not None and a["t"] == "table" and a.get("_gapafter") and a.get("page") == b.get("page") and hconv(None, "tabgap"):
                out.append(b)
                continue
            if a is not None and a["t"] == "table" and a.get("page") == b.get("page") and hconv(None, "tabcontpb") and \
                    not (b.get("cont") or b.get("pbrk") or b.get("gappb") or any(e.get("pbrk") for e in out[j + 1:])):
                out.append(b)
                continue
            if a is not None and a["t"] == "table" and len(a["rows"]) >= 2:
                ra, rb = a["rows"], b["rows"]
                nca = a.get("ncols") or max(c["c"] + c["cs"] for r in ra for c in r)
                ncb = b.get("ncols") or max(c["c"] + c["cs"] for r in rb for c in r)
                h0, h1 = ra[0], rb[0]
                ka = [(c["c"], c["cs"], _cell_key(c)) for c in h0]
                kb = [(c["c"], c["cs"], _cell_key(c)) for c in h1]
                if nca == ncb and ka == kb and len(ra) >= 3 and nca >= 2 and len(h0) >= 2 and not (hconv(None, "tabcard") and _new_card(ra, rb)) and all(_rx179.sub("", x[2]) for x in ka) and all(c["rs"] == 1 for c in h0 + h1) and                         len(rb) >= 2 and not any(c["r"] + c["rs"] > len(ra) for r in ra for c in r):
                    n0 = len(ra)
                    rest = [[dict(c, r=c["r"] - 1 + n0) for c in r] for r in rb[1:]]
                    out[j] = dict(a, rows=ra + rest)
                    del out[j + 1:]
                    fire("s-tabcont", "".join(x[2] for x in ka)[:60])
                    continue
        out.append(b)
    return out


_HF_CHROME_RE = _rx180


def _hwp_onepage_hf(blocks):
    pg = {b.get("page", 1) for b in blocks if isinstance(b, dict) and b.get("t") == "p"}
    hf = [b for b in blocks if b.get("t") == "p" and b.get("role") in ("header", "footer")]
    if any(b.get("_nolayout") for b in hf) and hconv(None, "hwonepagelay"):
        return blocks
    if not hf or max(pg or {1}) > 1 or any(b.get("t") == "break" for b in blocks):
        return blocks
    if sum(len(b.get("text", "")) for b in blocks if b.get("t") == "p" and b.get("role") not in ("header", "footer")) > 3500:
        return blocks
    keep, tail = [], []
    for b in blocks:
        if b in hf:
            tx = _rx30.sub(" ", b.get("text", "")).strip()
            if len(tx) < 3 or len(tx) > 160 or _rx181.fullmatch(tx) or _HF_CHROME_RE.search(tx):
                keep.append(b)
                continue
            nb = dict(b, role="paragraph", text=tx)
            fire("s-hwonepagehf", tx[:60])
            (tail if b["role"] == "footer" else keep).append(nb)
        else:
            keep.append(b)
    return keep + tail


def _stamp_srcrows(blocks):
    for b in blocks:
        if not isinstance(b, dict):
            continue
        if b.get("t") == "table" and "_srcrows" not in b:
            b["_srcrows"] = max(len(b.get("rows", [])),
                                max((c.get("rs", 1) for row in b.get("rows", []) for c in row), default=1))
        if b.get("t") == "box":
            _stamp_srcrows(b.get("kids", []))
    return blocks


def _is_auth(b):
    if b.get("t") != "p" or b.get("in_cell") or b.get("list") or not (b.get("text") or "").strip():
        return False
    return bool(b.get("outline") or HEADSTYLE_RE.search((b.get("pinfo") or {}).get("style_name") or ""))


_rx_lsd = re.compile(r"^(?P<n>.*\D)\s*(?P<d>[2-9])$")


def _style_list_depth(blocks):
    for b, _top in _iter_paras(blocks):
        li = b.get("list")
        if li and li.get("explicit") and not li.get("level") and (b.get("nkey") or (None, 0))[1] == 0:
            m = _rx_lsd.match((b.get("pinfo") or {}).get("style_name") or "")
            if m:
                li["level"] = int(m.group("d")) - 1
                fire("s-lsdepth", (b.get("text") or "")[:40])


def _declared_shaped(b):
    return bool(b.get("t") == "p" and b.get("_authlv") and not b.get("in_cell") and not b.get("list") and (b.get("text") or "").strip()
                and _is_heading_text(_rx58.sub(" ", b.get("text") or ""), 150))


def _decl_line(b):
    t = (b.get("text") or "").strip()
    return bool(b.get("t") == "p" and b.get("_authlv") and b.get("role", "paragraph") == "paragraph" and not b.get("in_cell") and not b.get("list")
                and "\n" not in t and _rx111.search(t) and 0 < len(t) <= (150 if SENT_END.search(t) else 300))


_CONTACT_RE = re.compile(r"(?i)[\W_]*(?:contact|enquir(?:y|ies)|tel(?:ephone)?|phone|e-?mail|fax|\ubb38\s*\uc758(?:\ucc98)?|\uc5f0\ub77d\ucc98|\ub2f4\ub2f9(?:\uc790)?|\uc804\ud654)\s*[:\uff1a]")
_ANNEX_ID = re.compile(r"(?i)[\[<(【〈]?\s*(?:annex(?:e|ure)?|appendix|schedule|attachment|enclosure|붙\s*임|별\s*첨|별\s*지|별\s*표|부\s*록|첨\s*부|참\s*고)\s*(?:(?:제\s*)?#?\s*\d|\s[a-z]\b|\s[ivx]+\b)")
_ANNEX_WIDE = re.compile(r"(?i)(?:[\[<(【〈]\s*(?:annex(?:e|ure)?|appendix|attachment|enclosure|붙\s*임|별\s*첨|별\s*지|별\s*표|부\s*록|첨\s*부|참\s*고)\s*(?:[#\-–]?\s*\d+)?\s*[\]>)】〉]|(?:annex(?:e|ure)?|appendix|attachment|enclosure|붙\s*임|별\s*첨|별\s*지|별\s*표|부\s*록|첨\s*부|참\s*고)\s*[#\-–]\s*\d+\s*[.:)]?)\s*\S\S")
_ANNEX_OWN = re.compile(r"(?:붙\s*임|별\s*첨|별\s*지|부\s*록)(?:\s*[:.]\s*|\s+)(?!.*\d\s*부\W*(?:끝)?\W*$)[^\s\d].*\S")
_ANNEX_WORD = re.compile(r"(?i)\W*(?:annex(?:e|ure)?|appendix|schedule|attachment|enclosure|\ubd99\s*\uc784|\ubcc4\s*\ucca8|\ubcc4\s*\uc9c0|\ubcc4\s*\ud45c|\ubd80\s*\ub85d|\ucca8\s*\ubd80|\ucc38\s*\uace0|(?:\ubcf4\ub3c4|\uc124\uba85|\ud574\uba85|\ucc38\uace0)\s*\uc790\ub8cc|(?:press|news)\s+release)?[\s\d:.\u2013-]*(?:[a-z]|[ivx]+)?\W*$")
_QUESTION = re.compile(r"^.{8,}(?:(?:\uc778|\ub294|\uc740|\uc744|\ud55c|\ub41c|\ub420|\ud560)\uc9c0|\ub098\uc694|\uae4c\uc694|\uc2b5\ub2c8\uae4c|\ub294\uac00|(?:\ubb34\uc5c7|\ub204\uad6c|\uc5b8\uc81c|\uc5bc\ub9c8)\uc778\uac00|\uc5b4\ub5a4\uac00)[\s\"'\u201d\u2019)\]\u300d.]*$")
_QMARK = re.compile(r"[?\uff1f][\s\"'\u201d\u2019)\]\u300d.]*$")
_DATE_LINE = re.compile(r"(?i)^\W*(?:\d{4}\s*[.\ub144/-]\s*\d{1,2}\s*[.\uc6d4/-]\s*(?:\d{1,2}\s*[.\uc77c]?)?|\d{1,2}(?:st|nd|rd|th)?\s+[a-z]{3,9}\.?,?\s+\d{4}|[a-z]{3,9}\.?\s+\d{1,2}(?:st|nd|rd|th)?,?\s+\d{4})\W*$")
_CLOSING = re.compile(r"(?i)^\W*see\s+(?:also\b|(?:annex|appendix|page|table|figure)\b)|^\s*\([^()]*\)\W*$|^\W*(?:\ub05d|\uc774\uc0c1|end(?:\s+of\s+(?:the\s+)?(?:document|report|file|text))?|fin)?\W*$|\u00a9|copyright|all\s+rights\s+reserved|^\W*(?:[^:\uff1a]{2,14}[:\uff1a]\s*)?\d{4}\s*[.\ub144/-]\s*\d{1,2}\s*[.\uc6d4/-]\s*\d{1,2}\s*[.\uc77c]?\W*(?:\([^)]{1,4}\))?\W*$")


def is_question(t):
    t = (t or "").strip()
    return _QMARK.search(t) is not None or (num_family(t) is not None or re.match(r"(?:Q|\ubb38|\uc9c8\ubb38)\s*\d*[.)]?\s", t) is not None) and _QUESTION.search(t) is not None


_PGNUM_END = re.compile(r"\S[\s.\u00b7\u2026]+(\d{1,3})\s*$")


def contents_ids(seq):
    out, run = set(), []

    def close():
        if len(run) >= 4 and hconv(None, "tocline"):
            seen = _TocLines()
            for k, b in enumerate(run):
                t = (b.get("text") or "").strip()
                e = _toc_entry(t)
                if _PGNUM_END.search(t) is None and e in seen:
                    del run[k:]
                    break
                seen.add(e)
        if len(run) >= 4:
            pg = [(k, int(m.group(1))) for k, b in enumerate(run) for m in [_PGNUM_END.search((b.get("text") or "").strip())] if m]
            if len(pg) >= 3 and len(pg) * 2 >= len(run) and len({n for _, n in pg}) >= 2 and all(y[1] >= x[1] for x, y in zip(pg, pg[1:])) and \
                    len({_toc_entry(run[k]["text"]) for k, _ in pg}) * 2 > len(pg):
                a = pg[0][0]
                while a and num_family((run[a - 1].get("text") or "").strip()):
                    a -= 1
                out.update(id(b) for b in run[a:pg[-1][0] + 1])
        run.clear()
    for b in seq:
        t = (b.get("text") or "").strip() if b["t"] == "p" else None
        if b["t"] == "break" or t == "":
            continue
        if t is None or len(t) > 100 or "\n" in t:
            close()
            continue
        run.append(b)
    close()
    return out


def _in_shape(b):
    if b["t"] == "box":
        return [k for k in _seq(b["kids"]) if k["t"] != "figure" and (k["t"] != "p" or (k.get("text") or "").strip())]
    return [b] if b["t"] == "p" and b.get("_shp") else None


def box_ends(blocks):
    ks = [k for b in blocks for k in [_in_shape(b)] if k]
    return {id(k[-1]) for n, k in enumerate(ks) if k[-1]["t"] == "p" and not (k[-1].get("_shp") and n + 1 < len(ks) and ks[n + 1][0].get("_shp") == k[-1]["_shp"])}


def drawing_ids(blocks):
    long_ = lambda k: k["t"] == "p" and len(k.get("text") or "") >= 60
    parts = [(b, _in_shape(b)) for b in blocks if b["t"] != "figure" and not (b["t"] == "p" and not ((b.get("text") or "").strip() and b.get("role", "paragraph") in ("paragraph", "heading")))]
    if sum(long_(k) for _, ks in parts for k in ks or ()) > sum(long_(b) for b, ks in parts if ks is None):
        return set()
    out, run, cover = set(), [], 2

    def close():
        if len({k for k, _ in run}) >= 2:
            out.update(id(p) for _, p in run)
        run.clear()
    for n, (b, ks) in enumerate(parts):
        if ks is None or any(k["t"] != "p" or long_(k) for k in ks):
            close()
            if ks is None:
                cover = 0 if long_(b) else max(0, cover - bool(b.get("_authlv")))
        elif not cover:
            run.extend((b.get("_shp") or -n - 1, k) for k in ks)
    close()
    return out


def contents_styled(seq):
    out, run = set(), []
    for b in [*seq, {"t": "end"}]:
        if b["t"] in ("p", "break") and not (b.get("text") or "").strip():
            continue
        if b["t"] == "p" and _toc_styled(b):
            run.append(b)
            continue
        if len(run) >= 3 and 2 * sum(1 for x in run if re.search(r"(?:\d|\b[ivxl]{1,6})\s*$", x["text"])) >= len(run):
            out.update(id(x) for x in run)
        run = []
    return out


_TCL_HEAD = re.compile(r"(?i)^\W*(?:(?:(?:table|list|index)\s+of\s+)?(?:contents?(?:\s+page)?|(?:tables|figures|charts|illustrations|annexes|appendices)(?:(?:\s*[,/&]\s*|\s+and\s+)(?:tables|figures|charts|illustrations|annexes|appendices)){0,3})|index|(?:\ud45c|\uadf8\ub9bc)?\s*\ubaa9\s*\ucc28|\ucc28\s*\ub840)\W*$")
_TCL_LABEL = re.compile(r"(?i)^\s*[\[(<]?\s*(\uc81c\s*\d+\s*[\uc7a5\uc808\uc870\ud3b8\ubd80]|(?:chapter|part|section|annex|appendix|schedule)\s+(?:\d+|[a-z]\b|[ivx]+\b)|[\u2160-\u217b]|\d{1,3}(?:[.-]\d{1,3})*|[ivx]{1,5}(?=[.)])|[a-z](?=[.)])|[\uac00-\ud7a3](?=[.)])|[\u2460-\u2473])[\s.):>\]-]+")
_TCL_TAIL = re.compile(r"[\s.\u00b7\u2026_-]+\d{1,3}\s*$")


def _toc_entry(t):
    t = _TCL_TAIL.sub("", t.strip())
    m = _TCL_LABEL.match(t)
    return (re.sub(r"\s+", "", m.group(1)).lower() if m else "", re.sub(r"[\W_]+", "", t[m.end():] if m else t).lower())


def _label_before(a, b):
    if a[:1].isdigit() and b[:1].isdigit():
        x, y = ([int(n) for n in re.findall(r"\d+", t)] for t in (a, b))
        return x < y
    return len(a) == len(b) == 1 and a.isalpha() and b.isalpha() and a < b


class _TocLines(object):
    def __init__(self):
        self.key, self.lab = {}, {}

    def add(self, e):
        if e[1]:
            self.key.setdefault(e[1], set()).add(e[0])
            self.lab.setdefault(e[0], []).append(e[1])

    def __contains__(self, e):
        n, t = e
        if not t:
            return False
        labs = self.key.get(t)
        if labs and (not n or n in labs or "" in labs):
            return True
        return n != "" and len(t) >= 5 and any(len(x) >= 5 and (x.startswith(t) or t.startswith(x)) for x in self.lab.get(n, ()))


def contents_again(seq, cands, known=()):
    cand = {id(c) for c in cands}
    out, run, runs = set(), [], []
    if not any(b["t"] == "p" and len(b.get("text") or "") <= 200 and _TCL_HEAD.match((b.get("text") or "").strip()) for b in seq):
        n = 0
        for b in seq:
            if b["t"] == "p" and 0 < len(b.get("text") or "") <= 200 and _TCL_LABEL.match(_TCL_TAIL.sub("", b["text"].strip())):
                n += 1
                if n == 3:
                    break
        if n < 3:
            return out
    memo = {}

    def _toc_entry(t, full=globals()["_toc_entry"]):
        e = memo.get(t)
        if e is None:
            e = memo[t] = full(t)
        return e
    for n, b in enumerate(seq):
        t = (b.get("text") or "").strip() if b["t"] == "p" else None
        if b["t"] == "break" or t == "":
            continue
        if t is None or len(t) > 120 or "\n" in t:
            if len(run) >= 4:
                runs.append(run)
            run = []
        else:
            run.append((n, b, _toc_entry(t), bool(_TCL_HEAD.match(t))))
    if len(run) >= 4:
        runs.append(run)
    if not runs:
        return out
    short = None
    old = _TocLines()
    for run in runs:
        k = next((i for i, x in enumerate(run) if x[3]), None)
        ent, seen = [], _TocLines()
        for x in run[k + 1:] if k is not None else run:
            if id(x[1]) not in known and (x[2] in seen or x[2] in old):
                break
            ent.append(x)
            seen.add(x[2])
        for x in run:
            if id(x[1]) in known:
                old.add(x[2])
        if len(ent) < 3:
            continue
        labelled = sum(1 for x in ent if x[2][0])
        if k is None and labelled < 3:
            continue
        after, later = ent[-1][0], _TocLines()
        if short is None:
            short = [(n, id(b) in cand, _toc_entry(b["text"])) for n, b in enumerate(seq) if b["t"] == "p" and 0 < len((b.get("text") or "").strip()) <= 150]
        for n, c, e in short:
            if n > after and (k is not None or c):
                later.add(e)
        hit = [i for i, x in enumerate(ent) if x[2] in later]
        if sum(1 for x in ent if id(x[1]) in cand) * 2 <= len(ent):
            while hit and id(ent[hit[-1]][1]) in cand and id(ent[hit[-1]][1]) not in known:
                hit.pop()
        if len(hit) < 3:
            continue
        a, z = hit[0], hit[-1]
        if 2 * len(hit) < z - a + 1 or k is None and (len(hit) < 4 or 10 * len(hit) < 7 * (z - a + 1) or sum(1 for i in hit if ent[i][2][0]) < 3):
            continue
        while a and _label_before(ent[a - 1][2][0], ent[a][2][0]):
            a -= 1
        while z + 1 < len(ent) and _label_before(ent[z][2][0], ent[z + 1][2][0]):
            z += 1
        for x in ent[a:z + 1]:
            out.add(id(x[1]))
            old.add(x[2])
    return out


_ADDRESS = re.compile(r"(?i)https?://|\bwww\.[\w-]|\S@[\w-]+\.\w{2,}")


def _guess_filter(cands, seq, body_sz):
    order = {id(x): n for n, x in enumerate(seq)}
    free = lambda c: not c.get("_authlv") and not c.get("outline") and not c.get("is_title") and not c.get("_banner") and id(c) in order  # noqa: E731
    annex = lambda c: any(r.match((c.get("text") or "").strip()) for r in (_ANNEX_ID, _ANNEX_WIDE, _ANNEX_OWN))  # noqa: E731
    size = lambda c: (c.get("style") or {}).get("size", body_sz)  # noqa: E731
    align = lambda c: ((c.get("pinfo") or {}).get("align") or "").upper()  # noqa: E731
    look = lambda c: (bool((c.get("style") or {}).get("bold")), align(c) if align(c) in ("CENTER", "RIGHT", "END") else "")  # noqa: E731
    drop = set()

    def out(c, why):
        drop.add(id(c))
        fire("s-guessnot", (c.get("text") or "")[:60], why=why)
    toc = {id(b) for b in seq if b.get("_tocl")} if hconv(None, "tocline") else contents_ids(seq)
    first = True
    for c in cands:
        t = (c.get("text") or "").strip()
        if free(c) and CAPTION_RE.match(t):
            out(c, "caption")
        elif free(c) and id(c) in toc:
            out(c, "contents")
        elif free(c) and t[:1] == "\u00a9":
            out(c, "imprint")
        elif free(c) and _ADDRESS.search(t) and _r7("addrline"):
            out(c, "address")
        elif free(c) and align(c) in ("RIGHT", "END") and not num_family(t) and not annex(c) and not first and size(c) < 1.3 * body_sz:
            out(c, "right")
        else:
            first = False
    ids = {id(c): c for c in cands}
    if len(cands) - len(drop) >= 2:
        nod = lambda c: re.sub(r"\d+", "#", re.sub(r"\s+", "", c.get("text") or ""))  # noqa: E731
        for x in reversed(seq):
            if x["t"] == "p" and (not (x.get("text") or "").strip() or x.get("role") in ("header", "footer", "footnote")):
                continue
            if x["t"] == "p" and id(x) in ids and (id(x) in drop or free(x) and not annex(x)):
                if id(x) not in drop:
                    twins = [c for c in cands if c is not x and free(c) and nod(c) == nod(x)]
                    up = next((y for y in reversed(seq[:order[id(x)]]) if y["t"] != "p" or (y.get("text") or "").strip()), None)
                    signed = up is not None and up["t"] == "p" and _DATE_LINE.match(up["text"].strip()) is not None
                    if not (_CLOSING.search(x["text"].strip()) or _CONTACT_RE.match(x["text"].strip()) or signed) and (not twins and (size(x) >= body_sz + 1 or num_family(x["text"])) or any(
                            c is not x and id(c) not in drop and not any(c is w for w in twins) and look(c) == look(x) and abs(size(c) - size(x)) < 0.3 for c in cands)):
                        break
                    if twins:
                        def pic(c):
                            k = order[id(c)]
                            near = [y for y in (next((z for z in reversed(seq[:k]) if z["t"] != "p" or (z.get("text") or "").strip()), None), _next_content(seq, k)) if y]
                            return any(y["t"] == "figure" for y in near)
                        if not all(pic(c) for c in twins):
                            break
                        for c in twins:
                            out(c, "under a picture")
                    out(x, "end")
                continue
            if x["t"] == "p" and align(x) in ("RIGHT", "END") and not x.get("list"):
                continue
            break
    left = [c for c in cands if id(c) not in drop]
    if len(left) >= 4 and free(left[1]) and align(left[1]) == "CENTER" and not num_family(left[1]["text"]) and not annex(left[1]) and \
            not _ANNEX_WORD.match(left[0]["text"].strip()) and left[0].get("page") == left[1].get("page"):
        c, rest = left[1], left[2:]
        i0, i1 = order.get(id(left[0]), -1), order[id(c)]
        between = [x for x in seq[i0 + 1:i1] if x["t"] != "p" or (x.get("text") or "").strip()]
        nx = next((x for x in seq[i1 + 1:] if x["t"] != "p" or (x.get("text") or "").strip()), None)
        if i0 >= 0 and not between and nx is not None and id(nx) in ids and all(size(x) < size(c) for x in rest) and size(left[0]) > size(c):
            out(c, "under title")
    left = [c for c in cands if id(c) not in drop]
    lone = [c for c in left if free(c) and not annex(c) and size(c) < body_sz + 0.75 and not num_family(c["text"]) and not c.get("banner") and (
        c.get("hinfo", {}).get("src") == "bold" or (c.get("hinfo", {}).get("src") == "attach" and not re.search(r"[\d\[\]<>()]", c["text"])))]
    if 1 <= len(lone) <= 2 and sum(1 for c in left if size(c) >= body_sz + 1 or num_family(c["text"]) or c.get("_authlv")) >= 3:
        at = [n for n, c in enumerate(left) if any(c is x for x in lone)]
        parts = _r7("twoparts") and len(lone) == 2 and at[1] == at[0] + 1 and look(lone[0]) == look(lone[1]) and abs(size(lone[0]) - size(lone[1])) < 0.3
        for c in lone:
            k = order[id(c)]
            nx = _next_content(seq, k)
            if nx is None or nx["t"] != "p" or id(nx) in ids or (nx.get("style") or {}).get("bold"):
                continue
            t = c["text"].strip()
            if _count_norm(seq, _rx131.sub("", t).lower(), 2) >= 2:
                continue
            pv = next((x for x in reversed(seq[:k]) if x["t"] != "p" or (x.get("text") or "").strip()), None)
            if BRACKET_RE.match(t) or t[:1] in "<\u3008[\u3010" or align(c) == "CENTER":
                continue
            hd = next((h for h in reversed(left) if order.get(id(h), k) < k and h not in lone), None)
            peers = [h for h in left if hd is not None and h is not hd and h not in lone and (
                (num_family(h["text"]) and num_family(h["text"]) == num_family(hd["text"])) or abs(size(h) - size(hd)) < 0.3)]
            inside = hd is not None and peers and (size(hd) >= size(c) + 1 or num_family(hd["text"])) and (hd is not left[0] or num_family(hd["text"]) or len(peers) >= 2)
            short = len(t) <= (12 if re.search("[\uac00-\ud7a3]", t) else 24) and len(t.split()) <= 4 and not (t.isupper() and len(re.findall("[A-Z]", t)) >= 4) and not re.search(r"\d", t)
            if is_question(t):
                continue
            lp, ln = ((x.get("list") or {}) if x is not None and x["t"] == "p" else {} for x in (pv, nx))
            twin = any(h not in lone and look(h) == look(c) and abs(size(h) - size(c)) < 0.3 for h in left)
            if (len(t) >= 15 and SENT_END.search(t)) or t.endswith((":", "\uff1a")) or KV_RE.match(t) or _CONTACT_RE.match(t) or 3 * len(re.findall(r"[^\W\d_]", t)) < len(re.sub(r"\s", "", t)) or \
                    not twin and (lp.get("ordered") and ln.get("ordered") and _label_before(_toc_entry(pv["text"])[0], _toc_entry(nx["text"])[0])) or (not twin and inside and short and not parts):
                out(c, "lone bold")
    return [c for c in cands if id(c) not in drop] if drop else cands


def _declared_all(cands, seq, body_sz, body_bold):
    have = {id(c) for c in cands}

    def cued(b):
        st = b.get("style") or {}
        return st.get("size", body_sz) >= body_sz * 1.05 or (bool(st.get("bold")) and not body_bold)
    decl = [(i, b) for i, b in enumerate(seq) if _decl_line(b) and not CAPTION_RE.match(b["text"].strip()) and not re.fullmatch(r"\[[^\[\]]*\]", b["text"].strip())]
    anycue = any(cued(b) for _, b in decl if _declared_shaped(b))
    add = []
    for i, b in decl:
        if id(b) in have or (anycue and not cued(b)):
            continue
        if not _declared_shaped(b):
            t = b["text"].strip()
            if len(t) > 30 and (SENT_END.search(t) or NOMINAL_STMT.search(t)):
                continue
            nx = _next_content(seq, i)
            if nx is None or nx.get("_authlv"):
                continue
        b["text"] = _rx58.sub(" ", b["text"])
        b["outline"] = b["_authlv"]
        b["hinfo"] = {"src": "outline", "level": b["_authlv"]}
        fire("s-declall", b["text"][:60])
        add.append(b)
    if not add:
        return cands
    order = {id(x): n for n, x in enumerate(seq)}
    return sorted(list(cands) + add, key=lambda c: order.get(id(c), 0))


def _undeclared_title(cands, seq, body_sz):
    decl = [c["_authlv"] for c in cands if c.get("_authlv")]
    if any(c.get("is_title") for c in cands) or decl.count(min(decl, default=0)) < 2:
        return None
    size = lambda c: (c.get("style") or {}).get("size") or 0  # noqa: E731
    free = [c for c in cands if not c.get("_authlv") and not c.get("list") and not c.get("in_cell") and size(c) >= 1.3 * body_sz]
    top = max((size(c) for c in cands if c.get("_authlv")), default=0)
    if not free or not top:
        return None
    big = max(size(c) for c in free)
    free = [c for c in free if size(c) >= big - 0.3]
    if len(free) != 1 or big < 1.15 * top:
        return None
    t = (free[0].get("text") or "").strip()
    if len(t) > 150 or SENT_END.search(t) or not re.search(r"[^\W\d_]{2}", t):
        return None
    for b in seq:
        if b is free[0]:
            return b
        if b["t"] == "table" or b["t"] == "p" and len(b.get("text") or "") >= 150:
            return None
    return None


def _title_of(cands, seq, body_sz):
    if not _r7("decltitle"):
        return []
    if _r7("titleblock"):
        from .lookrank import title_block
        return title_block(cands, seq, body_sz)
    t = _undeclared_title(cands, seq, body_sz)
    return [] if t is None else [t]


def _drop_blocks(bl, ids):
    bl[:] = [b for b in bl if id(b) not in ids]
    for b in bl:
        if b["t"] == "box":
            _drop_blocks(b["kids"], ids)


def _one_title(title, blocks):
    title[0]["text"] = " ".join(c["text"].strip() for c in title)
    title[0]["merged_lines"] = len(title)
    for c in title[1:]:
        c["text"] = ""
    _drop_blocks(blocks, {id(c) for c in title[1:]})
_REMARK_LINE = re.compile(r"\((?:[^()]|\([^()]*\))*\)\s*[.;,]$|\[\s*[^\W\d_]+\s*(?::|\s[-\u2013])\s.{50,}", re.S)


def _numbered_titles(declared, seq, cued):
    from . import declpeer
    return declpeer.numbered_titles(declared, seq, cued)


def _clauses(declared, seq):
    from . import declpeer
    return declpeer.clauses(declared, seq)


def _listed_titles(seq, declared, cued, body):
    from .declpeer import listed_titles
    return listed_titles(seq, declared, cued, body)


def _standing_titles(declared, seq, cued):
    from . import declpeer
    return declpeer.standing_titles(declared, seq, cued)


def _declared_cands(cands, seq, cfg, blocks, body_sz=10.0, body_bold=False, raw=None):
    if not _DECL[0]:
        return cands
    _nd, _nu = raw if raw is not None else (sum(1 for c in cands if c.get("_authlv")), sum(1 for c in cands if not c.get("_authlv") and not c.get("is_title")))
    title = _title_of(cands, seq, body_sz)
    sort = None
    if _r7("declpeer"):
        from . import declpeer

        def sort():
            rest = {id(x) for x in title[1:]}
            return declpeer.sort([c for c in cands if id(c) not in rest], seq, body_sz, title[0] if title else None, body_bold, *((drawing_ids(blocks), box_ends(blocks)) if _r7("drawtext") else ()))
    if hconv(cfg, "declcover"):
        if _nu - (len(title) if _r7("declvote") else 0) > _nd and not (sort and _r7("peervote") and len(sort()[0]) <= _nd):
            _DECL[0] = False
            for b, _ in _iter_paras(blocks):
                b.pop("_decl", None)
            fire("s-declared-minor", "%d declared, %d undeclared" % (_nd, _nu))
            return cands
    if hconv(cfg, "declall"):
        cands = _declared_all(cands, seq, body_sz, body_bold)
        title = _title_of(cands, seq, body_sz)
    if _r7("declshow"):
        from .lookrank import shown
        for c, lv in shown(cands, seq, body_sz, title, blocks):
            c["_authlv"] = lv
            fire("s-declshow", c.get("text", "")[:60], level=lv)
    if len(title) > 1:
        _one_title(title, blocks)
        cands = [c for c in cands if c["text"]]
    peers = set()
    if sort:
        peers, _no = sort()
        declpeer.keep(cands, peers, _no)
    keep = []
    for c in cands:
        if title and c is title[0]:
            c["is_title"] = c["_decltitle"] = True
            fire("s-decltitle", c.get("text", "")[:60], lines=len(title))
        if c.get("_authlv") or c.get("is_title") or id(c) in peers:
            keep.append(c)
        else:
            fire("s-declared", c.get("text", "")[:60])
    return keep


def _frame_lead(cands, blocks, seq, cfg, body_sz):
    if not cands:
        return cands
    _na = sum(1 for b in seq if _is_auth(b))
    if hconv(cfg, "lethead") and _na >= 1:
        _first = next(i for i, b in enumerate(seq) if _is_auth(b))
        _fsz = (seq[_first].get("style") or {}).get("size", 0)
        _pos = {id(b): i for i, b in enumerate(seq)}
        _ks = []
        for c in cands:
            if _pos.get(id(c), 999999) < _first and c["hinfo"]["src"] == "style" and not _is_auth(c) and not c.get("list") and \
                    (c.get("style") or {}).get("size", 0) < _fsz - 0.5:
                fire("s-lethead", c.get("text", "")[:60])
                continue
            _ks.append(c)
        cands = _ks
    if not _na or not hconv(cfg, "framelead"):
        return cands
    lead = {}

    def walk(bl, one=None):
        for x in bl:
            if x["t"] == "box":
                walk(x["kids"], x if x.get("from") == "table1x1" else None)
            elif x["t"] == "p" and one is not None:
                lead[id(x)] = one
    walk(blocks)
    keep = []
    for c in cands:
        box = lead.get(id(c))
        if box is not None and c["hinfo"]["src"] == "bold" and (c.get("style") or {}).get("size", body_sz) <= body_sz + 0.25:
            kids = [k for k in box["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())]
            if len(kids) >= 2 and kids[0] is c:
                fire("s-framelead", c.get("text", "")[:60])
                continue
        keep.append(c)
    return keep


def infer(blocks, cfg=None):
    cfg = cfg or {}
    _FMT[0] = cfg.get("_fmt")
    if hconv(cfg, "onerowtext"):
        blocks = _stamp_srcrows(blocks)
    SZ = cfg.get("size_ratio", 1.15)
    blocks = split_item_lines(blocks)
    if hconv(cfg, "hwonepagehf") and cfg.get("_fmt") == "hwp":
        blocks = _hwp_onepage_hf(blocks)
    _TS24[0] = hconv(cfg, "tabsep24") and cfg.get("_fmt") in ("docx", "odt")
    _ODTSEP[0] = hconv(cfg, "odtsep") and cfg.get("_fmt") == "odt"
    if hconv(cfg, "piclayout") and cfg.get("_fmt") in ("docx", "doc", "rtf", "odt", "hwp", "hwpx"):
        blocks = _pic_layout(blocks)
    if hconv(cfg, "gridcut") and cfg.get("_fmt") in ("doc", "rtf"):
        blocks = _grid_cut(blocks)
    if hconv(cfg, "tabcont") and cfg.get("_fmt") in ("docx", "odt", "rtf", "hwp", "hwpx"):
        blocks = _tab_cont(blocks)
    if hconv(cfg, "declkeeprow") and cfg.get("_fmt") in ("hwp", "hwpx"):
        _mark_body_tables(blocks)
    _slide = cfg.get("_fmt") in SLIDE_FMTS and hconv(cfg, "slidekeep")
    if hconv(cfg, "tabprose") and not _slide:
        blocks = _lift_prose_rows(blocks)
    if hconv(cfg, "gapsplit") and (cfg.get("_fmt") == "odt" or (hconv(cfg, "gapsplitx") and cfg.get("_fmt") in ("docx", "rtf", "doc"))):
        blocks = _gap_split(blocks)
    if hconv(cfg, "hwptitlecell") and cfg.get("_fmt") in ("hwp", "hwpx"):
        blocks = _hwp_titlecell(blocks)
    if hconv(cfg, "hwptitletab") and cfg.get("_fmt") in ("hwp", "hwpx"):
        blocks = _hwp_titletab(blocks)
    if hconv(cfg, "brktab") and cfg.get("_fmt") in ("hwp", "hwpx"):
        blocks = _hwp_brktab(blocks)
    if not cfg.get("no_degen"):
        blocks = tab_tables(blocks)
        if hconv(cfg, "fieldrow") and cfg.get("_fmt") in ("hwp", "hwpx"):
            _mark_field_rows(blocks)
        blocks = degen_tables(blocks)
    body_sz, body_bold = body_style(blocks)
    if hconv(cfg, "hwpmastlbl") and cfg.get("_fmt") in ("hwp", "hwpx"):
        blocks = _hwp_mastlabel(blocks)
    if hconv(cfg, "hwpembargo") and cfg.get("_fmt") in ("hwp", "hwpx"):
        blocks = _hwp_embargo(blocks)
    if hconv(cfg, "hwpclosers") and cfg.get("_fmt") in ("hwp", "hwpx"):
        blocks = _hwp_closers(blocks, sig=hconv(cfg, "hwpsig"))
    if hconv(cfg, "hwptsplit") and cfg.get("_fmt") in ("hwp", "hwpx"):
        blocks = _hwp_titlesplit(blocks, body_sz)
    if hconv(cfg, "hwpart") and cfg.get("_fmt") in ("hwp", "hwpx"):
        blocks = _hwp_artsplit(blocks)
    if not _slide:
        blocks = _lift_title_rows(blocks, body_sz)
    if hconv(cfg, "leadtitle") and not _slide:
        blocks = _lift_lead_title(blocks, body_sz)
    if hconv(cfg, "tocref") and cfg.get("_fmt") in ("hwp", "hwpx"):
        ids = _tocref_ids(blocks)
        for b, _ in _iter_paras(blocks):
            if id(b) in ids:
                b["_tocref"] = True
    elif hconv(cfg, "tocreflist") and cfg.get("_fmt") in ("hwp", "hwpx"):
        ids = _tocref_ids(blocks)
        for b, _ in _iter_paras(blocks):
            if id(b) in ids and not b.get("list") and _rx182.match(b.get("text", "")):
                b["_tocref"] = True
    if hconv(cfg, "hwxformrow") and cfg.get("_fmt") == "hwpx":
        blocks = _rulea_peel(blocks)
    if hconv(cfg, "tabhead") and not _slide:
        blocks = _lift_head_rows(blocks)
    _TS[0] = hconv(cfg, "titlesz") and not cfg.get("slides")
    _HM2[0] = hconv(cfg, "hmerge2") and not cfg.get("slides") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf", "hwp", "hwpx")
    _CO[0] = hconv(cfg, "coverorg") and cfg.get("_fmt") in ("hwp", "hwpx")
    if cfg.get("_fmt") in ("docx", "doc", "rtf") and hconv(cfg, "lsdepth"):
        _style_list_depth(blocks)
    _DECL[0] = bool(hconv(cfg, "decl") and not cfg.get("slides") and sum(1 for b, _ in _iter_paras(blocks) if _declared_shaped(b)) >= 2)
    if hconv(cfg, "boxrepeat") and cfg.get("_fmt") in ("docx", "doc", "rtf", "odt", "hwp", "hwpx"):
        _box_repeats(blocks)
    if _DECL[0]:
        for b, _ in _iter_paras(blocks):
            if b.get("_authlv"):
                b["_decl"] = True
    if _r7("dashwrap"):
        blocks = _join_dash_wrap(blocks)
    if hconv(cfg, "hwpfront") and cfg.get("_fmt") in ("hwp", "hwpx"):
        hwpfront.mark(blocks, body_sz, hconv(cfg, "letter"))
    if hconv(cfg, "letterx") and cfg.get("_fmt") in ("docx", "doc", "odt"):
        hwpletter.mark(hwpfront._lines(blocks))
    if _r7("coverlines") and not _slide:
        from . import titleblock
        blocks = titleblock.join(blocks, body_sz, body_bold)
    blocks = _merge_number_only(blocks if _slide else _merge_title_lines(blocks, body_sz))
    body_font = _body_font(blocks, body_sz)
    seq = list(_seq(blocks))
    paras = [b for b in seq if b["t"] == "p"]
    branks = hwplook.marker_ranks(seq, BULLET_RE) if hconv(cfg, "markrank") and cfg.get("_fmt") in ("hwp", "hwpx") else _bullet_ranks(seq)
    cands = []
    numsib = []
    if hconv(cfg, "numsib") and (cfg.get("_fmt") == "docx" or (cfg.get("_fmt") == "rtf" and hconv(cfg, "rtfnum"))):
        hk, hf, hn = {}, {}, {}
        for b in paras:
            if b.get("outline") and b.get("nkey") and not b.get("list") and b.get("outline") <= 3:
                hk.setdefault(b["nkey"], set()).add(b["outline"])
                hf.setdefault(b["nkey"], set()).add(num_family(b.get("text", "")))
                hn[b["nkey"]] = hn.get(b["nkey"], 0) + 1
        for i, b in enumerate(seq):
            if b["t"] == "p" and b.get("list", {}).get("explicit") and b["list"].get("ordered") and b.get("nkey") in hk and \
                    len(hk[b["nkey"]]) == 1 and hn[b["nkey"]] >= 2 and not b.get("in_cell") and not b.get("outline"):
                one = _rx58.sub(" ", b.get("text", "")).strip()
                nx = _next_content(seq, i)
                if len(one) <= 50 and not SENT_END.search(one) and not _rx183.search(one) and "\n" not in b.get("text", "") and \
                        num_family(one) in hf[b["nkey"]] and b["nkey"][1] == 0 and \
                        not _rx184.match(one) and nx is not None and \
                        nx["t"] in ("p", "table", "figure") and not (nx["t"] == "p" and nx.get("text", "")[:1].islower()):
                    numsib.append((b, next(iter(hk[b["nkey"]])), one))
    numhead, inhhead = [], []
    if hconv(cfg, "numhead"):
        chains = []
        for i, b in enumerate(seq):
            if b["t"] != "p" or b.get("outline") or b.get("in_cell"):
                continue
            ls = b.get("list") or {}
            mm = _rx185.match((ls.get("marker") or "").strip())
            if not (ls.get("explicit") and ls.get("ordered") and ls.get("level", 0) == 0 and mm):
                continue
            n = int(mm.group(1))
            ch = next((c for c in chains if c["last"] == n - 1 and c["nk"] == b.get("nkey")), None)
            if ch is None and n == 1:
                ch = {"last": 0, "nk": b.get("nkey"), "items": []}
                chains.append(ch)
            if ch is not None:
                ch["last"] = n
                ch["items"].append((i, b))
        for ch in chains:
            if len(ch["items"]) < 3:
                continue
            good = []
            for i, b in ch["items"]:
                one = _rx58.sub(" ", b.get("text", "")).strip()
                mk = (b["list"].get("marker") or "").strip()
                if mk and one.startswith(mk):
                    one = one[len(mk):].strip()
                nx = _next_content(seq, i)
                ok = 0 < len(one) <= 60 and not SENT_END.search(one) and not _rx183.search(one) and "\n" not in b.get("text", "") and \
                    nx is not None and nx["t"] == "p" and not nx.get("list") and not nx.get("outline") and len((nx.get("text") or "").strip()) >= 20 and \
                    not nx["text"].strip()[:1].islower() and not _rx186.match(one) and \
                    not _rx187.search(nx["text"].strip()) and sum(c.isalpha() for c in nx["text"]) >= 0.5 * len(nx["text"].strip())
                good.append((b, one, ok))
            if sum(1 for g in good if g[2]) >= max(3, 0.8 * len(good)):
                for b, one, ok in good:
                    if ok:
                        numhead.append((b, one, (b["list"].get("marker") or "").strip()))
    if hconv(cfg, "inhhead") and cfg.get("_fmt") == "odt":
        grp = {}
        for b in paras:
            if b.get("inh_outline") and not b.get("outline") and not b.get("in_cell"):
                grp.setdefault((b.get("pinfo") or {}).get("style_name"), []).append(b)
        for sn, bs in grp.items():
            def _okl(b):
                one = _rx58.sub(" ", b.get("text", "")).strip()
                return 0 < len(one) <= 100 and "\n" not in b.get("text", "").strip() and not _rx188.search(one) and not _rx189.search(one)
            if len(bs) >= 2 and sum(1 for b in bs if _okl(b)) >= 0.8 * len(bs):
                for b in bs:
                    if _okl(b):
                        inhhead.append((b, b["inh_outline"], _rx58.sub(" ", b["text"]).strip()))
    explicit = [b for b in paras if b.get("outline")]
    def _cued(b):
        st = b.get("style") or {}
        return b.get("mail_head") or b.get("lead_label") or st.get("size", body_sz) >= body_sz * 1.05 or (bool(st.get("bold")) and not body_bold)
    if explicit and _r7("listtitle"):
        for b in _listed_titles(seq, explicit, _cued, body_sz):
            b["outline"] = b["_authlv"]
            b.pop("list", None)
            fire("s-listtitle", (b.get("text") or "")[:90], level=b["outline"])
        explicit = [b for b in paras if b.get("outline")]
    def _odthk_ok(b):
        _t = (b.get("text") or "").strip()
        if _rx190.search(_t):
            return False
        _j = next((j for j, x in enumerate(seq) if x is b), None)
        if _j is None:
            return False
        _n = _next_content(seq, _j)
        return _n is not None and _n["t"] == "p" and not _n.get("outline") and not _n.get("inh_outline") and not _n.get("list") and len((_n.get("text") or "").strip()) > len(_t)
    _claus = ()
    if explicit and not cfg.get("semantic_outline") and any(_cued(b) for b in explicit):
        _kcl = [(x.get("outline") or 9) for x in explicit if _cued(x)]
        _ntit = _numbered_titles(explicit, seq, _cued) if _r7("uncuednum") else ()
        _stit = _standing_titles(explicit, seq, _cued) if _r7("uncuedstand") else ()
        _claus = _clauses(explicit, seq) if _r7("uncuednum") else ()
        for b in explicit:
            if (id(b) in _ntit or id(b) in _stit) and not _cued(b):
                fire("s-uncuednum" if id(b) in _ntit else "s-uncuedstand", (b.get("text") or "")[:90], level=b.get("outline"))
                continue
            if ((hconv(cfg, "hstylekeep") and cfg.get("_fmt") in ("docx", "doc")) or (hconv(cfg, "odthkeep") and cfg.get("_fmt") == "odt")) and not _cued(b) and (_rx191.match((b.get("pinfo") or {}).get("style_name") or "") or (cfg.get("_fmt") == "odt" and b.get("_authlv") and _odthk_ok(b))) and \
                    not b.get("in_cell") and not b.get("list") and 2 <= len((b.get("text") or "").strip()) <= 60 and "\n" not in (b.get("text") or "").strip() and \
                    not SENT_END.search((b.get("text") or "").strip()) and not (b.get("text") or "").strip().endswith((":", "：")) and _kcl and (b.get("outline") or 0) > min(_kcl):
                fire("s-hstylekeep", (b.get("text") or "")[:60])
                continue
            if not _cued(b) and not (cfg.get("slides") and cfg.get("_fmt") in ("pptx", "ppt") and b.get("slide_title") and (not b.get("implicit_title") or b.get("_slottl")) and "phcue" not in os.environ.get("ATPARSER_PPTX_OFF", "").split(",")):
                fire("s-uncued", (b.get("text") or "")[:100], level=b.get("outline"), n=len(b.get("text") or ""), list=bool(b.get("list")))
                b.pop("outline", None)
        explicit = [b for b in explicit if b.get("outline")]
    _tph = hconv(cfg, "titleph")
    _eauth = hconv(cfg, "epubauth") and cfg.get("_fmt") == "epub"
    _hauth = hconv(cfg, "htmlauth") and cfg.get("_fmt") == "html"
    def _snm(b):
        _t = (b.get("text") or "").strip()
        return bool(b.get("sheet_name") and hconv(cfg, "sheetnumname") and cfg.get("_fmt") in ("xls", "xlsx", "ods") and _t and len(_t) <= 60 and _rx111.search(_t))
    expl_ok = bool(explicit) and (_eauth or _hauth or sum(1 for b in explicit if b.get("mail_head") or _snm(b) or _is_heading_text(_rx58.sub(" ", b["text"]), 150, sent_ok=_cued(b)) or (_tph and _tph_ok(b, _rx58.sub(" ", b["text"]))) or
                                                   (hconv(cfg, "outkv2") and _cued(b) and _outkv2_ok(_rx58.sub(" ", b["text"])))) \
        >= 0.7 * len(explicit))
    _lh_n = {}
    if hconv(cfg, "odtlongh") and _FMT[0] == "odt":
        for b in explicit:
            _t = _rx58.sub(" ", b["text"]).strip()
            _f = ((b.get("style") or {}).get("size"), bool((b.get("style") or {}).get("bold")))
            _c = _lh_n.setdefault(_f, [0, 0])
            if _is_heading_text(_t, 150, sent_ok=_cued(b)):
                _c[0] += 1
            elif 150 < len(_t) <= 400:
                _c[1] += 1
    def _longh_ok(b):
        _t = _rx58.sub(" ", b["text"]).strip()
        _f = ((b.get("style") or {}).get("size"), bool((b.get("style") or {}).get("bold")))
        _c = _lh_n.get(_f)
        return bool(_c) and _cued(b) and 150 < len(_t) <= 400 and _c[0] >= 2 and _c[1] <= _c[0] and _is_heading_text(_t, 400, sent_ok=True)
    first_p = next((x for x in paras if x.get("role", "paragraph") == "paragraph" and x.get("text", "").strip() and not x.get("_mast") and not x.get("_office")), None)
    title_p = None
    if first_p is not None:
        fs = first_p.get("style") or {}
        mx = max(((x.get("style") or {}).get("size", 0) for x in paras if x.get("role", "paragraph") == "paragraph"), default=0)
        if fs.get("size", 0) >= SZ_TITLE * body_sz and fs.get("size", 0) >= mx - 0.01 and \
                (fs.get("bold") or (first_p.get("pinfo") or {}).get("align") == "CENTER"):
            title_p = first_p
        elif _TS[0] and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf", "hwp", "hwpx") and not first_p.get("list") and \
                fs.get("size", 0) >= 1.1 * body_sz and fs.get("size", 0) >= body_sz + 1.5 and \
                fs.get("size", 0) >= mx - 0.01 and len(paras) >= 5 and \
                sum(1 for x in paras if (x.get("style") or {}).get("size", 0) >= fs.get("size", 0) - 0.3 and x.get("text", "").strip()) <= 2:
            title_p = first_p
            title_p["_tsz"] = True
            fire("s-titlesz", first_p["text"][:60])
        elif _r7("titlefar") and mx >= SZ_TITLE * body_sz:
            from .lookrank import prose
            for x in paras:
                if x.get("role", "paragraph") != "paragraph" or not x.get("text", "").strip():
                    continue
                if (x.get("style") or {}).get("size", 0) >= mx - 0.01:
                    if (x["style"].get("bold") or (x.get("pinfo") or {}).get("align") == "CENTER") and not x.get("list") and not x.get("in_cell") and \
                            sum(1 for y in paras if (y.get("style") or {}).get("size", 0) >= mx - 0.3 and y.get("text", "").strip()) <= 2:
                        title_p = x
                        fire("s-titlefar", x["text"][:80])
                    break
                if prose(x["text"]) or x.get("_authlv"):
                    break
    if title_p is None and hconv(cfg, "hwptitletab"):
        title_p = next((x for x in paras if x.get("_tabtitle") and x.get("text", "").strip()), None)
        if title_p is not None:
            fire("s-hwptitletab-t", title_p["text"][:60])
            if hconv(cfg, "titlebox") and (title_p.get("style") or {}).get("size", 0) >= body_sz - 0.3:
                title_p["_tsz"] = True
    _subj = next((x for x in paras if x.get("_subject")), None)
    if _subj is not None and _subj is not title_p:
        title_p = _subj
        if (_subj.get("style") or {}).get("size", 0) >= body_sz - 0.3:
            _subj["_tsz"] = True
    hc_boxtitle, hc_boxhead = hconv(cfg, "boxtitle") and not cfg.get("slides"), hconv(cfg, "boxhead") and not cfg.get("slides")
    hnum_fams = HNUM_FAMS + (("circ",) if hconv(cfg, "circfont") else ())
    box_of = {}

    def _boxes(bl, box=None):
        for x in bl:
            if x["t"] == "box":
                _boxes(x["kids"], x)
            elif x["t"] == "p" and box is not None:
                box_of[id(x)] = box
    _boxes(blocks)

    def _box_title(b, i, one, st):
        box = box_of.get(id(b))
        if box is None or len(one) > 80 or SENT_END.search(one) or NOTE_RE.match(one) or BULLET_RE.match(one) or \
                _arrow_led(one) or KV_RE.match(one) or _rx192.search(one) or b.get("banner"):
            return None
        kids = [k for k in box["kids"] if not (k["t"] == "p" and not k.get("text", "").strip())]
        if not kids or kids[0] is not b:
            return None
        sz = st.get("size", body_sz)
        if len(kids) == 1:
            nx = _next_content(seq, i)
            if hc_boxtitle and box.get("from") == "table1x1" and nx is not None and nx["t"] in ("p", "table", "figure") and \
                    sz >= body_sz - 1 and (not hconv(cfg, "boxcue") or st.get("bold") or sz >= body_sz + 0.5) and not (nx["t"] == "p" and box_of.get(id(nx)) is not None and
                                               box_of[id(nx)].get("from") == "table1x1" and len(box_of[id(nx)]["kids"]) == 1):
                return "s-boxtitle"
            return None
        nx = kids[1]
        if not hc_boxhead or nx["t"] != "p" or len(_rx32.sub("", one)) > 30:
            return None
        ns = nx.get("style") or {}
        nsz = ns.get("size", body_sz)
        if ((st.get("bold") and not ns.get("bold") and sz >= nsz - 0.25) or sz >= nsz + 0.9) and len(nx.get("text", "")) > len(one):
            return "s-boxhead"
        return None
    def _faq_q(i, b):
        st = b.get("style") or {}
        t = _rx58.sub(" ", b.get("text", "")).strip()
        nx = _next_content(seq, i)
        return bool(st.get("bold")) and not body_bold and nx is not None and nx["t"] == "p" and \
            st.get("size", body_sz) >= ((nx.get("style") or {}).get("size", body_sz)) - 0.25 and 8 <= len(t) <= 200 and \
            _rx193.search(t) is not None and not b.get("list") and not b.get("in_cell") and \
            not (nx.get("style") or {}).get("bold") and not (nx.get("style") or {}).get("size", 0) > st.get("size", body_sz) + 0.25
    faq_ids = {id(b) for i, b in enumerate(seq) if b["t"] == "p" and _faq_q(i, b)}
    _epauth = False; _epfirst = 0
    if cfg.get("_fmt") == "epub" and hconv(cfg, "epubplainsz"):
        _na = sum(1 for x in seq if x.get("t") == "p" and x.get("outline"))
        _np = sum(1 for x in seq if x.get("t") == "p" and not x.get("outline") and not (x.get("style") or {}).get("bold") and not x.get("list") and not x.get("in_cell")
                  and (x.get("style") or {}).get("size", body_sz) >= body_sz * cfg.get("size_ratio", 1.15) and x.get("text", "").strip() and len(x.get("text", "")) <= 160)
        _epauth = _na >= 3 and _np <= _na
        _epfirst = next((j for j, x in enumerate(seq) if x.get("t") == "p" and x.get("outline")), 0)
    if len(faq_ids) < 3 or not hconv(cfg, "boldfaq") or cfg.get("_fmt") not in ("docx", "doc", "odt", "rtf"):
        faq_ids = set()
    _FAQ[0] = bool(faq_ids)
    for i, b in enumerate(seq):
        if b["t"] != "p" or (b.get("role", "paragraph") != "paragraph" and not (
                b.get("role") == "caption" and BRACKET_RE.match(b.get("text", "")) and _next_is_table(seq, i))):
            continue
        if b.get("role") == "caption" and hconv(cfg, "tabnames") and _FMT[0] in ("hwp", "hwpx") and hwpclass.names_table(b, hconv(cfg, "tabnames2")):
            fire("s-tabname", b["text"][:60])
            continue
        if b.get("_cover") or b.get("_mast") or (b.get("_fwrow") and hconv(cfg, "hwfullrowblk")):
            continue
        if b.get("_formtitle") and not b.get("outline"):
            _ft = _rx58.sub(" ", b.get("text", "")).strip()
            b["text"] = _ft
            b["hinfo"] = {"src": "style", "fam": None}
            cands.append(b)
            continue
        if hconv(cfg, "r153Bfigcap") and _FMT[0] in ("hwp", "hwpx") and not b.get("outline") and not b.get("list") and not b.get("in_cell") and BRACKET_RE.match(b.get("text", "")) and "\n" not in b.get("text", "").strip():
            _pv = next((x for x in reversed(seq[:i]) if not (x["t"] == "p" and not x.get("text", "").strip())), None)
            _nx = _next_content(seq, i)
            _n2 = [x for x in seq[i + 1:] if not (x["t"] == "p" and not x.get("text", "").strip())][:2]
            _nt = _rx30.sub(" ", _nx.get("text", "")).strip() if _nx is not None and _nx["t"] == "p" else ""
            _body = bool(_nx is not None and _nx["t"] == "p" and (_nx.get("list") or BULLET_RE.match(_nx.get("text", "") or "") or len(_nt) >= 30 or SENT_END.search(_nt)))
            if _pv is not None and _pv["t"] == "figure" and _body and not any(x["t"] in ("table", "figure", "multi") for x in _n2) and not BRACKET_RE.match(_nx.get("text", "")) \
                    and (_pv.get("page") is None or b.get("page") is None or _pv.get("page") == b.get("page")):
                fire("s-figcap", b.get("text", "")[:60])
                continue
        if b.get("outline") and hconv(cfg, "bfaceh") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and not b.get("list") and not b.get("in_cell"):
            _bs = b.get("style") or {}
            if not _bs.get("bold") and not body_bold and explicit and explicit[0] is not b:
                _fc = lambda x: (round((x.get("style") or {}).get("size", body_sz), 1), bool((x.get("style") or {}).get("bold")))
                _f0 = _fc(b)
                _oth = [x for x in explicit if x is not b]
                if not any(_fc(x) == _f0 for x in _oth) and len(_oth) >= 2 and \
                        all(_fc(x)[1] or _fc(x)[0] > _f0[0] + 0.25 for x in _oth):
                    fire("s-bfaceh", b.get("text", "")[:60], face=_f0)
                    continue
        if hconv(cfg, "headfrag") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf"):
            _ft = _rx30.sub(" ", b.get("text", "")).strip()
            if _ft[:1].islower() and len(_ft.split()) <= 2 and _ft.endswith(".") and not b.get("list"):
                _pv = next((x for x in reversed(seq[:i]) if not (x["t"] == "p" and not x.get("text", "").strip())), None)
                if _pv is not None and _pv["t"] == "p" and _pv.get("text", "").strip() and not _rx194.search(_pv["text"].strip()):
                    fire("s-headfrag", _ft)
                    continue
        if hconv(cfg, "odtcols") and cfg.get("_fmt") == "odt" and len(b.get("cols") or []) >= 2 and not b.get("outline") and not b.get("inh_outline") \
                and not b.get("in_cell") and not _rx195.match((b["cols"][0] or "").strip()) \
                and not _rx150.search(b["cols"][0] or "") and not _rx196.fullmatch(b["cols"][-1] or ""):
            fire("odt-cols", b.get("text", "")[:60])
            continue
        if b.get("_toctab") or (_rx197.search(b.get("text", "")) and any(
                0 <= j < len(seq) and seq[j].get("_toctab") for j in (i - 1, i + 1))):
            continue
        if b.get("_band") and not b.get("outline") and not b.get("list") and b is not title_p:
            _bt = _rx58.sub(" ", b["text"]).strip()
            if b["_band"] == "row":
                fire("s-bandrow", _bt[:60])
                continue
            if b["_band"] == "card" and _ends_page(seq, i, bool(cands)):
                fire("s-bandcard", _bt[:60])
                continue
            if b["_band"] == "title" and _is_heading_text(_bt, 150, sent_ok=not _bt.endswith(".")) and _next_content(seq, i) is not None:
                b["text"] = _bt
                b["hinfo"] = {"src": "style", "fam": num_family(_bt)}
                fire("s-band", _bt[:60])
                cands.append(b)
                continue
        st = b.get("style") or {}
        sz = st.get("size", body_sz)
        txt = b["text"]
        if hconv(cfg, "hwpamend") and _FMT[0] in ("hwp", "hwpx") and not b.get("outline") and HWP_AMEND_RE.match(txt.strip()):
            fire("s-hwpamend", txt.strip()[:60])
            continue
        if hconv(cfg, "hwpcapnum") and _FMT[0] in ("hwp", "hwpx") and not b.get("outline") and HWP_CAPNUM_RE.match(txt.strip()):
            fire("s-hwpcapnum", txt.strip()[:60])
            continue
        if hconv(cfg, "anglecap") and not (hconv(cfg, "angleh") and _FMT[0] in ("hwp", "hwpx")) and not b.get("outline") and ANGLE_CAP_RE.match(txt.strip()) and (_next_is_table(seq, i) or (
                hconv(cfg, "anglecap2") and ANGLE_ASCII_RE.match(txt.strip()) and not ATTACH_RE.match(txt.strip()))):
            continue
        if b.get("_art"):
            b["hinfo"] = {"src": "bold", "fam": "jo"}
            fire("s-hwpartcand", txt.strip()[:60])
            cands.append(b)
            continue
        if b.get("_tocref"):
            one0 = _rx58.sub(" ", txt).strip()
            b["text"] = one0
            b["hinfo"] = {"src": "bold", "fam": num_family(one0)}
            fire("s-tocref", one0[:60])
            cands.append(b)
            continue
        if b.get("outline") and expl_ok and (b.get("mail_head") or _snm(b) or (_eauth and _auth_ok(txt)) or (_hauth and _auth_ok(txt) and not _rx198.fullmatch(txt.strip())) or _is_heading_text(_rx58.sub(" ", txt), 150, sent_ok=_cued(b)) or (
                hconv(cfg, "outkv") and _cued(b) and _rx199.match(_rx58.sub(" ", txt)) and
                _is_heading_text(_rx58.sub(" ", txt).replace(":", " -", 1).replace("：", " -", 1), 150, sent_ok=True)) or
                (hconv(cfg, "outkv2") and _cued(b) and _outkv2_ok(_rx58.sub(" ", txt))) or
                                             (_tph and _tph_ok(b, _rx58.sub(" ", txt))) or (_lh_n and _longh_ok(b))):
            b["text"] = _rx58.sub(" ", txt)
            b["hinfo"] = {"src": "outline", "level": b["outline"]}
            cands.append(b)
            continue
        if cfg.get("implicit_headings") is False:
            continue
        if cfg.get("_fmt") == "epub" and not b.get("outline") and b.get("_toclink") and hconv(cfg, "epubtoclink"):
            fire("s-epubtoclink", txt[:60])
            continue
        if cfg.get("_fmt") == "epub" and not b.get("outline") and hconv(cfg, "epubcap") and _epub_nothead(_rx58.sub(" ", txt).strip()):
            fire("s-epubcap", txt[:60])
            continue
        if b.get("list", {}).get("explicit"):
            one0 = _rx58.sub(" ", txt)
            li = b["list"]
            nx = _next_content(seq, i)
            if li.get("level") == 0 and li.get("ordered") and st.get("bold") and not body_bold and sz >= body_sz - 0.25 and \
                    len(one0) <= 80 and _is_heading_text(one0) and nx is not None and \
                    not _bold_run(seq, i, body_bold, body_sz):
                b["text"] = one0
                b["hinfo"] = {"src": "bold", "fam": num_family(one0)}
                cands.append(b)
                continue
            if not (hconv(cfg, "bheadlist") and li.get("level") == 0 and not li.get("ordered") and
                    (li.get("marker") or "")[:1] in TOP_BULLETS and BULLET_RE.match(one0)):
                continue
        one = _rx58.sub(" ", txt)
        big = sz >= body_sz * SZ or bool(b.get("_tsz"))
        if hconv(cfg, "tocitem") and not b.get("list") and ANGLE_T_RE.match(one) and not one.startswith("- ") and _toc_group(seq, i):
            fire("s-tocitem", one[:80])
            b["text"] = "- " + one
            b["list"] = {"level": 0, "ordered": False, "marker": "-", "strip": False, "explicit": True, "note": True, "para": True}
            continue
        if not cands and hconv(cfg, "titlelabel") and TITLE_LABEL_RE.match(one) and len(one) <= 200 and not b.get("list") \
                and not b.get("in_cell"):
            b["text"] = one
            b["hinfo"] = {"src": "style", "fam": None, "titlelabel": True}
            fire("s-titlelabel", one)
            cands.append(b)
            continue
        if hconv(cfg, "msent") and _FMT[0] in ("hwp", "hwpx") and b is not title_p and not b.get("outline") and \
                not ATTACH_RE.match(one) and sz < body_sz * 1.05:
            mm = _MSENT_RE.match(one)
            if mm and (len(mm.group(1)) >= 50 or _rx200.search(mm.group(1))):
                fire("s-msent", one)
                b["_msent"] = True
                continue
        if not _is_heading_text(one, 200 if b is title_p else (150 if b.get("_banner") and hconv(cfg, "tabpart") else 100 if b.get("merged_lines") else (200 if id(b) in faq_ids else 120 if big and (b.get("pinfo") or {}).get("align") == "CENTER" else (150 if hconv(cfg, "ulsub") and _ulsub_ok(b, one) else 80))), sent_ok=id(b) in faq_ids or b.get("_bnd") or (_TS[0] and b is title_p) or big and (not _rx99.search(one) or (sz >= 1.5 * body_sz and len(one) <= 60 and ". " not in one))):
            if st.get("bold") and not body_bold and len(one) > 30 and NOMINAL_STMT.search(one) and num_family(one):
                b["plain_line"] = True
            continue
        fam = num_family(one)
        if not fam and len(_rx131.sub("", one)) <= 12 and not big and not any(ch.isalpha() and ch.lower() == ch.upper() for ch in one) and \
                _count_norm(paras, _rx131.sub("", one).lower(), 2) >= 2 and not (_r7("hrepeatsub") and st.get("bold") and not body_bold and _repeat_title(seq, i)):
            continue
        boldish = bool(st.get("bold")) and not body_bold and (sz >= body_sz - 0.25 or (fam in HNUM_FAMS and sz >= 0.9 * body_sz))
        if boldish and b.get("_band") == "label" and BULLET_RE.match(one) is None:
            boldish = False
            fire("s-bandlabel", one[:60])
        if not boldish and hconv(cfg, "bandhead") and b.get("_banner") and st.get("bold") and not body_bold and sz >= 0.8 * body_sz:
            boldish = True
        _bandbb = hconv(cfg, "bandbb") and b.get("_degband") and st.get("bold") and sz >= 0.8 * body_sz and not b.get("in_cell") and \
            cfg.get("_fmt") in ("docx", "doc", "odt", "rtf")
        if not boldish and _bandbb:
            boldish = True
            fire("s-bandbb", one)
        if not boldish and hconv(cfg, "localbold") and st.get("bold") and not body_bold and not b.get("in_cell") and \
                cfg.get("_fmt") in ("docx", "doc", "odt", "rtf"):
            _nx = _next_content(seq, i)
            _ns = (_nx or {}).get("style") or {}
            if _nx is not None and _nx["t"] == "p" and not _ns.get("bold") and _ns.get("size", 0) > 0 and \
                    sz >= _ns["size"] - 0.25 and sz >= 0.8 * body_sz:
                if not (hconv(cfg, "r13guards") and _rx201.match(one)):
                    boldish = True
                    fire("s-localbold", one)
            elif hconv(cfg, "lbtable") and _nx is not None and _nx["t"] == "table" and sz >= 0.6 * body_sz and len(one) <= 60 and not b.get("list") and                     not SENT_END.search(one) and _tbl_sizes_le(_nx, sz + 0.25):
                boldish = True
                fire("s-lbtable", one)
        if not boldish and body_bold and st.get("bold") and hconv(cfg, "bbhead") and not b.get("in_cell") and not b.get("list") and \
                len(one) <= 80 and sz >= body_sz - 0.25 and not SENT_END.search(one):
            _nx = _next_content(seq, i)
            if _nx is not None and (_nx["t"] in ("table", "figure") or (_nx["t"] == "p" and not (_nx.get("style") or {}).get("bold"))) and \
                    cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and not _bold_run(seq, i, False, body_sz):
                boldish = True
                fire("s-bbhead", one)
            elif _nx is not None and hconv(cfg, "numboldrun") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and \
                    _bold_run_numbered(seq, i, False, body_sz):
                boldish = True
                fire("s-numboldrun", one)
        if hconv(cfg, "htmlsty") and (_FMT[0] == "html" or (_FMT[0] == "epub" and hconv(cfg, "epubsty") and any(x["t"] == "p" and x.get("outline") for x in seq))) and (big or boldish) and not fam and not b.get("outline") and not b.get("banner") and not b.get("_banner") \
                and not b.get("list") and not b.get("in_cell") and not b.get("_tsz") and not b.get("_cover") and not b.get("_mast") and b is not title_p:
            _hs_first = next((x for x in seq if x["t"] == "p" and not x.get("outline") and (x.get("text") or "").strip()), None)
            _hs_l = (_hs_first or {}).get("links") or []
            if _hs_first is not None and len(_hs_l) >= 2 and sum(len(y[0]) for y in _hs_l) >= 0.7 * len(_rx30.sub("", _hs_first.get("text") or "")):
                _hs_first = None
            if b is not _hs_first:
                fire("s-htmlsty", one[:60])
                continue
        if hconv(cfg, "lstparent") and (cfg.get("_fmt") == "docx" or (cfg.get("_fmt") == "doc" and hconv(cfg, "dllstparent"))) and fam == "dec" and not big and (boldish or (st.get("bold") and not body_bold)) and _lstparent_dec(seq, i, one, b):
            b["_lp"] = True
            fire("s-lstparent", one[:60])
            continue
        bm = BULLET_RE.match(one)
        if bm and _rx202.match(bm.group(1)) and (big or boldish):
            bm = None
        attach = ATTACH_RE.match(one) is not None and not _rx99.search(one) and len(_rx203.findall(one)) < 2
        if attach and hconv(cfg, "attdiv") and cfg.get("_fmt") in ("hwp", "hwpx") and _att_divider(seq, i, one):
            fire("s-attdiv", one)
            continue
        att_br = attach and _rx204.match(one) is not None and \
            _next_content(seq, i) is not None
        if attach and hconv(cfg, "attmark") and _FMT[0] in ("hwp", "hwpx") and not b.get("outline") and not b.get("list") \
                and ATT_TAG_RE.match(one) and _next_content(seq, i) is not None:
            b["_attmark"] = True
            fire("s-attmark", one[:60])
            continue
        if (big or boldish or b.get("banner") or att_br or (attach and st.get("bold"))) and attach:
            b["text"] = one
            b["hinfo"] = {"src": "attach", "fam": None}
            cands.append(b)
        elif fam in hnum_fams and not b.get("list") and (fam == "circd" and sz >= body_sz - 0.25 or sz >= body_sz + 0.75 and sz >= body_sz * 1.05 or
                                                   (body_font and st.get("font") and st["font"] != body_font and (sz >= body_sz or b.get("in_cell") and sz >= 0.9 * body_sz))) and len(one) <= 45 \
                and not SENT_END.search(one) and _next_content(seq, i) is not None and not big and \
                not _rx205.match(one) and not _rx206.search(one):
            b["text"] = one
            b["hinfo"] = {"src": "style", "fam": fam}
            if hconv(cfg, "attdiv") and _FMT[0] in ("hwp", "hwpx") and _att_listcont(seq, i, one):
                b["_attcont"] = True
            fire("s-hnum", one)
            cands.append(b)
        elif big and not bm and hconv(cfg, "bigplain") and not (b is title_p and _r7("titlefar")) and (cfg.get("_fmt") in ("docx", "doc", "rtf") or (cfg.get("_fmt") == "odt" and hconv(cfg, "bigplo25") and not b.get("inh_outline") and not b.get("title_style") and any(x["t"] == "p" and (x.get("text") or "").strip() for x in seq[:i]) and not _rx207.match(one))) and \
                not st.get("bold") and not b.get("outline") and not b.get("_tsz") and not b.get("banner") and \
                id(b) not in faq_ids and sz < 1.2 * body_sz:
            fire("s-bigplain", one, size=sz, body=body_sz)
            if cfg.get("_fmt") == "odt":
                b["_italicsub"] = True
            continue
        elif big and not bm and hconv(cfg, "italicsub") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and st.get("italic") and \
                not st.get("bold") and not b.get("outline") and not b.get("banner") and not fam and \
                (b.get("pinfo") or {}).get("align") in ("CENTER", "CENTRE", "center", "centre") and len(one.split()) >= 4:
            fire("s-italicsub", one)
            b["_italicsub"] = True
            continue
        elif big and not bm and _epauth and i < _epfirst and not b.get("outline") and not st.get("bold"):
            fire("s-epauth", one)
            continue
        elif big and not bm:
            b["text"] = one
            b["hinfo"] = {"src": "style", "fam": fam}
            cands.append(b)
        elif id(b) in faq_ids and not bm and not b.get("banner"):
            fire("s-boldfaq", one)
            b["hinfo"] = {"src": "bold", "fam": fam}
            cands.append(b)
        elif boldish and not fam and one.rstrip().endswith((":", "：")) and not big and (_next_content(seq, i) or {}).get("list") and \
                not (b.get("pinfo") or {}).get("align") == "CENTER" and not (hconv(cfg, "hintro0") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and
                         not _rx208.match((_next_content(seq, i) or {}).get("text") or "")):
            fire("s-hintro", one)
            continue
        elif boldish and hconv(cfg, "lblrun") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and not fam and not bm and not b.get("_banner") and not b.get("banner") and \
                _lbl_run(seq, i, body_bold, body_sz) == "mid" and fire("s-lblrun", one) is None:
            b["_italicsub"] = True
            continue
        elif boldish and (fam or len(one) <= 80) and not bm and not _arrow_led(one) and (not _bold_run(seq, i, body_bold, body_sz) or _bandbb or (
                hconv(cfg, "lblrun") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and not fam and _lbl_run(seq, i, body_bold, body_sz) == "last" and fire("s-lblrun-last", one) is None) or (
                hconv(cfg, "numboldrun") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and _bold_run_numbered(seq, i, body_bold, body_sz) and fire("s-numboldrun", one) is None) or (
                hconv(cfg, "divrun") and _division_line(seq, i, fam) and fire("s-divrun", one) is None)):
            if hconv(cfg, "fieldlbl") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and not fam and not b.get("outline") and                     not b.get("_banner") and not b.get("banner") and not b.get("in_cell") and not b.get("list") and len(one) <= 40 and                     not big and _empty_after(seq, i):
                fire("s-fieldlbl", one)
                continue
            b["hinfo"] = {"src": "bold", "fam": fam}
            cands.append(b)
        elif st.get("underline") and not b.get("links") and not bm and not b.get("list") and (len(one) <= 80 or (hconv(cfg, "ulsub") and len(one) <= 150 and _ulsub_ok(b, one))) and not SENT_END.search(one) and \
                (fam or len(_rx131.sub("", one)) >= 4) and not _arrow_led(one) and _next_content(seq, i) is not None and \
                sum(1 for x in paras if (x.get("style") or {}).get("underline")) <= max(6, len(paras) // 10) and \
                not ((seq[i - 1].get("style") or {}).get("underline") and not (hconv(cfg, "mirrorhead") and _script_flip(seq[i - 1].get("text", ""), one))
                     if i and seq[i - 1]["t"] == "p" else False):
            b["hinfo"] = {"src": "bold", "fam": fam}
            cands.append(b)
        elif b.get("banner") and sz >= body_sz * 1.05 and len(one) <= 45 and not SENT_END.search(one) and not bm and not b.get("list") \
                and _next_content(seq, i) is not None and not _rx164.fullmatch(one):
            b["hinfo"] = {"src": "style", "fam": fam}
            cands.append(b)
        elif hconv(cfg, "angletag") and _FMT[0] in ("hwp", "hwpx") and ANGLE_T_RE.match(one) and not b.get("list") and \
                not b.get("outline") and _angle_tag(seq, i, sz, body_sz):
            fire("s-angletag", one[:80])
            b["_angletag"] = True
        elif hconv(cfg, "angleh") and _FMT[0] in ("hwp", "hwpx") and ANGLE_T_RE.match(one) and not b.get("list") and \
                not _rx209.search(one) and _next_content(seq, i) is not None and not _brk_sentence(one):
            b["hinfo"] = {"src": "bracket", "fam": None}
            fire("s-angleh", one[:80])
            cands.append(b)
        elif hconv(cfg, "brkhead") and _FMT[0] in ("hwp", "hwpx") and _BRKLEAD_RE.match(one) and not _BRKLEAD_NOT.match(one) and "\n" not in b["text"].strip() and not _BRKLEAD_TOPIC.search(one) and not b.get("list") and not b.get("outline") \
                and not SENT_END.search(one) and not _brk_sentence(one) and _next_content(seq, i) is not None and _next_content(seq, i)["t"] in ("p", "table", "figure"):
            b["hinfo"] = {"src": "bracket", "fam": None}
            fire("s-brkhead", one[:80], bold=bool(st.get("bold")), sz=sz, body=body_sz, n=len(one), boxed=box_of.get(id(b)) is not None)
            cands.append(b)
        elif BRACKET_RE.match(one) and not (_FMT[0] in ("hwp", "hwpx") and _brk_sentence(one)) and (big or boldish or b.get("banner") or any(ch.isalpha() and ch.lower() == ch.upper() for ch in one)) and not UNIT_KV_RE.match(one.strip("<>〈〉[]【】《》≪≫() ")) and not (len(_rx150.findall(one)) >= 3 and len(_rx210.findall(one)) <= 4) and not CAPTION_RE.match(one.strip("<>〈〉[]【】《》 ")) and \
                not _rx211.fullmatch(one.strip("<>〈〉[]【】《》 ")) and _next_content(seq, i) is not None \
                and not (_next_content(seq, i)["t"] == "p" and BRACKET_RE.match(_next_content(seq, i).get("text", ""))):
            b["hinfo"] = {"src": "bracket", "fam": None}
            cands.append(b)
        elif bm and bm.group(1) in TOP_BULLETS and ATTACH_RE.match(one[len(bm.group(0)):]) and sz > body_sz:
            b["hinfo"] = {"src": "attach", "fam": None}
            cands.append(b)
        elif bm and not (hconv(cfg, "floatbelow") and _rx212.fullmatch(one[len(bm.group(0)):]) and i > 0 and _rx213.match(seq[i - 1].get("text") or "")) and bm and bm.group(1) in TOP_BULLETS and not (hconv(cfg, "notebox") and _FMT[0] in ("hwp", "hwpx") and _in_note_block(seq, i)) and _blen(one, bm, cfg, st.get("bold"), sz >= body_sz + 0.5 or _kv_nested(one[len(bm.group(0)):], cfg)) <= (60 if st.get("bold") else (45 if sz >= body_sz + 0.5 or _kv_nested(one[len(bm.group(0)):], cfg) else 24)) \
                and not SENT_END.search(one) \
                and not NOMINAL_END.search(one) and not (hconv(cfg, "enclbul3") and _FMT[0] in ("hwp", "hwpx") and _label_colon(one[len(bm.group(0)):])) and (not _bhead_kv(one[len(bm.group(0)):], cfg) or (hconv(cfg, "attkv2") and _FMT[0] in ("hwp", "hwpx") and not _rx214.search(one) and _rx120.match(one[len(bm.group(0)):]) and (_next_content(seq, i) or {}).get("t") in ("table", "figure") and any(c["hinfo"].get("src") == "attach" for c in cands))) and _bhead_style_ok(b, seq, i, branks):
            nxt = next((x for x in seq[i + 1:] if not (x["t"] == "p" and not x.get("text", "").strip())), None)
            sib = nxt is not None and nxt["t"] == "p" and BULLET_RE.match(nxt.get("text", "")) and \
                BULLET_RE.match(nxt["text"]).group(1) == bm.group(1)
            if nxt is not None and not sib and hconv(cfg, "sumbox") and _FMT[0] in ("hwp", "hwpx") and _sumbox_run(seq, i, bm.group(1), cands):
                fire("s-sumbox", one[:60])
                nxt = None
            if nxt is not None and not sib:
                a_st, n_st = b.get("style") or {}, (nxt.get("style") or {}) if nxt["t"] == "p" else {}
                plain = nxt["t"] == "p" and a_st.get("size", 0) <= n_st.get("size", 0) and \
                    bool(a_st.get("bold")) == bool(n_st.get("bold")) and a_st.get("font") == n_st.get("font")
                b["hinfo"] = {"src": "bullet", "fam": None, "plain": plain}
                cands.append(b)
        elif bm and bm.group(1) in TOP_BULLETS and _aside_title(one[len(bm.group(0)):], bm.group(1), b, seq, i, branks, cfg):
            b["hinfo"] = {"src": "bullet", "fam": None, "plain": False}
            cands.append(b)
            fire("s-asidehead", one[:80])
        elif (hc_boxtitle or hc_boxhead) and _box_title(b, i, one, st):
            rid = _box_title(b, i, one, st)
            b["text"] = one
            b["hinfo"] = {"src": "box", "fam": fam}
            fire(rid, one)
            cands.append(b)
    if numsib:
        have = {id(c) for c in cands}
        for b, lv, one in numsib:
            if id(b) not in have:
                b.pop("list", None)
                b["text"] = one
                b["outline"] = lv
                b["hinfo"] = {"src": "outline", "level": lv}
                cands.append(b)
                fire("s-numsib", one[:60])
        order = {id(x): n for n, x in enumerate(seq)}
        cands.sort(key=lambda c: order.get(id(c), 0))
    if hconv(cfg, "numface") and (cfg.get("_fmt") in ("odt", "docx") or (cfg.get("_fmt") in ("rtf", "doc") and hconv(cfg, "rtfnumface"))) and cands:
        def _nshape(t):
            m = _rx215.match(t)
            return None if not m else (_rx216.sub("D", m.group(1)), bool(m.group(2)), m.group(3))

        def _nface(b):
            s_ = b.get("style") or {}
            if hconv(cfg, "numfaceul"):
                return (bool(s_.get("bold")), round(s_.get("size", body_sz) * 2) / 2.0, s_.get("font"), bool(s_.get("underline")))
            return (bool(s_.get("bold")), round(s_.get("size", body_sz) * 2) / 2.0, s_.get("font"))
        grp = {}
        for c in cands:
            if c["t"] != "p" or c.get("in_cell") or c.get("list"):
                continue
            one_c = _rx58.sub(" ", c.get("text", "")).strip()
            sh = _nshape(one_c)
            if sh:
                grp.setdefault((sh, _nface(c)), []).append(c)
        grp = {k: v for k, v in grp.items() if len(v) >= 2 and len({_rx217.match(_rx58.sub(" ", x["text"]).strip()).group(0) for x in v}) >= 2}
        if grp:
            have = {id(c) for c in cands}
            order = {id(x): n for n, x in enumerate(seq)}
            add = []
            for i, b in enumerate(seq):
                if b["t"] != "p" or id(b) in have or b.get("role", "paragraph") != "paragraph" or b.get("list") or b.get("in_cell") or b.get("outline") or id(b) in _claus:
                    continue
                one = _rx58.sub(" ", b.get("text", "")).strip()
                sh = _nshape(one)
                if not sh or "\n" in b.get("text", "").strip() or len(one) > 260 or not _rx71.search(one):
                    continue
                v = grp.get((sh, _nface(b)))
                if not v or _next_content(seq, i) is None:
                    continue
                prev = [c for c in v if order.get(id(c), 0) < i]
                src = (prev or v)[-1 if prev else 0]
                b["text"] = one
                b["hinfo"] = dict(src["hinfo"])
                add.append(b)
                fire("s-numface", one[:60])
            if add:
                cands.extend(add)
                cands.sort(key=lambda c: order.get(id(c), 0))
    if numhead or inhhead:
        have = {id(c) for c in cands}
        for b, one, mk in numhead:
            if id(b) not in have:
                b.pop("list", None)
                b["text"] = (mk + " " + one) if mk else one
                b["hinfo"] = {"src": "bullet", "fam": None, "plain": False, "numhead": True}
                cands.append(b)
                fire("s-numhead", one[:60])
        for b, lv, one in inhhead:
            b.pop("list", None)
            b["text"] = one
            b["outline"] = lv
            b["hinfo"] = {"src": "outline", "level": lv, "inh": True}
            if id(b) not in have:
                cands.append(b)
            fire("s-inhhead", one[:60])
        order = {id(x): n for n, x in enumerate(seq)}
        cands.sort(key=lambda c: order.get(id(c), 0))
    if (hconv(cfg, "sigblock") or hconv(cfg, "addrbold")) and cands and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf"):
        cands = _letter_filter(cands, seq, cfg)
    if hconv(cfg, "bpeer") and _FMT[0] in ("hwp", "hwpx") and cands:
        cands = _bhead_peers(seq, cands, cfg, branks, body_sz)
    if _r7("drawlabel") and _FMT[0] in ("docx", "doc", "odt", "rtf") and cands and not cfg.get("slides"):
        from .lookrank import drawing_labels
        for b in drawing_labels(blocks, body_sz):
            b["_drawn"] = True
        _n = [c["text"] for c in cands if c.get("_drawn")]
        if _n:
            cands = [c for c in cands if not c.get("_drawn")]
            fire("s-drawlabel", _n[0][:60], n=len(_n))
    _raw = (sum(1 for c in cands if c.get("_authlv")), sum(1 for c in cands if not c.get("_authlv") and not c.get("is_title")))
    _guess = {id(c) for c in cands}
    if cfg.get("_fmt") in ("docx", "doc", "rtf", "odt", "hwp", "hwpx"):
        if hconv(cfg, "tocline"):
            _tl = contents_ids(seq)
            _tl |= contents_again(seq, cands, _tl)
            if hconv(cfg, "tocstyle"):
                _tl |= contents_styled(seq)
            for b in seq:
                if id(b) in _tl and not _TCL_HEAD.match((b.get("text") or "").strip()):
                    b["_tocl"] = b["_tocnest"] = True
            _n = len(cands)
            cands = [c for c in cands if not c.get("_tocl")]
            if len(cands) < _n:
                fire("s-tocline", "", dropped=_n - len(cands))
        if hconv(cfg, "guessnot"):
            cands = _guess_filter(cands, seq, body_sz)
        if _r7("numrow"):
            _nr = [c for c in cands if not c.get("_authlv") and _NUMROW.match((c.get("text") or "").strip())]
            for c in _nr:
                c.pop("hinfo", None)
                fire("s-numrow", c["text"][:60])
            cands = [c for c in cands if not any(c is x for x in _nr)]
        if _r7("remarkline"):
            _rl = [c for c in cands if not c.get("is_title") and _REMARK_LINE.match((c.get("text") or "").strip())]
            for c in _rl:
                c.pop("hinfo", None)
                fire("s-remarkline", c["text"][:60], declared=bool(c.get("_authlv")))
            cands = [c for c in cands if not any(c is x for x in _rl)]
    if cands and (_r7("farline") or _r7("wordseries") or _r7("lookkin")):
        cands = titlekin.add(cands, seq, body_sz, body_bold, _r7("farline"), _r7("wordseries"), _r7("lookkin"), _guess - {id(c) for c in cands})
    cands = _declared_cands(cands, seq, cfg, blocks, body_sz, body_bold, _raw)
    if _r7("midtitle"):
        from .lookrank import mid_title
        _mt = mid_title(cands, seq, body_sz, body_bold)
        if _mt:
            if len(_mt) > 1:
                _one_title(_mt, blocks)
            _mt[0].update(is_title=True, _alone=True, hinfo={"src": "style", "fam": None}, **({"_decltitle": True} if _DECL[0] else {}))
            fire("s-midtitle", _mt[0]["text"][:100], lines=len(_mt))
            _at = {id(b): n for n, b in enumerate(seq)}
            cands = _mt[:1] + [c for c in cands if _at.get(id(c), len(seq)) > _at[id(_mt[0])]]
    cands = _frame_lead(cands, blocks, seq, cfg, body_sz)
    if sum(1 for c in cands if c["hinfo"].get("plain")) >= 5:
        if hconv(cfg, "tlhead") and cfg.get("_fmt") in ("hwp", "hwpx"):
            def _kid_run(c):
                n = _next_content(seq, seq.index(c)) if c in seq else None
                if n is None:
                    return False
                if n["t"] in ("table", "figure"):
                    return True
                m1, m2 = BULLET_RE.match(c.get("text", "")), BULLET_RE.match(n.get("text", "") or "")
                if m1 and m2 and m1.group(1) != m2.group(1):
                    return (branks or {}).get(m2.group(1), 0) > (branks or {}).get(m1.group(1), 0) or                         (n.get("pinfo") or {}).get("left", 0) > (c.get("pinfo") or {}).get("left", 0)
                return bool(m1 and not m2 and _CIRC_ENUM.match(n.get("text", "") or ""))
            cands = [c for c in cands if not c["hinfo"].get("plain") or (_kid_run(c) and not _TL_CLAUSE.search((c.get("text") or "")[(BULLET_RE.match(c.get("text") or "") or _rx218.match("")).end():]))]
        else:
            cands = [c for c in cands if not c["hinfo"].get("plain")]
    def _xf(c):
        if not (hconv(cfg, "explface") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf")):
            return False
        if c["t"] != "p" or c.get("list") or not (c.get("outline") or c.get("inh_outline") or c.get("xf_outline")):
            return False
        stc = c.get("style") or {}
        return bool(stc.get("bold")) and not body_bold or stc.get("size", body_sz) >= body_sz + 0.5
    if hconv(cfg, "leadsent") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf"):
        def _lead(c):
            t = c["text"].strip()
            return t.endswith(":") and len(t.split()) >= 8 and not _rx219.match(t) and \
                not (t.count(":") == 1 and _rx220.match(t))
        _ld = [c for c in cands if _lead(c) and not (_xf(c) and (cfg.get("_fmt") == "odt" or hconv(cfg, "explface25")) and c["text"].count(":") == 1)]
        if _ld:
            for c in _ld:
                fire("s-leadsent", c["text"])
            _li = {id(c) for c in _ld}; cands = [c for c in cands if id(c) not in _li]
    if (hconv(cfg, "pleasep") or hconv(cfg, "brkph")) and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf"):
        def _pp(c):
            t = c["text"].strip()
            if c["t"] != "p" or c.get("in_cell") or c.get("_banner") or c.get("list"):
                return False
            expl = (c.get("hinfo") or {}).get("src") == "outline"
            if hconv(cfg, "pleasep") and _rx221.match(t) and not t.endswith("?"):
                return (not expl) or t.endswith(".")
            if hconv(cfg, "brkph") and t.startswith("[") and not expl and c is not cands[0] and not _rx222.search(t):
                return True
            return False
        _pd = [c for c in cands if _pp(c) and not _xf(c)]
        if _pd:
            for c in _pd:
                fire("s-pleasep", c["text"])
            _pi = {id(c) for c in _pd}; cands = [c for c in cands if id(c) not in _pi]
    if hconv(cfg, "mastlbl") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and len(cands) >= 2:
        _ix = {id(x): n for n, x in enumerate(seq)}
        _numre = _rx223
        _keep = []
        for k, c in enumerate(cands):
            if k + 1 < len(cands) and c["t"] == "p" and not c.get("in_cell") and not c.get("_banner") and not cands[k + 1].get("_banner") \
                    and not (hconv(cfg, "mastxs") and k > 0 and (c.get("outline") or c.get("inh_outline") or c.get("xf_outline"))) \
                    and c["hinfo"]["src"] in ("style", "bold", "outline") and not c["hinfo"].get("fam") and len(c["text"].strip()) <= 60 and not c.get("list") \
                    and not _numre.match(c["text"].strip()) and sum(1 for x in cands if x["text"].strip() == c["text"].strip()) < 3:
                n = cands[k + 1]
                ia, ib = _ix.get(id(c)), _ix.get(id(n))
                sa = (c.get("style") or {}).get("size", body_sz)
                sb = (n.get("style") or {}).get("size", body_sz)
                if ia is not None and ib is not None and ib > ia and sb - sa >= 2.0 and \
                        all(x["t"] == "p" and not x.get("text", "").strip() for x in seq[ia + 1:ib]):
                    fire("s-mastlbl", _rx30.sub(" ", c["text"]).strip()[:60], size=sa, nxt=sb)
                    continue
            _keep.append(c)
        cands = _keep
    cands = [c for c in cands if not _amount_line(c)]
    if hconv(cfg, "mastlbl25") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf") and len(cands) >= 2:
        _c0, _c1 = cands[0], cands[1]
        _t0, _t1 = _rx30.sub(" ", _c0["text"]).strip(), _rx30.sub(" ", _c1["text"]).strip()
        _s0, _s1 = (_c0.get("style") or {}).get("size", body_sz), (_c1.get("style") or {}).get("size", body_sz)
        _i0 = next((n for n, x in enumerate(seq) if x is _c0), 99)
        _pre = sum(1 for x in seq[:_i0] if x.get("t") == "p" and (x.get("text") or "").strip())
        _ok = _pre <= 2 and _c0["t"] == "p" and _c1["t"] == "p" and not _c0.get("in_cell_x") and not _c0.get("list") and not _c0.get("_banner") and not _c1.get("_banner") \
            and not _c0["hinfo"].get("fam") and not _c1["hinfo"].get("fam") and sum(1 for x in cands if x["text"].strip() == _c0["text"].strip()) == 1
        if _ok and _t0.endswith(":") and not _t1.endswith(":") and len(_t0) <= 40 and _c0["hinfo"]["src"] in ("style", "bold", "outline") \
                and _c1["hinfo"]["src"] in ("style", "bold", "outline") and _s1 >= _s0 - 0.3 and len(_t1) > len(_t0):
            fire("s-mastlbl25", _t0[:60], why="label", nxt=_t1[:30])
            cands = cands[1:]
        elif _ok and _c0.get("hdrtitle") and not _c1.get("hdrtitle") and _c1["hinfo"]["src"] in ("style", "outline") and _s1 >= _s0 - 2.5:
            fire("s-mastlbl25", _t0[:60], why="hdrtitle", nxt=_t1[:30])
            cands = cands[1:]
    if hconv(cfg, "attmark") and _FMT[0] in ("hwp", "hwpx"):
        _pos = {id(x): n for n, x in enumerate(seq)}
        for c in cands:
            n = _pos.get(id(c))
            if n is None or c["hinfo"]["src"] not in ("style", "bold") or c["hinfo"].get("fam"):
                continue
            pv = next((x for x in reversed(seq[:n]) if not (x["t"] == "p" and not x.get("text", "").strip())), None)
            if pv is not None and pv.get("_attmark"):
                c["hinfo"] = {"src": "attach", "fam": None, "part_title": True}
    for k in range(1, len(cands)):
        a, c = cands[k - 1], cands[k]
        if a["hinfo"]["src"] == "attach" and c["hinfo"]["src"] == "style" and \
                (c.get("style") or {}).get("size", 0) >= (a.get("style") or {}).get("size", 0) and not c["hinfo"].get("fam"):
            c["hinfo"] = {"src": "attach", "fam": None, "part_title": True}
    mast = None
    if len(cands) > 1 and cands[0]["hinfo"]["src"] in ("style", "bold") and len(cands[0]["text"].strip()) <= 20 and \
            sum(1 for c in cands if c["text"] == cands[0]["text"]) == 1 and cands[1]["hinfo"]["src"] in ("style", "bold") and not cands[0].get("_formtitle") \
            and not cands[0]["hinfo"].get("fam") and len(cands[1]["text"].strip()) > len(cands[0]["text"].strip()) + 8             and not (hconv(cfg, "title2p") and not (hconv(cfg, "orgmast") and org_line(cands[0]["text"], cands[1]["text"])) and cfg.get("_fmt") == "odt" and t2p_ok(cands[0]["text"], cands[1]["text"]) and cands[1].get("outline") is None and cands[1].get("inh_outline") is None
                     and (cands[0].get("style") or {}).get("size") and abs((cands[0].get("style") or {}).get("size", 0) - (cands[1].get("style") or {}).get("size", 0)) <= 0.3
                     and bool((cands[0].get("style") or {}).get("bold")) == bool((cands[1].get("style") or {}).get("bold"))
                     and (cands[0].get("style") or {}).get("size", 0) >= 1.4 * body_sz):
        if hconv(cfg, "mastsib") and _own_text_sibling(cands[0], cands[1], seq):
            cands[0]["_firstsec"] = True
        elif _r7("mastlarge") and len(re.findall(r"[^\W_]", cands[0]["text"])) > 8 and (cands[0].get("style") or {}).get("size", 0) >= 1.25 * ((cands[1].get("style") or {}).get("size", 0) or 99):
            fire("s-mastlarge", cands[0]["text"])
        elif _r7("mastown") and num_family(cands[1]["text"]):
            fire("s-mastown", cands[0]["text"], next=cands[1]["text"][:40])
        else:
            mast = cands[0]
            fire("s-masthead", mast["text"])
            cands = cands[1:]
            msz, nsz = (mast.get("style") or {}).get("size", 0), (cands[0].get("style") or {}).get("size", 0)
            if msz < 1.4 * body_sz or msz <= 1.1 * nsz:
                mast.pop("hinfo", None)
                mast = None
    if hconv(cfg, "tocrem"):
        def _nk(t):
            return _rx131.sub("", t).lower()
        keys = {_nk(c["text"]) for c in cands}
        keep = []
        for c in cands:
            m = _rx224.match(c["text"].strip())
            prev = None
            if m:
                pi = next((k for k, x in enumerate(seq) if x is c), 0)
                prev = next((x for x in reversed(seq[:pi]) if not (x["t"] == "p" and not x.get("text", "").strip())), None)
            after_toc = prev is not None and prev["t"] == "table" and prev.get("kind") == "tabs"
            if m and c["hinfo"]["src"] in ("style", "bold") and len(_nk(m.group(1))) >= 6 and \
                    (after_toc or (_nk(m.group(1)) in keys and _nk(m.group(1)) != _nk(c["text"]))):
                fire("s-tocrem", c["text"])
                continue
            keep.append(c)
        cands = keep
    cands = [c for k, c in enumerate(cands) if not (k + 1 < len(cands) and _rx131.sub("", c["text"]).lower() ==
                                                   _rx131.sub("", cands[k + 1]["text"]).lower() and
                                                   cands[k + 1]["hinfo"]["src"] == "outline" and c["hinfo"]["src"] in ("style", "bold"))]
    if hconv(cfg, "tiercollapse") and _FMT[0] in ("odt", "docx", "doc", "rtf"):
        _tol = 2.0 if _FMT[0] == "odt" else 0.5
        _ol = [c for c in cands if c["hinfo"]["src"] == "outline"]
        _lv = sorted({c["hinfo"]["level"] for c in _ol})
        def _fp(l):
            mem = [c for c in _ol if c["hinfo"]["level"] == l]
            sz = sorted((c.get("style") or {}).get("size", body_sz) for c in mem)[len(mem) // 2]
            bd = sum(1 for c in mem if (c.get("style") or {}).get("bold")) * 2 > len(mem)
            return sz, bd, {num_family(c["text"]) for c in mem}
        _map = {}
        for a, b2 in zip(_lv, _lv[1:]):
            fa, fb = _fp(a), _fp(b2)
            if abs(fa[0] - fb[0]) <= _tol and fa[1] == fb[1] and \
                    not ((fa[2] - {None}) and (fb[2] - {None}) and fa[2] != fb[2]):
                _map[b2] = _map.get(a, a)
        for c in _ol:
            if c["hinfo"]["level"] in _map:
                c["hinfo"]["level"] = _map[c["hinfo"]["level"]]
                fire("s-tiercollapse", c["text"])
    if hconv(cfg, "bheadsent") and _FMT[0] in ("hwp", "hwpx"):
        _drop = [c for c in cands if c["hinfo"]["src"] == "bullet" and _sent_lead_bullet(c.get("text") or "")]
        for c in _drop:
            fire("s-bheadsent", c["text"][:60])
        cands = [c for c in cands if c not in _drop]
    if hconv(cfg, "hwclose") and _FMT[0] == "hwp":
        _drop = [c for c in cands if c["hinfo"]["src"] != "outline" and _hw_closing(c.get("text") or "") and not (hconv(cfg, "bands") and c.get("banner"))]
        for c in _drop:
            fire("s-hwclose", c["text"][:60])
        cands = [c for c in cands if c not in _drop]
    if _FMT[0] in ("hwp", "hwpx"):
        for _sw, _of in (("runtype", lambda c: hwpclass.running(seq, c, lambda b: id(box_of[id(b)]) if box_of.get(id(b)) is not None else None, hconv(cfg, "handlines"))),
                         ("itemrun", lambda c: hwpclass.items(seq, c, lambda b: id(box_of[id(b)]) if box_of.get(id(b)) is not None else None, TOP_BULLETS))):
            _drop = {id(c) for c in _of(cands)} if hconv(cfg, _sw) else ()
            for c in cands:
                if id(c) in _drop:
                    c.pop("hinfo", None)
                    fire("s-" + _sw, c["text"][:60])
            cands = [c for c in cands if id(c) not in _drop]
    if hconv(cfg, "closing") and _FMT[0] in ("hwp", "hwpx"):
        for c in hwpclass.closing(seq, cands):
            c.pop("hinfo", None)
            fire("s-closing", c["text"][:60])
            cands = [x for x in cands if x is not c]
    if hconv(cfg, "tabnames") and _FMT[0] in ("hwp", "hwpx"):
        _drop = {id(c) for c in hwpclass.captions(seq, cands, body_sz, hconv(cfg, "tabnames2"))}
        for b in paras:
            if b.get("_rulea_h") and hwpclass.in_middle(b, body_sz) and hwpclass.names_table(b, hconv(cfg, "tabnames2")):
                b["_tabname"] = True
        for c in cands:
            if id(c) in _drop:
                c.pop("hinfo", None)
                fire("s-tabname", c["text"][:60])
        cands = [c for c in cands if id(c) not in _drop]
    if hconv(cfg, "subtitles") and _FMT[0] in ("hwp", "hwpx"):
        _drop = {id(c) for c in hwpfront.subtitles(cands, seq, box_of, body_sz)}
        for c in cands:
            if id(c) in _drop:
                c.pop("hinfo", None)
                fire("s-hwpsubtitle", c["text"][:60])
        cands = [c for c in cands if id(c) not in _drop]
    if hconv(cfg, "sibtitle") and _FMT[0] in ("hwp", "hwpx"):
        cands = _sibling_titles(cands, seq, cfg, branks)
    _assign_levels(cands, body_sz)
    if len(cands) >= 3 and len({c["hinfo"]["level"] for c in cands if c["hinfo"]["src"] != "box"}) == 1 and \
            all(c["hinfo"]["src"] != "outline" for c in cands):
        lead = 0
        for x in seq:
            if x is cands[0]:
                break
            if x["t"] == "p" and x.get("role", "paragraph") == "paragraph" and x.get("text", "").strip():
                lead += 1
        if lead <= 1:
            for c in cands[1:]:
                c["hinfo"]["level"] += 1
            fire("s-title-top", cands[0]["text"])
    l1 = [c for c in cands if c.get("leadline") == 1]
    if l1 and mast is None:
        l2 = [c for c in cands if c.get("leadline") == 2]
        floor = 3 if l2 else 2
        for c in cands:
            if c is l1[0]:
                c["hinfo"]["level"] = 1
            elif l2 and c is l2[0]:
                c["hinfo"]["level"] = 2
            elif c["hinfo"]["src"] != "outline":
                c["hinfo"]["level"] = max(c["hinfo"]["level"], floor)
    if mast is not None:
        mast["hinfo"]["level"] = 1
        cands = [mast] + cands
    _was_item = [b for b in cands if b.get("list")] if _FMT[0] == "html" and hconv(cfg, "headkids") else []
    for b in cands:
        b["role"] = "heading"
        b["level"] = b["hinfo"]["level"]
        b.pop("list", None)
        fire({"outline": "s-outline", "style": "s-hstyle", "bold": "s-hbold", "attach": "s-attach",
              "bullet": "s-bhead", "bracket": "s-bracket", "box": "s-boxtitle"}[b["hinfo"]["src"]], b["text"], level=b["level"], fam=b["hinfo"].get("fam"),
             size=(b.get("style") or {}).get("size"), bold=(b.get("style") or {}).get("bold"))
    from .headtree import cleanup
    cleanup(blocks, cfg)
    if _FMT[0] in ("html", "epub", "eml") and hconv(cfg, "weblevels"):
        _was = [(c, c["level"]) for c in cands if c.get("role") == "heading" and c.get("level")]
        for c in cands:
            if c.get("role") == "heading" and c.get("level") and c["hinfo"]["src"] == "outline" and c.get("outline") and c["level"] != min(6, c["outline"]):
                fire("s-weblevels", c["text"][:60], before=c["level"], after=min(6, c["outline"]))
                c["level"] = min(6, c["outline"])
        if hconv(cfg, "webguess"):
            _web_guess(_was)
    if _was_item:
        _head_kids(blocks, _was_item)
    if _FMT[0] == "rtf" and hconv(cfg, "rtfauth"):
        from .headtree import _flat
        last = None
        for b in _flat(blocks):
            if b.get("role") != "heading" or not b.get("level"):
                continue
            if b.get("outline"):
                if b["level"] != min(6, b["outline"]):
                    fire("r-rtfauth", b.get("text", "")[:60], before=b["level"], after=min(6, b["outline"]))
                b["level"] = min(6, b["outline"])
                last = b["level"]
            elif last is not None:
                b["level"] = min(6, last + 1)
    for b in cands:
        if b.pop("_attcont", False):
            b["role"] = "paragraph"
            b.pop("level", None)
            fire("s-attlist", b["text"])
    if _FMT[0] == "epub" and cfg.get("_book"):
        from . import booktree
        booktree.run([b for b, _ in _iter_paras(blocks)], cfg["_book"], lambda name: hconv(cfg, name))
    _lists(blocks)
    if hconv(cfg, "ladderdepth") and _FMT[0] in ("hwp", "hwpx", "docx", "doc", "odt", "rtf"):
        from .ladder import ladder_depth
        ladder_depth(blocks, fire, flat=hconv(cfg, "ladderflat"), orph=False)
    if hconv(cfg, "circsent") and _FMT[0] in ("hwp", "hwpx"):
        _circsent_depth(blocks, fire)
        if hconv(None, "r151Akid"):
            _r151_kid(blocks, fire)
    if hconv(cfg, "listladder") and _FMT[0] in ("hwp", "hwpx"):
        from . import hwplist
        hwplist.relevel(blocks, 0.5 if _FMT[0] == "hwp" else 1.0)
    _lone_arrows(blocks)
    _captions(blocks)
    return blocks


_CIRC_PFX = _rx225


def _same_circ_series(a, b):
    from .headtree import _circ_fam
    return _CIRC_PFX.match(a) is not None and _CIRC_PFX.match(b) is not None and _circ_fam(a) == _circ_fam(b)


def _circsent_depth(blocks, fire):
    for b in blocks:
        if b["t"] == "box":
            _circsent_depth(b.get("kids", []), fire)
    runs = {}
    if hconv(None, "circsent2"):
        for k, b in enumerate(blocks):
            if not (b["t"] == "p" and b.get("list") is not None and b.get("_csrun")):
                continue
            c0 = None
            for x in blocks[k + 1:]:
                if x["t"] != "p":
                    break
                if not (x.get("text") or "").strip() and x.get("list") is None:
                    continue
                if x.get("list") is None or x.get("_csrun") or x.get("role") == "heading":
                    break
                c0 = x["list"].get("level", 0)
                break
            d = b["list"].get("level", 0)
            if c0 == 0 and d > 0 and hconv(None, "r156Adep"):
                b["list"]["level"] = 0
                for x in blocks[k + 1:]:
                    if x["t"] != "p":
                        break
                    if not (x.get("text") or "").strip() and x.get("list") is None:
                        continue
                    if x.get("list") is None or x.get("_csrun") or x.get("role") == "heading":
                        break
                    x["list"]["level"] = min(5, x["list"].get("level", 0) + 1)
                fire("s-r156Adep", b.get("text", "")[:40], frm=d, to=0)
            elif c0 is not None and 1 <= c0 <= d:
                b["list"]["level"] = c0 - 1
                fire("s-circsentkid", b.get("text", "")[:40], frm=d, to=c0 - 1)
            elif c0 is not None and c0 > d + 1:
                for x in blocks[k + 1:]:
                    if x["t"] != "p":
                        break
                    if not (x.get("text") or "").strip() and x.get("list") is None:
                        continue
                    if x.get("list") is None or x.get("_csrun") or x.get("role") == "heading":
                        break
                    if x["list"].get("level", 0) < c0:
                        break
                    x["list"]["level"] = x["list"]["level"] - (c0 - d - 1)
                fire("s-circsentkid", b.get("text", "")[:40], frm=c0, to=d + 1)
    for k, b in enumerate(blocks):
        if b["t"] == "p" and b.get("list") is not None and b.get("_csrun"):
            runs.setdefault(b["_csrun"], []).append(k)
    for ks in runs.values():
        d = min(blocks[k]["list"].get("level", 0) for k in ks)
        if hconv(None, "r156Adep"):
            _t0 = blocks[ks[0]].get("text") or ""
            for x in reversed(blocks[:ks[0]]):
                if x["t"] != "p":
                    continue
                xt = x.get("text") or ""
                if _t0[:1] and xt[:1] and _same_circ_series(_t0, xt):
                    if x.get("role") == "heading":
                        d = 0
                    break
                if x.get("role") == "heading" and not _CIRC_PFX.match(xt) and not _rx226.match(xt):
                    break
        if hconv(None, "circsent2"):
            pv = next((x for x in reversed(blocks[:ks[0]]) if x["t"] != "p" or (x.get("text") or "").strip() or x.get("list") is not None), None)
            if pv is not None and pv["t"] == "p" and pv.get("role") == "heading":
                d = 0
        for k in ks:
            old = blocks[k]["list"].get("level", 0)
            if old == d:
                continue
            delta = d - old
            blocks[k]["list"]["level"] = d
            fire("s-circsentdepth", blocks[k].get("text", "")[:40], frm=old, to=d)
            for x in blocks[k + 1:]:
                if x["t"] != "p" or x.get("_csrun"):
                    break
                xl = x.get("list")
                if xl is None or xl.get("level", 0) <= old:
                    if (x.get("text") or "").strip() or xl is not None:
                        break
                    continue
                xl["level"] = max(d + 1, min(5, xl.get("level", 0) + delta))


def _r151_kid(blocks, fire):
    for b in blocks:
        if b["t"] == "box":
            _r151_kid(b.get("kids", []), fire)
    rk = None
    n = len(blocks)
    for k, b in enumerate(blocks):
        if not (b["t"] == "p" and b.get("list") is not None and b.get("_csrun")):
            continue
        d = b["list"].get("level", 0)
        j = k + 1
        while j < n:
            x = blocks[j]
            if x["t"] != "p" or x.get("role") == "heading":
                break
            xl = x.get("list")
            if xl is None:
                tx = (x.get("text") or "").strip()
                if tx and not NOTE_RE.match(tx):
                    break
                j += 1
                continue
            if x.get("_csrun"):
                break
            if xl.get("explicit"):
                j += 1
                continue
            lv = xl.get("level", 0)
            if lv < d and not xl.get("note"):
                break
            if lv == d and not xl.get("note"):
                if rk is None:
                    rk = _doc_bullet_ranks(blocks)
                mk = _marker_kind(x)
                if mk.startswith("b:") and rk.get(mk[2:]) == 0:
                    break
                delta = d + 1 - lv
                m = j
                while m < n and blocks[m]["t"] == "p":
                    y = blocks[m]
                    yl = y.get("list")
                    if m > j and (yl is None or yl.get("level", 0) <= lv or y.get("_csrun")):
                        if yl is None and not (y.get("text") or "").strip():
                            m += 1
                            continue
                        if yl is None and NOTE_RE.match((y.get("text") or "").strip()):
                            m += 1
                            continue
                        break
                    if yl is not None and not yl.get("explicit"):
                        yl["level"] = min(5, yl.get("level", 0) + delta)
                    m += 1
                fire("s-r151Akid", x.get("text", "")[:40], frm=lv, to=lv + delta)
                j = m
                continue
            j += 1


ARROWS = "⇒⇨➔➜➙➛➝➞"


def _lone_arrows(blocks):
    def is_arrow(b):
        return b is not None and b["t"] == "p" and (b.get("list") or {}).get("marker", "")[:1] in ARROWS and \
            (b.get("list") or {}).get("marker")
    for k, b in enumerate(blocks):
        if b["t"] == "box":
            _lone_arrows(b.get("kids", []))
        elif is_arrow(b):
            prev = blocks[k - 1] if k else None
            nxt = blocks[k + 1] if k + 1 < len(blocks) else None
            if not (prev is not None and prev["t"] == "p" and prev.get("list")) and \
                    not (nxt is not None and nxt["t"] == "p" and nxt.get("list")):
                if hconv(None, "arrownest") and _FMT[0] in ("hwp", "hwpx"):
                    j, par = k - 1, None
                    while j >= 0 and k - j <= 4 and blocks[j]["t"] == "p":
                        x = blocks[j]
                        xl = x.get("list")
                        if (xl and xl.get("note")) or (not xl and _rx227.match(x.get("text", ""))):
                            j -= 1
                            continue
                        if xl and (xl.get("marker") or "") in ("\u3147", "o", "\u25cb", "\u25e6"):
                            par = x
                        break
                    if par is not None:
                        b["list"]["level"] = par["list"].get("level", 0) + 1
                        fire("s-arrownest", b.get("text", ""))
                        continue
                b.pop("list", None)
                fire("s-arrowlone", b.get("text", ""))


_EPUB_KW_RE = _rx228
_EPUB_EQ_RE = _rx229


_EPUB_BYLINE_RE = _rx230
_EPUB_CLAUSE_RE = _rx231


def _epub_nothead(one):
    if CAPTION_RE.match(one):
        return True
    if _EPUB_KW_RE.match(one):
        return True
    if _EPUB_EQ_RE.search(one):
        return True
    if len(one.split()) >= 4 and _rx232.search(one):
        return True
    if _EPUB_BYLINE_RE.match(one) and len(one.split()) <= 12 and not _rx233.search(one):
        return True
    if _EPUB_CLAUSE_RE.match(one):
        return True
    return False


_HW_CLOSE_RE = _rx234


def _hw_closing(t):
    return bool(_HW_CLOSE_RE.search(t.strip()))


def _own_text_sibling(a, c, seq):
    f = lambda b: ((b.get("style") or {}).get("size", 0), bool((b.get("style") or {}).get("bold")))  # noqa: E731
    if abs(f(a)[0] - f(c)[0]) > 0.3 or f(a)[1] != f(c)[1]:
        return False
    i, j = (next((n for n, x in enumerate(seq) if x is b), None) for b in (a, c))
    return i is not None and j is not None and any(
        x["t"] == "table" and len(x.get("rows") or []) > 1 and _r7("tablegap") or x["t"] == "p" and x.get("role", "paragraph") == "paragraph" and len((x.get("text") or "").strip()) >= 30 and SENT_END.search(x["text"].strip()) for x in seq[i + 1:j])


def _demote_masthead(cands):
    first_top = next((i for i, b in enumerate(cands) if b["hinfo"]["level"] == 1), None)
    if first_top is None:
        return cands
    out = []
    texts = [b["text"] for b in cands]
    for i, b in enumerate(cands):
        if i < first_top and b["hinfo"]["src"] in ("style", "bold") and b["hinfo"]["level"] > 1 and \
                texts.count(b["text"]) == 1 and len(b["text"]) <= 20:
            fire("s-masthead", b["text"])
            b.pop("hinfo", None)
            continue
        out.append(b)
    return out


def _head_kids(blocks, was):
    ids = {id(b) for b in was}
    for i, b in enumerate(blocks):
        if id(b) not in ids:
            continue
        run = []
        for x in blocks[i + 1:]:
            if x.get("t") != "p" or not x.get("list") or x.get("role") == "heading":
                break
            run.append(x["list"])
        up = min((x.get("level", 0) for x in run), default=0)
        if up > 0:
            fire("s-headkids", b["text"][:60], items=len(run))
            for x in run:
                x["level"] -= up


def _web_guess(was):
    for i, (c, lv) in enumerate(was):
        if c["hinfo"]["src"] == "outline" and c.get("outline"):
            continue
        a = next(((x, l0) for x, l0 in reversed(was[:i]) if x["hinfo"]["src"] == "outline" and x.get("outline") and l0 <= lv), None)
        if a is not None and c["level"] != min(6, a[0]["level"] + lv - a[1]):
            fire("s-webguess", c["text"][:60], before=c["level"], after=min(6, a[0]["level"] + lv - a[1]))
            c["level"] = min(6, a[0]["level"] + lv - a[1])


def _assign_levels(cands, body_sz):
    if not cands:
        return
    outl = [b for b in cands if b["hinfo"]["src"] == "outline"]
    att = [b for b in cands if b["hinfo"]["src"] == "attach"]
    bul = [b for b in cands if b["hinfo"]["src"] in ("bullet", "bracket", "box")]
    rest = [b for b in cands if b["hinfo"]["src"] in ("style", "bold")]
    top_outline = min((b["hinfo"]["level"] for b in outl), default=None)
    _ul = hconv(None, "ulrank") and _FAQ[0]
    _bsz = max(((b.get("style") or {}).get("size", body_sz) for b in rest if b.get("_banner")), default=None) if hconv(None, "bandhead") else None
    if _bsz is not None:
        for b in rest:
            if b.get("_banner") and 0 < _bsz - (b.get("style") or {}).get("size", body_sz) <= 2:
                b["style"] = dict(b.get("style") or {}, size=_bsz)
    keys = sorted({(round((b.get("style") or {}).get("size", body_sz) * 2) / 2, bool((b.get("style") or {}).get("bold")),
                    _ul and bool((b.get("style") or {}).get("underline"))) for b in rest}, key=lambda k: (-k[0], not k[1], not k[2]))
    rank = {k: i + 1 for i, k in enumerate(keys)}
    for b in rest:
        st = b.get("style") or {}
        k = (round(st.get("size", body_sz) * 2) / 2, bool(st.get("bold")), _ul and bool(st.get("underline")))
        lv = _lv0 = rank[k]
        if top_outline is not None:
            k = k[:2]
            osz = max((ob.get("style") or {}).get("size", body_sz) for ob in outl)
            lv = 1 if k[0] > osz * 1.1 else max(1, top_outline) + lv
            if (_FMT[0] == "epub" and hconv(None, "epubimpl")) or (_FMT[0] == "html" and hconv(None, "htmlimpl")):
                _ci = cands.index(b)
                _prev = [c for c in reversed(cands[:_ci]) if c["hinfo"]["src"] == "outline"]
                if not _prev:
                    _pre = [c for c in cands[:_ci + 1] if c["hinfo"]["src"] in ("style", "bold")]
                    _fs = lambda c: (c.get("style") or {}).get("size") or body_sz  # noqa: E731
                    _first = next((c for c in cands if c["hinfo"]["src"] in ("style", "bold")), None)
                    _after = [c for c in cands[:cands.index(outl[0])] if c["hinfo"]["src"] in ("style", "bold") and c is not _first]
                    if b is _first and all(_fs(b) > _fs(c) + 0.5 for c in _after) and k[0] > (outl[0].get("style") or {}).get("size", 0) * 1.05:
                        lv = max(1, top_outline - 1)
                    else:
                        lv = max(1, top_outline)
                if _prev:
                    lv = min(c["hinfo"]["level"] for c in _prev)
                    for c in _prev:
                        _S = (c.get("style") or {}).get("size") or body_sz
                        if _S > k[0] + 0.5:
                            lv = c["hinfo"]["level"] + _lv0
                            break
                        if abs(_S - k[0]) <= 0.5:
                            lv = c["hinfo"]["level"]
                            break
        b["hinfo"]["level"] = lv
    if outl and hconv(None, "odtsamesib") and _FMT[0] == "odt":
        _of = collections.defaultdict(list)
        for b in cands:
            st = b.get("style") or {}
            if not st.get("size") or b is cands[0]:
                continue
            fk = (round(st["size"] * 2) / 2, bool(st.get("bold")))
            if b["hinfo"]["src"] == "outline":
                _of[fk].append(b["hinfo"]["level"])
            elif b["hinfo"]["src"] in ("style", "bold") and not b["hinfo"].get("fam"):
                lvs = _of.get(fk)
                if lvs and len(set(lvs)) == 1 and b["hinfo"]["level"] != lvs[0]:
                    b["hinfo"]["level"] = lvs[0]
                    fire("s-odtsamesib", b["text"], why="assign")
    for b in rest:
        if b["hinfo"].get("titlelabel"):
            b["hinfo"]["level"] = 0
    for fam in {b["hinfo"].get("fam") for b in rest if b["hinfo"].get("fam") in ("dec", "han", "jang", "jeol", "roman")}:
        mem = [b for b in rest if b["hinfo"].get("fam") == fam]
        lo = min(b["hinfo"]["level"] for b in mem)
        for b in mem:
            b["hinfo"]["level"] = lo
    fam_order = [f for f, _ in NUM_PATTERNS]
    by_rank = collections.defaultdict(list)
    for b in rest:
        by_rank[b["hinfo"]["level"]].append(b)
    shift = 0
    final = {}
    for lv in sorted(by_rank):
        fams = sorted({b["hinfo"].get("fam") for b in by_rank[lv] if b["hinfo"].get("fam")}, key=fam_order.index)
        for b in by_rank[lv]:
            f = b["hinfo"].get("fam")
            extra = fams.index(f) if f in fams else 0
            final[id(b)] = lv + shift + extra
        shift += max(0, len(fams) - 1)
    for b in rest:
        b["hinfo"]["level"] = final[id(b)]
    last_num = None
    for b in cands:
        if b["hinfo"]["src"] == "style":
            if b["hinfo"].get("fam") == "circd":
                b["hinfo"]["level"] = (last_num["hinfo"]["level"] + 1) if last_num is not None else 2
            elif b["hinfo"].get("fam") in ("dec", "han", "roman", "jang", "jeol"):
                last_num = b
    body = [b2 for b2 in cands if b2["hinfo"]["src"] in ("style", "bold", "outline") and "level" in b2["hinfo"]]
    if body:
        top = min(b2["hinfo"]["level"] for b2 in body)
        tops = [b2 for b2 in body if b2["hinfo"]["level"] == top]
        titled = len(tops) == 1 and tops[0] is body[0] and len(body) > 1 and \
            (not att or cands.index(tops[0]) < cands.index(att[0]))
        a_lv = top + 1 if titled else top
    else:
        a_lv = 1
    for b in att:
        b["hinfo"]["level"] = a_lv
    deepest = max([b2["hinfo"]["level"] for b2 in rest + att] + [0])
    prev = None
    for b in cands:
        if b["hinfo"]["src"] in ("bullet", "bracket", "box"):
            b["hinfo"]["level"] = (min(deepest, 1) if deepest else 0) + 1
            if b["hinfo"]["src"] in ("bracket", "box") and prev is not None and prev["hinfo"]["src"] == "bullet":
                b["hinfo"]["level"] = prev["hinfo"]["level"] + 1
        prev = b
    lv_all = sorted({b["hinfo"]["level"] for b in cands})
    ren = {v: i + 1 for i, v in enumerate(lv_all)}
    cut = 12 if _FMT[0] in ("hwp", "hwpx") and hconv(None, "deeplevels") else 6
    for b in cands:
        b["hinfo"]["level"] = min(cut, ren[b["hinfo"]["level"]])


def _marker_kind(b):
    mk = (b.get("list") or {}).get("marker", "") or ""
    if not b["list"].get("ordered"):
        return "b:" + mk
    for kind, rx in (("pp", r"^\(\d"), ("p", r"^\d+\)"), ("d", r"^\d"), ("c", r"^[①-⑳]"), ("hp", r"^\(?[가-하]\)"),
                     ("h", r"^[가-하]"), ("l", r"^\(?[a-zA-Z]"), ("r", r"^[ivx]")):
        if re.match(rx, mk):
            return "o:" + kind
    return "o:?"


def _is_item_text(t):
    return bool(BULLET_RE.match(t) or ENUM_RE.match(t)) and not NOTE_RE.match(t)


STARNOTE_RE = _rx235


def _note_after_item(bl, b, nest=False):
    i = next((k for k, x in enumerate(bl) if x is b), None)
    if not i:
        return False
    p = bl[i - 1]
    if nest:
        return p["t"] == "p" and bool((p.get("list") or {}).get("nest"))
    return p["t"] == "p" and bool(p.get("list") or _is_item_text(p.get("text", "")))


def _note_between(bl, b):
    i = next((k for k, x in enumerate(bl) if x is b), None)
    if i is None or i == 0 or i + 1 >= len(bl):
        return False
    p, n = bl[i - 1], bl[i + 1]
    ok = lambda x: x["t"] == "p" and (x.get("list") or _is_item_text(x.get("text", "")))
    return ok(p) and ok(n)


def _doc_bullet_ranks(blocks):
    seq = []
    for bl in _blocks_lists(blocks):
        seq.extend(x for x in bl if x.get("t") == "p")
    return _bullet_ranks(seq)


_DASH_CACHE = {}


_QUOTE_END = re.compile(r"[\"\u201d\u2019\u00bb\u300d\u300f'][\s.,!?\u3002]*$")


def _slide_marker_ok(bl, b, txt, m):
    g = m.group(1)
    if g in "+-" and m.end(1) == m.end() and txt[m.end():m.end() + 1].isdigit():
        return False
    if g not in "-\u2013\u2014":
        return True
    i = next((k for k, x in enumerate(bl) if x is b), None)
    if i is None:
        return True
    near = [x.get("text", "") if x["t"] == "p" else "" for x in (bl[i - 1] if i else {"t": ""}, bl[i + 1] if i + 1 < len(bl) else {"t": ""})]
    if _QUOTE_END.search(near[0]):
        return False
    return g == "-" or any(t.lstrip()[:1] == g for t in near)


def _dash_ok(bl, b):
    _t = b.get("text", "")
    _al = sum(1 for ch in _t if ch.isalpha())
    if _al and sum(1 for ch in _t if "\uac00" <= ch <= "\ud7a3") >= 0.3 * _al:
        return True
    key = id(bl)
    st = _DASH_CACHE.get(key)
    if st is None or st[0] is not bl or st[1] != len(bl):
        paras = [x for x in bl if x["t"] == "p" and x.get("role", "paragraph") == "paragraph"]
        isd = lambda x: x["t"] == "p" and _rx236.match(x.get("text", "")) is not None  # noqa: E731
        frac = sum(1 for x in paras if isd(x)) / max(1, len(paras))
        ok = set()
        i = 0
        while i < len(bl):
            if isd(bl[i]):
                j = i
                while j < len(bl) and isd(bl[j]):
                    j += 1
                _nb = [bl[x] for x in (i - 1, j) if 0 <= x < len(bl) and bl[x]["t"] == "p"]
                if any((lambda m_: m_ is not None and m_.group(1) not in ("\u2013", "\u2014"))(BULLET_RE.match(x.get("text", ""))) for x in _nb):
                    ok.update(id(bl[k]) for k in range(i, j))
                    i = j
                    continue
                ln = sorted(len(bl[k].get("text", "")) for k in range(i, j))
                if j - i >= 3 and ln[len(ln) // 2] <= 100 and frac < 0.1:
                    ok.update(id(bl[k]) for k in range(i, j))
                i = j
            else:
                i += 1
        st = (bl, len(bl), ok)
        _DASH_CACHE.clear()
        _DASH_CACHE[key] = st
    return id(b) in st[2]


_LISTSTART = re.compile("\\s*(?:[\\d(*\u203b\uc8fc\\-\u2013\u2014+\u2022\u00b7\u2219\u25e6\u2023\u2043\u25cb\u25cf\u25ce\u25c7\u25c6\u25a1\u25a0\u25aa\u25ab\u25b6\u25b7\u25ba\u25b8\u27a2\u27a4\u21d2\u21e8\u2794\u279c\u2799\u279b\u279d\u279e\u2713\u2714\u2605\u2606\u274d\u274f\u2751\u25a3\u25c8\u25c9\u3147\u2460-\u2473\ue000-\uf8ff\U000f0000-\U000ffffd"
                        "\uac00\ub098\ub2e4\ub77c\ub9c8\ubc14\uc0ac\uc544\uc790\ucc28\uce74\ud0c0\ud30c\ud558" + GLYPHBU + "]|o\\s|[a-zA-Z][.)]|(?:i{1,3}|iv|vi{0,3}|ix|x)\\.|[ivx]+\\))")
_WALK_FAST = [True]


def _dash_items(blocks):
    under = [False]

    def walk(bl):
        for b in bl:
            if b["t"] == "box":
                walk(b["kids"])
            elif b["t"] == "table":
                for row in b["rows"]:
                    for c in row:
                        walk(c["kids"])
            elif b["t"] == "p" and (b.get("text") or "").strip():
                txt = b["text"].strip()
                if b.get("role") == "heading":
                    under[0] = True
                elif under[0] and b.get("role", "paragraph") == "paragraph":
                    mark = (b["list"].get("marker") or "")[:1] if b.get("list") else txt[:1]
                    if mark not in ("-", "\u2013"):
                        under[0] = False
                    elif DASHSUB_RE.match(txt.replace("\n", " ")) and txt[-1] in "-\u2013":
                        b["_dashitem"] = True
    walk(blocks)


def _lists(blocks):
    if _r7("dashitem"):
        _dash_items(blocks)
    def walk(bl):
        if _WALK_FAST[0] and type(bl) is list and len(bl) <= 1:
            if not bl:
                _b0 = None
            else:
                _b0 = bl[0]
                if _b0["t"] != "p" or (_b0.get("role", "paragraph") == "paragraph" and not _b0.get("plain_line") and
                                       (_b0.get("list") or _LISTSTART.match(_b0.get("text", "")) is not None)):
                    _b0 = False
            if _b0 is not False:
                if (_FMT[0] == "docx" or (_FMT[0] == "doc" and hconv(None, "dltypparent"))) and hconv(None, "typparent"):
                    _typparent(bl)
                return
        run = []
        pos = {id(x): ix for ix, x in enumerate(bl)}
        kvotes = {}
        prevrun = [None]

        def close():
            if not run:
                return
            lefts = sorted({(b.get("pinfo") or {}).get("left", 0) for b in run if not b.get("list", {}).get("nest")})
            _npx = False
            if any(b.get("_nestpar") for b in run) and hconv(None, "nestpar"):
                _lx = sorted({(b.get("pinfo") or {}).get("left", 0) for b in run if not b.get("list", {}).get("nest") and not b.get("_nestpar")})
                if len(_lx) > 1:
                    lefts, _npx = _lx, True
            _lvdone = {}
            _lmap = None
            if (hconv(None, "leftclu") and _FMT[0] in ("hwp", "hwpx") or hconv(None, "odtlistclu") and _FMT[0] == "odt") and len(lefts) > 1:
                _tol = 6 if _FMT[0] == "odt" else 1000
                _lmap, _cl = {}, 0
                for _i, _v in enumerate(lefts):
                    if _i and _v - lefts[_i - 1] > _tol:
                        _cl += 1
                    _lmap[_v] = _cl
                if _cl == 0:
                    lefts = lefts[:1]
                else:
                    lefts = list(range(_cl + 1))
            stack = []
            last_lv = 0
            forced = None
            if hconv(None, "r151Asum") and _FMT[0] in ("hwp", "hwpx") and len(lefts) <= 1 and prevrun[0] is None:
                _its = [x for x in run if x.get("list") and not x["list"].get("explicit") and not x["list"].get("note")]
                _ks = [_marker_kind(x) for x in _its]
                _n = 0
                while _n < len(_ks) and _ks[_n] == _ks[0]:
                    _n += 1
                if _n >= 2 and _n < len(_ks) and _ks[0] in ("b:-", "b:–", "b:—") and len(_ks[_n]) == 3 and _ks[_n][2] in "□■◈○ㅇ❍◇▪●" and _its[:_n] == run[:_n]:
                    for x in run[:_n]:
                        x["list"]["level"] = 0
                        fire("s-r151Asum", x.get("text", "")[:40])
                    del run[:_n]
            if hconv(None, "ptopdepth") and _FMT[0] in ("hwp", "hwpx") and prevrun[0] and len(lefts) <= 1:
                pl, pk, plv, ppos = prevrun[0][:4]
                f0 = next((x for x in run if not x["list"].get("explicit") and not x["list"].get("note")), None)
                if f0 is not None and plv > 0 and abs((f0.get("pinfo") or {}).get("left", 0) - pl) <= 1000 and \
                        _marker_kind(f0) == pk and 0 < pos.get(id(f0), -99) - ppos <= 3:
                    forced = plv
            if hconv(None, "ptopstack") and _FMT[0] in ("hwp", "hwpx") and prevrun[0] and len(prevrun[0]) > 4 and prevrun[0][4] and len(lefts) <= 1:
                pl, pk, plv, ppos, pstack, ppg = prevrun[0][:6]
                f0 = next((x for x in run if not x["list"].get("explicit") and not x["list"].get("note")), None)
                if f0 is not None and f0.get("page") is not None and ppg is not None and f0.get("page") > ppg and                         abs((f0.get("pinfo") or {}).get("left", 0) - pl) <= 0 and _marker_kind(f0) in pstack and                         0 < pos.get(id(f0), -99) - ppos <= 3 and all(bl[k_]["t"] == "box" and any(BULLET_RE.match(x_.get("text", "") or "") for x_ in bl[k_].get("kids", []) if x_.get("t") == "p") for k_ in range(ppos + 1, pos[id(f0)])):
                    stack = list(pstack)
                    fire("s-ptopstack", f0.get("text", "")[:40])
            if hconv(None, "ptopcont") and _FMT[0] in ("hwp", "hwpx") and prevrun[0] and len(prevrun[0]) > 6 and prevrun[0][4] and len(lefts) <= 1 and forced is None:
                pl, pk, plv, ppos, _pst, ppg, ptxt = prevrun[0]
                f0 = next((x for x in run if not x["list"].get("explicit") and not x["list"].get("note")), None)
                if f0 is not None and plv > 0 and f0.get("page") is not None and ppg is not None and f0.get("page") > ppg and                         pos.get(id(f0), -99) - ppos == 2 and abs((f0.get("pinfo") or {}).get("left", 0) - pl) <= 0 and                         _marker_kind(f0) == pk and not _rx237.search(ptxt) and                         bl[ppos + 1]["t"] == "p" and not bl[ppos + 1].get("list") and bl[ppos + 1].get("role", "paragraph") == "paragraph" and                         bl[ppos + 1].get("page") == f0.get("page") and not BULLET_RE.match(bl[ppos + 1].get("text", "") or ""):
                    stack = list(_pst)
                    fire("s-ptopcont", f0.get("text", "")[:40])
            if hconv(None, "r151Acap") and _FMT[0] in ("hwp", "hwpx") and len(lefts) <= 1 and forced is None and not stack and prevrun[0] and len(prevrun[0]) > 4 and prevrun[0][4]:
                _f0 = next((x for x in run if not x["list"].get("explicit") and not x["list"].get("note")), None)
                if _f0 is not None and pos.get(_f0 and id(_f0), -1) > prevrun[0][3] and _marker_kind(_f0).startswith("b:"):
                    _rk = _doc_bullet_ranks(blocks)
                    _ps0 = prevrun[0][4][0]
                    _kf = _marker_kind(_f0)
                    _btw = bl[prevrun[0][3] + 1:pos[id(_f0)]]
                    _capre = _rx238
                    _pairs = 0
                    _its2 = [x for x in bl if x["t"] == "p" and x.get("list") and not x["list"].get("explicit") and not x["list"].get("note")]
                    for _a, _b in zip(_its2, _its2[1:]):
                        if _marker_kind(_a) == _ps0 and _marker_kind(_b) == _kf:
                            _pairs += 1
                    if _ps0.startswith("b:") and _rk.get(_ps0[2:]) == 0 and _rk.get(_kf[2:], 0) == 1 and _pairs >= 2 and _kf != _ps0 and len(_btw) <= 12 \
                            and any(x["t"] in ("box", "table") for x in _btw) \
                            and all(x["t"] != "p" or (not (x.get("text") or "").strip() and not x.get("list")) or (x.get("role") == "heading" and _capre.match(x.get("text") or "")) or NOTE_RE.match(x.get("text") or "") for x in _btw):
                        stack = [k_ for k_, r_ in sorted(((("b:" + m_), r_) for m_, r_ in _rk.items()), key=lambda z: z[1]) if r_ < _rk[_kf[2:]]]
                        if stack and stack[0] == _ps0:
                            fire("s-r151Acap", _f0.get("text", "")[:40], stack="".join(k_[2:] for k_ in stack))
                        else:
                            stack = []
            if hconv(None, "r151Acap2") and _FMT[0] in ("hwp", "hwpx") and len(lefts) <= 1 and forced is None and not stack and prevrun[0] and len(prevrun[0]) > 4 and prevrun[0][4]:
                _f0 = next((x for x in run if not x["list"].get("explicit") and not x["list"].get("note")), None)
                if _f0 is not None and pos.get(id(_f0), -1) > prevrun[0][3] and _marker_kind(_f0).startswith("b:"):
                    _kf = _marker_kind(_f0)
                    _vt = kvotes.get(_kf) or {}
                    _par = max((k_ for k_ in _vt if k_ is not None), key=lambda k_: _vt[k_], default=None)
                    _btw = bl[prevrun[0][3] + 1:pos[id(_f0)]]
                    _capre = _rx238
                    _ps = prevrun[0][4]
                    if _par is not None and _vt[_par] >= 2 and _vt.get(None, 0) == 0 and _par in _ps and _kf != _par and len(_btw) <= 12 \
                            and not any(x["t"] == "box" and any(y.get("role") == "heading" and not _capre.match(y.get("text") or "") for y in x.get("kids", []) if y.get("t") == "p") for x in _btw) \
                            and any(x["t"] in ("box", "table") for x in _btw) \
                            and all(x["t"] != "p" or (not (x.get("text") or "").strip() and not x.get("list")) or (x.get("role") == "heading" and _capre.match(x.get("text") or "")) or NOTE_RE.match(x.get("text") or "") for x in _btw):
                        stack = list(_ps[:_ps.index(_par) + 1])
                        fire("s-r151Acap2", _f0.get("text", "")[:40], stack="".join(k_[2:] for k_ in stack))
            if hconv(None, "sumnest") and _FMT[0] in ("hwp", "hwpx") and len(lefts) <= 1 and forced is None and not stack:
                f0 = next((x for x in run if not x["list"].get("explicit") and not x["list"].get("note")), None)
                pb = bl[pos[id(f0)] - 1] if f0 is not None and pos.get(id(f0), 0) > 0 else None
                if pb is not None and pb["t"] == "box" and len(pb.get("kids") or []) == 1 and pb["kids"][0]["t"] == "p" and pb["kids"][0].get("role", "paragraph") == "paragraph" and pb["kids"][0].get("list") and                         _rx239.match(pb["kids"][0].get("text") or "") and not (pb["kids"][0].get("style") or {}).get("bold") and                         _marker_kind(f0) != "b:□":
                    stack = ["b:□"]
                    fire("s-sumnest", f0.get("text", "")[:40])
            if hconv(None, "runtoprank") and _FMT[0] in ("hwp", "hwpx") and len(lefts) <= 1 and forced is None and not stack:
                _rk = _doc_bullet_ranks(blocks)
                _its = [x for x in run if x.get("list") and not x["list"].get("explicit") and not x["list"].get("note")]
                if _its:
                    _k0 = _marker_kind(_its[0])
                    if _k0.startswith("b:") and _k0[2:] in _rk:
                        _hi = sorted({_marker_kind(x) for x in _its if _marker_kind(x).startswith("b:") and _marker_kind(x)[2:] in _rk and _rk[_marker_kind(x)[2:]] < _rk[_k0[2:]]}, key=lambda k_: _rk[k_[2:]])
                        _ps = prevrun[0][4] if prevrun[0] and len(prevrun[0]) > 4 else None
                        _hi = [k_ for k_ in _hi if k_ in ("b:□", "b:■", "b:◈", "b:ㅇ") and _ps and _ps[0] == k_ and not any(bl[j_].get("role") == "heading" and (BULLET_RE.match(bl[j_].get("text") or "") or [None, ""])[1] == k_[2:] for j_ in range(prevrun[0][3] + 1, pos.get(id(_its[0]), 0)))]
                        if _hi:
                            stack = list(_hi[:1])
                            fire("s-runtoprank", _its[0].get("text", "")[:40], top=_hi[0])
            if hconv(None, "rankseed") and _FMT[0] in ("hwp", "hwpx") and len(lefts) <= 1 and forced is None and not stack:
                _rk = _doc_bullet_ranks(blocks)
                _ks = []
                for x in run:
                    if x.get("list") and not x["list"].get("explicit") and not x["list"].get("note"):
                        k_ = _marker_kind(x)
                        if k_ not in _ks:
                            _ks.append(k_)
                if len(_ks) >= 2 and all(k_.startswith("b:") and k_[2:] in _rk for k_ in _ks):
                    _so = sorted(_ks, key=lambda k_: _rk[k_[2:]])
                    if _so != _ks and _so[0] != _ks[0]:
                        stack = list(_so)
                        fire("s-rankseed", run[0].get("text", "")[:40], order="".join(k_[2:] for k_ in _so))
            for b in run:
                if b.get("list", {}).get("explicit"):
                    continue
                if b["list"].get("note"):
                    b["list"]["level"] = min(last_lv + 1, 5)
                    if b["list"].get("para"):
                        del b["list"]
                    continue
                if _npx and b.get("_nestpar") and id(b["_nestpar"][0]) in _lvdone:
                    lv = _lvdone[id(b["_nestpar"][0])] + b["_nestpar"][1]
                    fire("s-nestpar", b.get("text", "")[:40])
                elif forced is not None:
                    lv = forced
                elif len(lefts) > 1:
                    _lf = (b.get("pinfo") or {}).get("left", 0)
                    lv = lefts.index(_lmap[_lf] if _lmap else _lf) if (_lmap or _lf in lefts) else sum(1 for _v in lefts if _v < _lf)
                else:
                    k = _marker_kind(b)
                    _first = b is run[0]
                    if k in stack:
                        lv = stack.index(k)
                        del stack[lv + 1:]
                    else:
                        stack.append(k)
                        lv = len(stack) - 1
                    if not _first:
                        _d = kvotes.setdefault(k, {})
                        _pk = stack[lv - 1] if lv > 0 else None
                        _d[_pk] = _d.get(_pk, 0) + 1
                b["list"]["level"] = min(lv, 5)
                _lvdone[id(b)] = lv
                last_lv = min(lv, 5)
            if hconv(None, "lstkidflat") and (_FMT[0] == "docx" or (_FMT[0] == "doc" and hconv(None, "dlkidflat"))):
                _its = [x for x in run if x.get("list") is not None]
                _ix = 0
                while _ix < len(_its):
                    x0 = _its[_ix]
                    l0 = x0["list"]
                    if l0.get("explicit") or l0.get("note") or l0.get("level", 0) < 1 or _ix == 0 or _its[_ix - 1]["list"].get("level", 0) != l0["level"] - 1 or not _its[_ix - 1]["list"].get("explicit"):
                        _ix += 1
                        continue
                    k0 = _marker_kind(x0)
                    _jx = _ix + 1
                    _g = []
                    while _jx < len(_its):
                        y = _its[_jx]
                        ly = y["list"]
                        if ly.get("explicit") or ly.get("note") or _marker_kind(y) != k0 or ly.get("level", 0) >= l0["level"] or \
                                (y.get("pinfo") or {}).get("left", 0) >= (x0.get("pinfo") or {}).get("left", 0):
                            break
                        _g.append(y)
                        _jx += 1
                    for y in _g:
                        fire("s-lstkidflat", y.get("text", "")[:40], frm=y["list"].get("level", 0), to=l0["level"])
                        y["list"]["level"] = l0["level"]
                    _ix = max(_jx, _ix + 1)
            _li = next((x for x in reversed(run) if "list" in x and not x["list"].get("explicit") and not x["list"].get("note") and id(x) in pos), None)
            prevrun[0] = ((_li.get("pinfo") or {}).get("left", 0), _marker_kind(_li), _li["list"]["level"], pos[id(_li)], list(stack) if (len(lefts) <= 1 and forced is None) else None, _li.get("page"), _li.get("text", "")) if _li is not None else None
            run.clear()

        chains, cur, nxt, last = [], [], 1, -99
        for ix, b in enumerate(bl):
            if b["t"] == "p" and b.get("role", "paragraph") == "paragraph" and not b.get("list") and not (b.get("_tocl") and _r7("tocstyle")):
                m = BARENUM_RE.match(b.get("text", ""))
                if not m:
                    continue
                if b.get("in_diagram") and hconv(None, "numseqdgm"):
                    continue
                n = int(m.group(1))
                if cur and n == nxt and ix - last <= 4:
                    cur.append(b)
                    nxt, last = nxt + 1, ix
                elif n == 1:
                    chains.append(cur)
                    cur, nxt, last = [b], 2, ix
        chains.append(cur)
        if hconv(None, "numseq"):
            for ch in chains:
                if hconv(None, "numseqlong") and len(ch) >= 3:
                    ls = sorted(len(b.get("text", "")) for b in ch)
                    nsent = sum(1 for b in ch if _rx240.search(b.get("text", "")))
                    if ls[len(ls) // 2] > 100 and nsent * 2 >= len(ch):
                        fire("s-numseqlong", ch[0].get("text", ""))
                        continue
                if len(ch) >= 3 and sum(1 for b in ch if _rx241.match(b.get("text", ""))) * 2 < len(ch):
                    for b in ch:
                        b["list"] = {"level": 0, "ordered": False, "marker": "n", "strip": False}
                        fire("s-numseq", b["text"], marker="n")

        arab_ids = set()
        if hconv(None, "arabenum"):
            arx = _rx242
            idx = [k for k, x in enumerate(bl) if x["t"] == "p" and x.get("role", "paragraph") == "paragraph" and not x.get("list")
                   and arx.match(x.get("text", ""))]
            for u, k in enumerate(idx):
                if (u and k - idx[u - 1] <= 2) or (u + 1 < len(idx) and idx[u + 1] - k <= 2):
                    arab_ids.add(id(bl[k]))
        drop = set()
        for b in bl:
            if b.get("flatnote") and run and (hconv(None, "pptxnestnote") or hconv(None, "pptnestnote")):
                continue
            if b.get("plain_line"):
                close()
                continue
            if b["t"] == "p" and b.get("role", "paragraph") == "paragraph":
                txt = b.get("text", "")
                if run and not b.get("list") and hconv(None, "listcont") and _rx243.match(txt) and \
                        _FMT[0] not in ("pptx", "ppt", "odp") and not _rx244.match(txt) and \
                        not run[-1].get("list", {}).get("note") and not BULLET_RE.match(txt) and not ENUM_RE.match(txt) and \
                        not (_FMT[0] in ("docx", "doc", "odt", "rtf") and run[-1].get("list", {}).get("explicit") and not b.get("pinfo", {}).get("left")):
                    # a word processor's own list: a paragraph back at the margin is body text, not the rest of the item
                    prev = run[-1]
                    pt = prev.get("text", "").rstrip()
                    if pt and len(pt) > 12 and _rx245.search(pt) and not prev.get("links") and not b.get("links"):
                        prev["text"] = pt + " " + txt.strip()
                        drop.add(id(b))
                        fire("s-listcont", txt[:40])
                        continue
                if not b.get("list") and hconv(None, "puarule") and \
                        _rx246.fullmatch(txt):
                    b["role"] = "comment"
                    fire("s-puarule", txt[:8])
                    close()
                    continue
                if b.get("list") and hconv(None, "dashsublist") and not b.get("_dashitem") and _FMT[0] in ("hwp", "hwpx") and not b["list"].get("ordered") \
                        and not b["list"].get("note") and (b["list"].get("marker") or "")[:1] in ("-", "\u2013", "\u2014") \
                        and DASHSUB_RE.match(txt.replace("\n", " ")):
                    del b["list"]
                    b["dashsub"] = True
                    b["text"] = txt.replace("\n", " ")
                    fire("s-dashsublist", txt)
                if not b.get("list") and NOTE_RE.match(txt):
                    fire("s-note", txt)
                    nn = run and hconv(None, "notenest") and _FMT[0] in ("hwp", "hwpx") and STARNOTE_RE.match(txt) and \
                        _note_after_item(bl, b)
                    pn = not nn and hconv(None, "notenest") and _FMT[0] in ("hwp", "hwpx") and _note_after_item(bl, b, nest=True)
                    if (nn or (run and hconv(None, "notelist") and _note_between(bl, b) and not pn)) and not b.get("flatnote"):
                        b["list"] = {"level": 0, "ordered": False, "marker": "*", "strip": False, "note": True}
                        if hconv(None, "notelist_hwp") and _FMT[0] == "hwp" and not nn:
                            b["list"]["para"] = True
                        if nn:
                            b["list"]["nest"] = True
                            fire("s-notenest", txt[:40])
                        run.append(b)
                        continue
                elif not b.get("list") and hconv(None, "dashsub") and not b.get("_dashitem") and DASHSUB_RE.match(txt):
                    b["dashsub"] = True
                    fire("s-dashsub", txt)
                elif not b.get("list") and not b.get("mail_nolist") and not (b.get("dashsub") and hconv(None, "dashsublist")):
                    m = BULLET_RE.match(txt)
                    if m and m.group(1) in ("\u2013", "\u2014") and _FMT[0] == "epub" and hconv(None, "epubdash") and not _dash_ok(bl, b):
                        m = None
                    if m and _FMT[0] in SLIDE_FMTS and hconv(None, "slidedash") and not _slide_marker_ok(bl, b, txt, m):
                        m = None
                    if m and m.group(1) == "+" and _r7("plusnum") and re.match(r"\s*\+\d", txt):
                        m = None
                    if not m and hconv(None, "glyphbu") and _FMT[0] in ("hwp", "hwpx"):
                        m = GLYPHBU_RE.match(txt)
                        if not m and run and hconv(None, "arrowbu"):
                            m = re.match(r"^\s*([\u2192\u261e%s])\s*" % ("\u21b3" if hconv(None, "hookbu") else ""), txt)
                            if m:
                                fire("s-arrowbu", txt[:40])
                        if m and txt.count(m.group(1)) >= 2:
                            m = None
                    e = ENUM_RE.match(txt)
                    if not m and not e and id(b) in arab_ids:
                        b["list"] = {"level": 0, "ordered": False, "marker": "ar", "strip": False}
                        fire("s-arabenum", txt[:40])
                        run.append(b)
                        continue
                    if m and len(txt) > len(m.group(0)):
                        b["list"] = {"level": 0, "ordered": False, "marker": m.group(1), "strip": False}
                        fire("s-list", txt, ordered=False, marker=m.group(1))
                    elif e and len(txt) > len(e.group(0)):
                        b["list"] = {"level": 0, "ordered": True, "marker": e.group(1)}
                        fire("s-list", txt, ordered=True, marker=e.group(1))
                if b.get("list"):
                    run.append(b)
                    continue
            close()
            if b["t"] == "box":
                walk(b["kids"])
            elif b["t"] == "table":
                for row in b["rows"]:
                    for c in row:
                        walk(c["kids"])
        close()
        if drop:
            bl[:] = [x for x in bl if id(x) not in drop]
        if (_FMT[0] == "docx" or (_FMT[0] == "doc" and hconv(None, "dltypparent"))) and hconv(None, "typparent"):
            _typparent(bl)
    walk(blocks)


def _captions(blocks):
    for i, b in enumerate(blocks):
        if b["t"] != "p" or b.get("role", "paragraph") not in ("paragraph",) or b.get("list"):
            continue
        if not CAPTION_RE.match(b.get("text", "")) or len(b["text"]) > 150:
            continue
        if b.get("_banner") and hconv(None, "tabpart"):
            continue
        nb = [blocks[j] for j in (i - 1, i + 1) if 0 <= j < len(blocks)]
        if any(x["t"] in ("table", "figure") for x in nb):
            b["role"] = "caption"
            fire("s-caption", b["text"])


_MARKW = _rx247


def _blocks_lists(bl):
    yield bl
    for b in bl:
        if b.get("t") == "box":
            yield from _blocks_lists(b.get("kids", []))


def resolve_markfn(blocks):
    pages = {}
    for bl in _blocks_lists(blocks):
        for b in bl:
            if b.get("t") == "p":
                pages.setdefault(b.get("page"), []).append(b)
    for pg, seq in pages.items():
        refs = {}
        for k, b in enumerate(seq):
            t = b.get("text") or ""
            if b.get("outline") or b.get("role", "paragraph") != "paragraph" or b.get("list"):
                continue
            for m in _MARKW.finditer(t):
                if t[:m.start()].strip():
                    refs.setdefault(m.group(1), []).append(k)
        used = set()
        for k, b in enumerate(seq):
            t = b.get("text") or ""
            m = re.match("\\s*" + _MARKW.pattern + "\\s*(\\S.*)$", t, re.S)
            if not m or b.get("outline") or b.get("role", "paragraph") != "paragraph":
                continue
            mk = m.group(1)
            ref = next((r for r in refs.get(mk, []) if r < k and (r, mk) not in used), None)
            if ref is None:
                continue
            used.add((ref, mk))
            b["text"] = "[^%s]: %s" % (mk, m.group(2).strip())
            b["role"] = "footnote"
            b.pop("list", None)
            b.pop("cols", None)
            fire("s-starfn", b["text"][:60])
        for r, mk in used:
            seq[r]["text"] = _MARKW.sub(lambda m: "[^%s]" % mk if m.group(1) == mk else m.group(0), seq[r]["text"] or "")
    if _may_have_char(blocks, "\ufff9"):
        _walk_strings(blocks, lambda x: _MARKW.sub(lambda m: m.group(1), x) if "\ufff9" in x else x)
    return blocks


SUP_A, SUP_B = "\ufff9", "\ufffb"
_SUP_RE = _rx248
def sup_wrap(s):
    core = s.strip()
    lead, trail = s[:len(s) - len(s.lstrip())], s[len(s.rstrip()):]
    suf = ")" if core.endswith(")") else ""
    return lead + SUP_A + core.rstrip(")") + ("\ufffa" + suf if suf else "") + SUP_B + trail


_USUP = "\u2070\u00b9\u00b2\u00b3\u2074\u2075\u2076\u2077\u2078\u2079"
_USUP_T = str.maketrans(_USUP, "0123456789")
_USUP_ANY = re.compile("[%s]" % _USUP).search
_NOTE_RE = re.compile(r"^\s*(?:\ufff9(?P<s>\d{1,3})(?:\ufffa[^\ufffb]*)?\ufffb\s*|(?P<u>[%s]{1,3})\s*|\((?P<p>\d{1,3})\)\s+|\[(?P<b>\d{1,3})\]\s+|(?P<r>\d{1,3})\)\s*|(?P<d>\d{1,3})\s+)(?P<rest>\S.*)$" % _USUP, re.S)
_UREF = re.compile(r"(?<=[^\s\d%s])([%s]{1,2})(?![%s\d])" % (_USUP, _USUP, _USUP))


_WS_ATOM = frozenset((int, float, bool, type(None)))


def _may_have_char(x, ch):
    if _NAT.engine is not None and "mhc" not in _NAT.OFF:
        _r = _NAT.engine.may_have_char(x, ch)
        if _r is not None:
            return _r
    import json as _json
    try:
        return ch in _json.dumps(x, ensure_ascii=False, default=repr)
    except Exception:  # noqa: BLE001
        return True


def _walk_strings(x, fn):
    if isinstance(x, dict):
        for k, v in x.items():
            vc = v.__class__
            if vc is str:
                x[k] = fn(v)
            elif vc in _WS_ATOM:
                continue
            elif isinstance(v, str):
                x[k] = fn(v)
            elif isinstance(v, (dict, list, tuple)):
                nv = _walk_strings(v, fn)
                if nv is not None:
                    x[k] = nv
    elif isinstance(x, list):
        for i, v in enumerate(x):
            vc = v.__class__
            if vc is str:
                x[i] = fn(v)
            elif vc in _WS_ATOM:
                continue
            elif isinstance(v, str):
                x[i] = fn(v)
            elif isinstance(v, (dict, list, tuple)):
                nv = _walk_strings(v, fn)
                if nv is not None:
                    x[i] = nv
    elif isinstance(x, tuple):
        return tuple(fn(v) if isinstance(v, str) else (_walk_strings(v, fn) or v) for v in x)
    return None


def _paras_in_order(blocks, in_tab=False):
    for b in blocks:
        if b.get("t") == "p":
            yield b, in_tab
        elif b.get("t") == "box":
            yield from _paras_in_order(b.get("kids", []), in_tab)
        elif b.get("t") == "table":
            for row in b.get("rows", []):
                for c in row:
                    yield from _paras_in_order(c.get("kids", []), True)


def _unit_sup(t, pos, g):
    return pos > 0 and t[pos - 1] in "mM" and g in "\u00b2\u00b3"


def _lift_table_notes(bl):
    out = []
    for b in bl:
        out.append(b)
        if b.get("t") == "box":
            b["kids"] = _lift_table_notes(b.get("kids", []))
            continue
        if b.get("t") != "table" or len(b.get("rows", [])) < 2:
            continue
        for row in b["rows"]:
            for c in row:
                c["kids"] = _lift_table_notes(c.get("kids", []))
        last = b["rows"][-1]
        if len(last) != 1:
            continue
        c = last[0]
        nc = b.get("ncols") or max((x["c"] + x.get("cs", 1) for row in b["rows"] for x in row), default=1)
        lr = c.get("r", len(b["rows"]) - 1)
        if c.get("cs", 1) < nc or not c.get("kids") or any(k.get("t") != "p" for k in c["kids"]) or \
                any(x.get("r", 0) + x.get("rs", 1) > lr for row in b["rows"][:-1] for x in row):
            continue
        refs = set()
        for row in b["rows"][:-1]:
            for x in row:
                for k, _ in _paras_in_order(x.get("kids", [])):
                    t = k.get("text") or ""
                    refs |= {int(m.group(1)) for m in _SUP_RE.finditer(t) if m.start() > 0 and not t[m.start() - 1].isspace()}
        hits = [k for k in c["kids"] if (lambda m: m and int(next(m.group(g) for g in "sprbd" if m.group(g))) in refs)(
            _NOTE_RE.match(k.get("text") or "") if not _NOTE_RE.match(k.get("text") or "") or
            not _NOTE_RE.match(k.get("text") or "").group("u") else None)]
        if not hits:
            continue
        b["rows"] = b["rows"][:-1]
        for k in c["kids"]:
            nk = dict(k)
            nk["_tabnote"] = True
            if b.get("page") is not None:
                nk.setdefault("page", b["page"])
            out.append(nk)
        fire("s-tabfn", (c["kids"][0].get("text") or "")[:60], notes=len(hits))
    return out


def resolve_pseudofn(blocks):
    plain = lambda s: _SUP_RE.sub(lambda m: m.group(1) + (m.group(2) or ""), s) if SUP_A in s else s
    if hconv(None, "tabfn"):
        blocks[:] = _lift_table_notes(blocks)
    seq = list(_paras_in_order(blocks))
    if not any(SUP_A in (b.get("text") or "") or _USUP_ANY(b.get("text") or "") for b, _ in seq):
        if _may_have_char(blocks, SUP_A):
            _walk_strings(blocks, plain)
        return blocks
    body_sz = body_style(blocks)[0]
    events = []
    for k, (b, _) in enumerate(seq):
        t = b.get("text") or ""
        for m in _SUP_RE.finditer(t):
            if m.start() > 0 and not t[m.start() - 1].isspace():
                events.append((k, int(m.group(1)), m.group(2) or ""))
        for m in _UREF.finditer(t):
            if not _unit_sup(t, m.start(), m.group(1)):
                events.append((k, int(m.group(1).translate(_USUP_T)), ""))
    refs = {}
    for k, n, suf in events:
        refs.setdefault(n, []).append((k, suf))
    cand = []
    used_refs = set()
    for k, (b, in_tab) in enumerate(seq):
        if in_tab or b.get("role", "paragraph") != "paragraph" or b.get("outline"):
            continue
        m = _NOTE_RE.match(b.get("text") or "")
        if not m:
            continue
        sup = m.group("s") or m.group("u")
        g = next(x for x in "spbrd" if m.group(x)) if not m.group("u") else "u"
        n = int(m.group(g).translate(_USUP_T)) if g == "u" else int(m.group(g))
        suf = ")" if g == "r" else ""
        ref = next((r for r in refs.get(n, []) if r[0] < k and (r[0], n) not in used_refs and
                    (sup or r[1] == suf)), None)
        if ref is None:
            continue
        sz = (b.get("style") or {}).get("size", body_sz)
        rsz = (seq[ref[0]][0].get("style") or {}).get("size", body_sz)
        if not sup and sz > rsz + 0.01:
            continue
        strong = bool(sup) or sz < body_sz - 0.25 or sz < rsz - 0.25 or bool(b.get("_tabnote"))
        if b.get("_tabnote") and sz > rsz + 0.01:
            continue
        used_refs.add((ref[0], n))
        cand.append((id(b), n, m.group("rest"), "s" if sup else g, strong))
    kinds = {c[3] for c in cand if c[4]}
    notes = {bid: (n, rest) for bid, n, rest, kind, strong in cand if strong or kind in kinds}
    used = {n for n, _ in notes.values()}
    for b, _ in seq:
        if id(b) in notes:
            n, rest = notes[id(b)]
            b["text"] = "[^%d]: %s" % (n, rest)
            b["role"] = "footnote"
            b.pop("list", None)
            b.pop("cols", None)
            fire("s-pseudofn", b["text"][:60])
    if used:
        def _r(m):
            return "[^%s]" % m.group(1) if int(m.group(1)) in used else m.group(1) + (m.group(2) or "")
        for b, _ in seq:
            if id(b) in notes:
                continue
            t = b.get("text") or ""
            t = _rx249.sub(_r, t)
            t = _UREF.sub(lambda m: ("[^%d]" % int(m.group(1).translate(_USUP_T)))
                          if int(m.group(1).translate(_USUP_T)) in used and not _unit_sup(t, m.start(), m.group(1))
                          else m.group(1), t)
            b["text"] = t
    if _may_have_char(blocks, SUP_A):
        _walk_strings(blocks, plain)
    return blocks

from . import rsinfer as _rsinfer
_rsinfer.install_structure(globals())
_rsinfer.install_structure_rx(globals())
_rsinfer.install_lists(globals())
