"""Detects the text encoding of a file."""
import codecs
import re
from math import log2

KO = (
    "이다는에의하을지가고기한로사서니은시인도리를자대스수있어아해정보제그나장일라전주으들상게과부요원만성트여구적국면소용공동습문것비마신우위경드회화개세모오관미내진할안되중무유생조선업입했학연와교영터계간거실분등치년데출행방재명야합운바발산통단러호당식음었작며프체금포없물저까예차타된말역더후매월강최설현"
    "려양품결건남않크감반법및때민본임료래각레파카디히노점력직추배르청천심표번속함글토약두능피람록목집처같버권종불좋난김외많복또달페른형알던코특항울네든편변준환태질증활근술격박평석초따확육판급티루책님험광브너참키메필열별올날온북런린께담립독련언테새투절송색겠았걸론살플워랑즈군검였블창향름받애택길텔잘승접축"
    "뉴커션못란될느류베족순취곳늘규림병친손객럼협령케백머황패씨채침츠희망누악완클존돌량총충찾센볼맞녀앞억먹얼막져움됩삼극큰팅램철견싶획효랜응답줄밀엔빠퍼갈범겨락혼홍잡눈벌쓰팀홈착됐익콜쟁렇숙논넷골링째휴허귀엄액맛템농폰탄럽폭십봉례득뷰밝첫율먼힘쪽탈찰콘떤죠벤졌넘긴측몰층릴샵슬핑혜암텐랍웨끝탁갖풍셔놀념쳐"
    "컴왕캐쿠릭혁뒤렌윤갑곡좀듯즐훈렸욕징염찬댓뿐죽짜널닌몸떻혹웹쇼델웃끼써흥균쉽돈읽꾸잠슈떠략셨앙폐덕높"
)
HAN = (
    "的一是人在有不了大中我上年以要和到生出用日能国行可多会自家他方作这个就成地来分下也为本新事公好都合理最時全前学时子心们工你得高定月法力者同所市发品小面业对之天而為性看部很入美加主手如會等度及外化提意文重情更于個其然通道這但目相想过因表展活來使利经感果金后起去次期保现物今名間体说知第國業特思動場後位安"
    "民信台当那明教开常进比社司正回实着代些建身动平己内程持式里政過三此開女解还受管已服學量只么或产制水与現关商與系們机立被客做各機少真於由点發技没件示世海何近言影對交元見基接将数场她色任供路先需务长取向格電十科网间至店考界二原每完求资西直企老北非球無从口料長放种院再并必打员設容流造电共經指样应推才食斯问"
    "设区進什研改收友整具投務始集把神空育資車體快注题包網山問房說又気告南您息著支无限還光型站校報消精越住選將治让车望計片计案實太候据點當两員像話万便引未深書城助內布报术關走增易讓效给超它題形首步產士種究施結境英且局記反配门总區强花四查白味周男切功私款除沒足源演参音良规清照京器存孩旅病置並联认结德府介速香"
    "段即算字项愛率運低認省记统创早根克专话約东拉吃港游五导費東質付该別酒别初素健應委模喜医象价希送户标命修往請变眼单费条值調落買跟実從处術达際強失達选找战领防列星致队例域確带普师樣办几版份质组决師百运念康景價專線际風免州广麼林購调传様议习头待策王連论济室视福排數升尔頭遊气准半門依材留画证享牌确玩见樂赛決"
    "级印組兩発状害备灣統风爱吧優股單书断融故怎巴米益乐氣視創角觉史青马充线死环笑底帶導備善团申呢登火官給予儿阿难售律対类权识朋裡互亚居况類卡华控另富续語营婚号土博微群議止节般较母承處党習观装请声古論関餐油環义班適优節規智變差製石試張否称构変责護验傳族约座夫透试按密章括季標難突熱屋園军江够村曾親拿降写尼票"
    "萬較晚历洲张警核转團彩令培該許裝拍划随图奇態争干响觀千總歌移辦众职含識哪却许黑若显聞參获护項航庭覺满极久略午終李血志吸六仅圖細革続判破罗均边短维甚夜欢板迎續态楽激停威语则義协準宣職采追係假销休遇险探療复皮举華势担驗父刻索則八答似肉紹簡背察障买預终预歡席离媒離木畫波仕聯級滿啊篇馬汽批訊營幸借評析某毛號"
    "趣轉播乎野范醫钱积热九況亿構养戶听述监仍館田套评領困亲痛朝远隊苦择兒載違副急幾哈協端连努邦简疑衣春廣典帮売據购戰细澳央願養證左眾経患农独招宝響興退适右织河番彼守慢菜症负課童永轻街温戲双迷維讲冷極応曲呼夏頂洗輕欧七額佳财严训危武疗邊读權講戏尽獲届属露税賽川附條換吗叫兴操救宿促卻岁派込飯積坚映妈哥亮授藝"
    "击检亞返测談円虽序穿避惠粉错缺負刚络围竟幕盟沙週秀銀坐占湖飲课舉雨伴兰訂紅靠倒熟挑堂艺臺援茶減皆诉纪稱染继银余勢愿舞宜概草层遠産貸島隨怕讀効藏巨寶搭既紧雄験跑謝擇肌森攻洋奖架顯审葉復须园箱飞红価牛云読毒爾床貨昨異銷抗溫睡聲劇卫犯督射罪幫压药距伊束雙牙句聽詳頁编測軍松宅夠执谈搜竞伤残折尚痞雖聚幅途阳歷"
    "础爸錢編延漫飛握屬录忘練盛錯狀黃責纳秘雷绝紀獨零访尤租额補俄禮逐訪絡固肯货寫勝層嗎掉吉討錄符尋爆散稳雪末採拥壓歲减烈媽恐蛋劃黄频農抱獎財県忙恩奥廠县姐韓佛亦朗谢托刷傷検署杯宗泰址估植査僅脑贸縣龙措夢闻累禁换绍説斷陸签催檢妹須耳翻舒顧魔妻亡唱雅苏软临濟弟喝醒船硬軟賣练圈順麻誰腦券麗毕戦樓剧冰薦刺龍震倍"
    "封弱欲陽暴絕兵納铁掌録羅奶涉楚徒池征浪详怪币楼伝顾聖酸钟疾裁擊潮単补役替攝馆摩遭緊混巧描块冬險液脱藥献滑鮮瑞阶静斗擁増迪骨販丁営悪码繼祝脸秋厚審谁糖冠岸暖甲慧抓筆歐岛谷载擔魚乘鐘陈蘭陳塔输階築幼玉乳梦繁唯証丰鼓割厂監寄緒広億悉绩峰籍敢尊卖膚召紙範織暗靈啦勇梅筑胜丽针虑貼挥综毎豪豐邀跳讨陆輸衛韩跨嚴収"
    "遍洛圍爭懂乾偏観抽讯値庆咖皇询驚湾転賞狗宁礼伯貴棒库顺振詢塞沉劳触抵甜鐵歩執敏臨殺訴複冲贵轮廳异剛键损競莫盡伙訓隔镇污袋鬆針鄉嘉嫌飾殊灵宇刘働怀默耐頻絲済违泛閱焦鏡鍵捷雲氏豆蒙庫黨診膠聊旗娱帝杀乡曼厅添呈津側娘册勤阅姆稿践損淡汉旦町秒窗契軽董兼辛浮械荷杂輪刑乱啡伦碼塑敬启凡盤桌綠竹惊鲜诺啟宮募珍泉脚"
    "満误衡姿頃旁搞拜励臉桃珠逃侵毫迫覚駅订沿炎辆坦偶菲覽忍扩汇尾鞋眠顿戴截覆迅跌狂脂拒渡刊寒肥祖頼柔丝胡仔丹瓦樹孕薄檔浴菌树癌仁隆恋遺笔伸渐杨圳链歳姓诚顔専荣释盖慣贷倫婦裏帰堅撮喔兄敗災踏欣旧嘴页睛败掛懷績摄慮乗逆覧饭井勒誤尺携陪純藍憶扣屏泡奈寻坡奏潜妇圣赤词纷詞雜艾魅洞仲婆輯僕览归弹冒甘麵拓刀髮恶君稅"
    "処橋払彻咨插磨阻晶盘幻簿壁偷鋼丈燈绿権掲忽捕湯旨顶勞誠燃胞穩唐胎耗伟悲晨幣贫薪萨扶徵聘坏赢瓶惜彈奋誕鬼炸乏慶鱼潔邮坛押虎勉胸縮陷腹横惑礎伍妙叶御沟卷靜腳郵佈挺榮敦阵漂氛搬圓弃贝釋遗屆饮贴隐耶腐储驾疫摘徐杰敵巡俱剩誌鎮舊净填寺蒂畢漸盒惯株觸弄俗図濃葡揮忠哲循黎贯龄吹烟腿缓帳汗阪涨拼怖堡冊墨赶疲鍋腰漏瞬"
    "埃熊藉儀仪衝扎猫莱哦贡虚勵険塊纸趋舍薬罚履顏润蓋恢晴欠雞択遵扬杜灯肩鲁祭暑鼻蜜餘怒羊燒宏谓桥犬蘇債碰债貓齐岡労囲孔蓝哭摸絶隻赚愈膜撞註涵淨沈貌驶紫帯枚氧梁歯筋陣滋紛尖宫漢閉貿仙躍瓜抑糕尿寧钢凝档宾榜酷妝団寸苗莉爷惡娜滴允拟忆奧隱総闭凌両账朱宽魂烤赞夕拔蔡抜辑缩沖呀稍脫棄齢纯頑浙岗緩泳削鳥孤盾辞肝壞饰"
    "佩陰戻荒誉抢泊卓贈径灾奉駐諾暂詩拖碎仰閒琴亂椅洪捐洁拆萄疼堆貝歴姻梯灰昌擴盈乃彰煤烦歸仿臭廚妳耀戒赵泥庄腾鎖泽邪鼠晓孙扮賓框幹镜鸡玻吴递麦荐爽呵煙吐擦慈旋郎璃废伏恒慎潤圾垃裂迹沃揭偿綜寬儲凯弗挂湿猛煮劉尝筹诊昔辣辺麥岩廉裕胃埋牧匯奔汁揚殖碳簽骗逼驻赌掃渠寝赫霸俺慰喊趕杭阴傾餅锋藤顆輔壇悠披寿肪燥吳陶"
    "継濕粒溪纽赖摆挖獻篮溝俊郭乌蓮宴炒绪劑聴齊粗擬矿坊绕塗戸霍嬉佐腸戀凭悔旺搶叔炼郑秦齡夺锁紋寓扱宋弊圆跡浦崎矛逛涼暫遅徴淘帕掘曜瞭桑柏宙飽芝託悟疆沢胖櫃繪趨偉謂朵乙恰鹿虛唔肤頓豬訳芬雑柯丸愉駕串償枪弁羽译牢誘涯慕緣堪娃讚澤潛缘鑑斤娛徹脆壽赴嘛滅雕磁豊鬥雇舗崩剂赔袖芳挙怨薩乔摇撃莊姑妥蔬墙昆苹併晰魯煩瘦"
    "扰眉忧淋谋爬糊烧诗暮敌欺倡嘅诸鉴撑妨辈爲穴衰闲撤廷遣箭擺舰猜崇脈緻卒迈柱祥呆勃赏颜碑奮諸棉倉秉倾酬楊玛莎騎馨碍逢肚浩剪暨鹽唇芸拠貢囉瀏擎紐妮攜驱妊壮灭輛棋昭琳郁跃蒸匹桶陌曝帽虫蓄狠焼稀盗廢雰嘗狼贏恨醬"
)
KANA = "のいしでてにとなたすがまるをはかっもうれりこーらくンきんあさだおよスけそトイどえルッせやめつわちクリアみラごタばプレシドフじろロメサジょコテグカねずマバムキブチビデパべィャほセニオエゃウュョネナげヘダポミびェケズペベむホワツざモピひぐハザボァソガぶぎノォぜゲギぞゴヤゆユづヒふぱぼゼヘヨヌぬぽゾぴヌ"
THAI = "านรกเอง่ม้ยวลดทสตะัีิบคปหแจใืพชไขโูุผ์ึถ็ซณศธภษญำฟๆฐฎฉฝฮฆฬฏฑฒฯ๋๊ฤฌ"
LATIN = "éäöüèàçñóíáåøæßãêúôâîùëïûõœìòðþýÉÖÄÜÀÇÅØÑÓÍÁÚ"
BAD = 25
BONUS = 30
SAMPLE = 10000
NOISE = 7.25
SENSE = 0.6
READINGS = {"cp949": ("ko", 0), "utf-8": ("any", 2), "cp1252": ("west", 3), "gb18030": ("zh", 6), "cp932": ("ja", 6), "big5hkscs": ("tw", 8), "euc_jp": ("ja", 9),
            "utf-16-le": ("any", 10), "utf-16-be": ("any", 12)}

_WORD = re.compile(rb"(?<![\x30-\x7f])[\x30-\x7f]*[\x80-\xff][\x30-\xff]*")
_LONE = re.compile("(?<=[A-Za-z])[\u3041-\u30fe\u3400-\u9fff\uac00-\ud7a3](?=[a-z])")
_HALF = re.compile("[\uff61-\uff9f]+")
_ASTRAY = re.compile("(?<![\u0e01-\u0e2e\u0e31\u0e34-\u0e3a\u0e47-\u0e4e])[\u0e31\u0e34-\u0e3a\u0e47-\u0e4e]|[\u0e40-\u0e44](?![\u0e01-\u0e2e])")
_GLUED = re.compile("[A-Za-z][\u0e01-\u0e4e]|[\u0e01-\u0e4e][A-Za-z]")
_PAIR = re.compile("(?<=[\u00a1-\u00ff\u0152-\u0192])[\u00a1-\u00ff\u0152-\u0192]|(?<=[a-z\u00df-\u00ff])[\u00c0-\u00de\u0160\u0178]")


def _rank(s, first, step, knee, steep):
    return {c: first + step * log2(i) if i <= knee else first + step * log2(knee) + steep * log2(i / knee) for i, c in reversed(list(enumerate(s, 1)))}


def _table(*parts):
    out = {}
    for chars, bits in parts:
        out.update(chars if isinstance(chars, dict) else dict.fromkeys(chars, bits))
    return out


_KO = _rank(KO, 5, .55, 100, 1.4)
_HAN = _rank(HAN, 6.2, .45, 200, 1.1)
_KANA = _rank(KANA, 4.5, .6, 60, 1.5)
_SIGN = "“”‘’…—－～○●□■◇◆△▲▽▼☆★◎※→←↑↓①②③④⑤⑥⑦⑧⑨⑩㎡℃％〔〕［］〈〉《》「」『』【】×±°"
_TABLE = {
    "ko": _table((_SIGN, 10), ("ㅇㆍ·“”‘’…※㈜「」\u3000", 8.5), ("―∼㎏㎜㎝㎞㎖ℓ㎥ㅋㅎㅠㅜ", 11), (_KO, 0)),
    "zh": _table((_SIGN, 10), ("！？；《》“”\u3000—…", 7.5), ("，。、：（）", 5.5), (_HAN, 0)),
    "ja": _table((_SIGN, 10), ("！？「」\u3000（）・～：", 7.5), ("、。", 5), (_HAN, 0), (_KANA, 0)),
    "west": _table(("’“”–—…‘€£°·«»©®™§½¼¾²³×±µ¿¡ºª•\xa0", 9.5), (_rank(LATIN, 7, .8, 40, 1), 0)),
}
_TABLE["tw"] = _TABLE["zh"]
_TABLE["th"] = _rank(THAI, 4, .45, 32, 1.2)
_OTHER = {"ko": 15, "zh": 14, "ja": 14, "tw": 14, "west": 13, "th": 13}


def _level(c):
    best = 0
    for enc, a, b in (("gb2312", 0xb0a1, 0xd7fa), ("euc_jp", 0xb0a1, 0xcfd3), ("big5", 0xa440, 0xc67e)):
        try:
            x = c.encode(enc)
        except UnicodeEncodeError:
            continue
        if len(x) == 2:
            if a <= x[0] << 8 | x[1] <= b:
                return 1
            best = 2
    return best


class _Bits(dict):
    def __init__(self, lang, free):
        super().__init__(_TABLE[lang])
        self.lang, self.free = lang, free

    def __missing__(self, c):
        n = self[c] = self.bits(c, self.lang)
        return n

    def bits(self, c, lang):
        if c < "\x80":
            return 4.5 if c.isalnum() else 5.5 if c >= " " and c != "\x7f" or c in "\t\n\r\f\x1a" else BAD
        if "\uac00" <= c <= "\ud7a3":
            return (15 if len(c.encode("euc-kr", "ignore")) == 2 else 22) if lang == "ko" else 28
        if "\u4e00" <= c <= "\u9fff":
            if lang == "ko":
                return 5 + _HAN.get(c, 15)
            return 28 if lang == "west" else {1: 15, 2: 18, 0: 21}[_level(c)]
        if c > "\u2fff" and c.isalpha() and not "\u3041" <= c <= "\u30fe" and not "\u3131" <= c <= "\u318e" and c < "\uff00":
            return 21
        if c == "\ufffd" or c < "\xa0":
            return BAD
        if "\uff61" <= c <= "\uff9f":
            return 8 if lang == "ja" else 20
        if "\ue000" <= c <= "\uf8ff" or c > "\uffff":
            return 22
        if self.free and c.isalpha() and lang == "west":
            return 8 if c > "\u036f" else 13
        return _OTHER[lang] + (0 if c.isalpha() or lang == "west" else 1)


_BITS = {(k, f): _Bits(k, f) for k in _TABLE for f in (False, True)}


def surprise(t, lang, free=False):
    if lang == "any":
        return min(surprise(t, k, True) for k in ("ko", "zh", "ja", "west"))
    s = sum(map(_BITS[lang, free].__getitem__, t))
    if lang == "west":
        return s + 5 * len(_PAIR.findall(t))
    if lang == "th":
        return s + 10 * len(_ASTRAY.findall(t)) + 20 * len(_GLUED.findall(t))
    return s + 10 * len(_LONE.findall(t)) + (10 * len(_HALF.findall(t)) if lang == "ja" else 0)


def _sample(data):
    parts = [data] if len(data) <= 1 << 18 else [data[i * (len(data) - 32768) // 7:][:32768] for i in range(8)]
    words = {}
    for p in parts:
        size = 0
        for m in _WORD.finditer(p):
            w = m.group()[:4000]
            if w not in words:
                words[w] = 1
                size += len(w)
                if size > SAMPLE // len(parts):
                    break
    return list(words)


def _cost(words, noise, lang):
    if lang == "any":
        return min(_cost(words, noise, (k, True)) for k in ("ko", "zh", "ja", "west"))
    lang = lang if isinstance(lang, tuple) else (lang, False)
    bits = [surprise(w, *lang) for w in words]
    return sum(map(min, bits, noise)), sum(n for b, n in zip(bits, noise) if b < n)


def _noise(b):
    return 14 + 6 * len(b) + (NOISE - 6) * len(b.translate(None, _ASCII))


_ASCII = bytes(range(1, 128))


def _language(enc):
    return READINGS.get(enc, ("th",))[0]


def guess(data, declared=None, wide=True):
    wide = wide and (b"\x00" in data[:65536] or len(data) <= 400)
    words = data[:8192].split(b"\n") if wide else _sample(data)
    noise = [_noise(w) for w in words]
    bits, sense = {}, {}
    for enc, (lang, prior) in READINGS.items():
        if not enc.startswith("utf-16"):
            bits[enc], sense[enc] = _cost(b"\n".join(words).decode(enc, "replace").split("\n"), noise, lang)
        elif wide:
            t = data[:8192].decode(enc, "replace").split("\n")
            bits[enc], sense[enc] = _cost(t, [14 + 2 * NOISE * len(w) for w in t], lang)
        else:
            continue
        bits[enc] += prior - (BONUS if enc == declared else 0)
    enc = min(bits, key=bits.get)
    if sense[enc] < .9 * sum(noise):
        t = _strict(b"\n".join(words), "cp874")
        cost, good = _cost(t.split("\n"), noise, "th") if t is not None else (0, 0)
        if good >= .9 * sum(noise) and cost + 12 < bits[enc]:
            return "cp874"
    other = max(v for k, v in sense.items() if k != enc) if enc == "utf-8" else sense["utf-8"]
    return enc if sense[enc] + other >= SENSE * sum(noise) else None


def _loose(e):
    b = e.object[e.start]
    return chr(b) if e.encoding in ("cp1252", "charmap") else "\u20ac" if b == 0x80 and e.encoding == "gb18030" else "\ufffd", e.start + 1


codecs.register_error("atparser-loose", _loose)


def _strict(b, enc):
    try:
        return b.decode(enc)
    except UnicodeDecodeError:
        return None


def _mend(data, enc):
    lines = data.splitlines(True)
    if enc == "utf-8":
        other = guess(b"".join(x for x in lines if _strict(x, enc) is None), "utf-8", False) or enc
    else:
        other = "utf-8" if any((enc == "cp1252" or _strict(x, enc) is None) and not x.isascii() and _strict(x, "utf-8") is not None for x in lines) else enc
    out = []
    for x in lines:
        a = _strict(x, enc)
        if other != enc and not x.isascii() and (a is None or enc != "utf-8"):
            b = _strict(x, other)
            if b is not None and (a is None and enc != "utf-8" or surprise(b, _language(other)) < surprise(a or x.decode(enc, "replace"), _language(enc))):
                a = b
        out.append(x.decode(enc, "atparser-loose") if a is None else a)
    return "".join(out)


def read(data, declared=None):
    s = data.rstrip(b"\x00\x1a")
    if b"\x1b$" in s[:65536]:
        for enc in ("iso2022_jp_ext", "iso2022_kr"):
            t = _strict(s, enc)
            if t is not None:
                return t, enc
    t = None if b"\x00" in s else _strict(s, "utf-8")
    if t is not None:
        return t, "utf-8"
    s = data[:len(s) + len(s) % 2] if b"\x00" in data else s
    enc = guess(s, declared)
    if enc is None:
        return None
    if enc.startswith("utf-16"):
        return s[:len(s) // 2 * 2].decode(enc, "replace").strip("\ufeff\x00"), enc
    t = None if enc == "cp1252" else _strict(s, enc)
    return (_mend(s, enc) if t is None else t).replace("\x00", ""), enc


_CONTROL = re.compile("[\x00-\x08\x0e-\x1f\x7f-\x84\x86-\x9f]")


def head(raw, cut=False):
    if cut:
        raw = raw[:max(raw.rfind(b"\n"), raw.rfind(b" "), raw.rfind(b",")) + 1] or raw
    got = read(raw)
    if got is None:
        return None
    n = len(_CONTROL.findall(got[0])) + (0 if got[1].startswith("utf-16") else raw.rstrip(b"\x00").count(0))
    return got[0] if n <= max(0.02 * len(got[0]), min(2, len(got[0]) // 10)) else None
