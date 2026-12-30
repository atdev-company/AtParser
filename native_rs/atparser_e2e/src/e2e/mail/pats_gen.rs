// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub const TS1: usize = 0;
pub const TS2: usize = 1;
pub const TS3: usize = 2;
pub const TS4: usize = 3;
pub const TS5: usize = 4;
pub const TS6: usize = 5;
pub const TS7: usize = 6;
pub const TS8: usize = 7;
pub const TS9: usize = 8;
pub const TS10: usize = 9;
pub const TS11: usize = 10;
pub const TS12: usize = 11;
pub const TS13: usize = 12;
pub const TS14: usize = 13;
pub const TS15: usize = 14;
pub const TS16: usize = 15;
pub const TS17: usize = 16;
pub const TS18: usize = 17;
pub const TS19: usize = 18;
pub const TS20: usize = 19;
pub const TS21: usize = 20;
pub const TS22: usize = 21;
pub const TS23: usize = 22;
pub const TS24: usize = 23;
pub const TS25: usize = 24;
pub const TS26: usize = 25;
pub const TS27: usize = 26;
pub const TS28: usize = 27;
pub const TS29: usize = 28;
pub const TS30: usize = 29;
pub const TS31: usize = 30;
pub const TS32: usize = 31;
pub const TS33: usize = 32;
pub const TS34: usize = 33;
pub const TS35: usize = 34;
pub const TS36: usize = 35;
pub const TS37: usize = 36;
pub const TS38: usize = 37;
pub const TS39: usize = 38;
pub const TS40: usize = 39;
pub const TS41: usize = 40;
pub const TS42: usize = 41;
pub const TS43: usize = 42;
pub const TS44: usize = 43;
pub const TS45: usize = 44;
pub const TS46: usize = 45;
pub const TS47: usize = 46;
pub const TS48: usize = 47;
pub const TS49: usize = 48;
pub const TS50: usize = 49;
pub const TS51: usize = 50;
pub const TS52: usize = 51;
pub const TS53: usize = 52;
pub const TS54: usize = 53;
pub const TS55: usize = 54;
pub const TS56: usize = 55;
pub const TS57: usize = 56;
pub const TS58: usize = 57;
pub const TS59: usize = 58;
pub const TS60: usize = 59;
pub const TS61: usize = 60;
pub const TS62: usize = 61;
pub const TS63: usize = 62;
pub const TS64: usize = 63;
pub const TS65: usize = 64;
pub const TS66: usize = 65;
pub const TS67: usize = 66;
pub const TS68: usize = 67;
pub const TS69: usize = 68;
pub const TS70: usize = 69;
pub const TS71: usize = 70;
pub const TS72: usize = 71;
pub const TS73: usize = 72;
pub const TS74: usize = 73;
pub const TS75: usize = 74;
pub const TS76: usize = 75;
pub const TS77: usize = 76;
pub const TS78: usize = 77;
pub const TS79: usize = 78;
pub const TS80: usize = 79;
pub const ML1: usize = 80;
pub const ML2: usize = 81;
pub const ML3: usize = 82;
pub const ML4: usize = 83;
pub const ML5: usize = 84;
pub const ML6: usize = 85;
pub const ML7: usize = 86;
pub const ML8: usize = 87;
pub const ML9: usize = 88;
pub const ML10: usize = 89;
pub const ML11: usize = 90;
pub const ML12: usize = 91;
pub const ML13: usize = 92;
pub const ML14: usize = 93;
pub const ML15: usize = 94;
pub const ML16: usize = 95;
pub const ML17: usize = 96;
pub const ML18: usize = 97;
pub const ML19: usize = 98;
pub const TX1: usize = 99;
pub const TX2: usize = 100;
pub const TX3: usize = 101;
pub const TX4: usize = 102;
pub const TX5: usize = 103;
pub const TX6: usize = 104;
pub const TX7: usize = 105;
pub const TX8: usize = 106;
pub const TX9: usize = 107;
pub const TX10: usize = 108;
pub const TX11: usize = 109;
pub const TX12: usize = 110;
pub const TX13: usize = 111;
pub const TX14: usize = 112;
pub const TX15: usize = 113;
pub const TX16: usize = 114;
pub const TX17: usize = 115;
pub const TX18: usize = 116;
pub const CV1: usize = 117;
pub const CV2: usize = 118;
pub const CV3: usize = 119;
pub const CV4: usize = 120;
pub const CV5: usize = 121;
pub const CV6: usize = 122;
pub const CV7: usize = 123;
pub const CV8: usize = 124;
pub const CV9: usize = 125;
pub const CV10: usize = 126;
pub const TSBUL: usize = 127;
pub const TSHW: usize = 128;
pub const TSHK: usize = 129;
pub const EM14: usize = 130;
pub const EM15: usize = 131;
pub const SMMASTER: usize = 132;
pub const SMASRC: usize = 133;
pub const SMAALT: usize = 134;
pub const SMADS: usize = 135;
pub const SM1: usize = 136;
pub const SM2: usize = 137;
pub const SM3: usize = 138;
pub const SM4: usize = 139;
pub const SM7: usize = 140;
pub const SM8: usize = 141;
pub const SM9: usize = 142;
pub const SM10: usize = 143;
pub static ALL: &[(&str, u32)] = &[
    ("^\\s*(?:([=\\-_~*#+.^])\\1{2,}|(?:[*\\-_=~#.+^]\\s+){2,}[*\\-_=~#.+^])\\s*$", 0),
    ("^\\s*\\+[-=+:]{2,}\\+\\s*$", 0),
    ("^[\\s=\\-_+|:]+$", 0),
    ("^ {0,3}#{1,6}\\s+\\S", 0),
    ("^( +)o {2,}(\\S.*)$", 0),
    ("^(\\s*)(\\[[ xX\u{2713}\u{2714}]\\])\\s+(\\S.*)$", 0),
    ("^(\\s*)(\\d{1,3}[.)])\\s+(\\S.*)$", 0),
    ("^(\\s*)(\\(\\d{1,3}\\))\\s+(\\S.*)$", 0),
    ("^(\\s*)([\u{2460}-\u{2473}\u{3251}-\u{325f}])\\s*(\\S.*)$", 0),
    ("^(\\s*)([\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}][.)])\\s+(\\S.*)$", 0),
    ("^(\\s*)(\\([\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}]\\))\\s+(\\S.*)$", 0),
    ("^(\\s*)([a-z][.)])\\s+(\\S.*)$", 0),
    ("^(\\s*)((?:ix|iv|v?i{1,3}|x)[.)])\\s+(\\S.*)$", 0),
    ("^(\\s*)([A-Z][.)])\\s+(\\S.*)$", 0),
    ("([.!?;,:\u{3002}]|[\u{b2e4}\u{c694}\u{d568}\u{c74c}\u{c784}]\\.?|[\u{b2e4}\u{c694}]\\s*\\)?\\.?)$", 0),
    ("(\u{b2e4}|\u{c694}|\u{c8e0}|\u{b2c8}\u{b2e4}|\u{c74c}|\u{d568}|\u{c784})\\.?$", 0),
    ("^\\s*\\|?\\s*:?-{2,}:?\\s*(\\|\\s*:?-{2,}:?\\s*)+\\|?\\s*$", 0),
    ("^\\s*[-*] \\[[^\\]]+\\]\\([^)]+\\)", 0),
    ("^\\s*[-*+]\\s*[-*+]{2,}\\s*$", 0),
    ("^\\d{1,3}[.)]$", 0),
    ("^\\s*\\d{1,3}\\.\\s+\\d", 0),
    ("^[A-Z0-9][A-Z0-9 ,:;&'\u{2019}\\-/()\\\".!?]*$", 0),
    ("\\S {4,}\\S", 0),
    ("^[A-Z]{1,4}$", 0),
    ("^(\\d{1,3}(?:\\.\\d{1,3})+)\\.?\\s+(\\S.*)$", 0),
    ("[^\\W\\d_]", 0),
    ("^(\\d{1,3})\\.\\s+(\\S.*)$", 0),
    ("^(\\d{1,3})\\)\\s+(\\S.*)$", 0),
    ("^[\u{2160}\u{2161}\u{2162}\u{2163}\u{2164}\u{2165}\u{2166}\u{2167}\u{2168}\u{2169}\u{216a}\u{216b}]\\s*[.\u{ff0e}]?\\s*\\S", 0),
    ("^(?:XII|XI|X|IX|VIII|VII|VI|IV|V|III|II|I)\\.\\s+\\S", 0),
    ("^\u{c81c}\\s*\\d+\\s*(\u{c7a5}|\u{c808}|\u{d3b8}|\u{ad00}|\u{c870}|\u{d56d})", 0),
    ("^[\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}]\\.\\s+\\S", 0),
    ("^\\([\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}]\\)\\s+\\S", 0),
    ("^\\(\\d{1,3}\\)\\s+\\S", 0),
    ("^[\u{2460}-\u{246e}]\\s*\\S", 0),
    ("^[A-Z]\\.\\s+\\S", 0),
    ("^([\u{25a0}\u{25c6}\u{25b6}\u{25cf}\u{25c8}\u{25b7}\u{25c9}\u{25a3}\u{261e}\u{2605}\u{203b}\u{a7}])\\s*\\S", 0),
    ("^\\[\\s*[^\\[\\]:]{1,60}\\s*\\]$", 0),
    ("^\\[(\\d+|(?i:illustration|footnote|blank page|image|sidenote)\\b.*)\\]$", 0),
    ("^\u{3010}.{1,60}\u{3011}$", 0),
    ("^<[^<>/=?!A-Za-z][^<>=]{0,69}>$", 0),
    ("^\\s*[\u{250c}\u{250f}\u{2554}\u{2552}\u{2553}\u{256d}][\u{2500}\u{2501}\u{2550}\u{252c}\u{2533}\u{2564}\u{2566}\u{2565}\u{252f}\u{2530}\u{254c}\u{2504}\\s]*[\u{2510}\u{2513}\u{2557}\u{2555}\u{2556}\u{256e}]\\s*$", 0),
    ("\\S {2,}\\S", 0),
    ("[-=_]{2,}", 0),
    ("[-=_]\\s+[-=_]", 0),
    ("^[\\d.,%()\\-\\s]+$", 0),
    ("^[A-Z][A-Z0-9]  - ?", 0),
    ("\\d", 0),
    ("^[-+]?[\\d.,:/]*\\d[\\d.,:/%eE+-]*$", 0),
    ("^\\s*[-+]?\\d", 0),
    ("^(?:[^\\s:\u{ff1a}]{1,24}(?: [^\\s:\u{ff1a}]{1,16}){0,2}\\s*[:\u{ff1a}]\\s*\\S|[A-Z][A-Z0-9]  - ?\\S?)", 0),
    ("^(?:(From|To|Cc|Bcc|Date|Sent|Subject|Reply-To|Message-ID|Newsgroups|Organization|Sender|Received|Delivery-date|Envelope-to|Return-Path|In-Reply-To|References|Importance|Priority|Attachments?|X-[\\w-]+|Content-[\\w-]+|MIME-Version|Mime-Version|Importance)|(\u{bcf4}\u{b0b8}\\s?\u{c0ac}\u{b78c}|\u{bc1b}\u{b294}\\s?\u{c0ac}\u{b78c}|\u{cc38}\u{c870}|\u{c228}\u{c740}\\s?\u{cc38}\u{c870}|\u{b0a0}\u{c9dc}|\u{bcf4}\u{b0b8}\\s?\u{b0a0}\u{c9dc}|\u{bcf4}\u{b0b8}\\s?\u{c2dc}\u{ac04}|\u{c77c}\u{c2dc}|\u{c81c}\u{baa9}|\u{bc1c}\u{c2e0}|\u{c218}\u{c2e0}|\u{cca8}\u{bd80}\\s?\u{d30c}\u{c77c}|\u{bcf4}\u{b0b8}\u{c774}|\u{bc1b}\u{b294}\u{c774}))\\s*[:\u{ff1a}]\\s*(.*)$", 2),
    ("^\\s*\\S+\\s*[:\u{ff1a}]\\s*\\S", 0),
    ("^([^:\u{ff1a}]+[:\u{ff1a}])\\s+", 0),
    ("\\S {3,}\\S", 0),
    ("^\\*\\s+|\\s+\\*$", 0),
    ("^\\s*\\*{4,}\\s*$", 0),
    ("^\\s*\\*+\\s*$", 0),
    ("^\\s*\\*{5,}\\s*$", 0),
    ("^\\s*\\*\\s+.+\\s+\\*\\s*$", 0),
    ("^\\s*\\*\\s+|\\s+\\*\\s*$", 0),
    ("^\\s*>", 0),
    ("\\d{2,}", 0),
    ("^[A-Z]\\.\\s", 0),
    ("^(\\s*)(\\S+(?: \\S+){0,2}?)( {2,})(\\S)", 0),
    ("\\S( {2,})\\S", 0),
    ("^[^\\s:\u{ff1a}]{1,24}(?: [^\\s:\u{ff1a}]{1,16}){0,2}\\s*[:\u{ff1a}]\\s*\\S", 0),
    ("[ \\t]{2,}", 0),
    ("^(\u{c548}\u{b155}\u{d558}\u{c138}\u{c694}|\u{ac10}\u{c0ac}\u{d569}\u{b2c8}\u{b2e4}|\u{ace0}\u{b9d9}\u{c2b5}\u{b2c8}\u{b2e4}|\u{c218}\u{ace0}\u{d558}\u{c138}\u{c694}|Hi|Hello|Dear|Thanks|Thank you|Regards|Best|Sincerely|Cheers|Yours|Respectfully|Attachment|Attachments|\u{cca8}\u{bd80}|\u{c774}\u{c0c1}|\u{b05d})\\b", 2),
    ("[.,;:!?\u{3002}\u{2026})\\]\\\"\u{201d}\u{bb}\u{ab}'\u{2019}_*]\\s*$", 0),
    ("\\b(1[4-9]|20)\\d\\d\\b", 0),
    ("(?:[\u{b294}\u{c740}\u{c774}\u{ac00}\u{c744}\u{b97c}\u{c5d0}\u{c758}\u{c640}\u{acfc}\u{b85c}\u{b3c4}\u{ace0}\u{ba70}]|\u{c5d0}\u{c11c}|\u{c73c}\u{b85c}|\u{c5d0}\u{ac8c}|\u{d558}\u{c5ec}|\u{d558}\u{ace0}|\u{d558}\u{ba70}|\u{d558}\u{b294}|\u{c788}\u{b294}|\u{c704}\u{d55c}|\u{bc0f})$", 0),
    ("\\b(?:the|a|an|of|and|or|to|in|for|with|by|on|at|from|that|which|as|is|are|was|were|be)$", 2),
    ("https?://|@|\\d{4}[-./]\\d", 0),
    ("\\d{4}[-./]\\d", 0),
    ("^[^\\s:]{1,20}:\\s", 0),
    ("[:.]\\s*\\S", 0),
    ("^\\s*(>\\s?)+", 0),
    ("^<(\\?xml|!DOCTYPE|!--|[A-Za-z][\\w:.-]*[\\s>/])", 0),
    ("^[{\\[]\\s*[\\\"{\\[\\d\\]}]", 0),
    ("\\s+", 0),
    ("^\\s*([-*+\\u2022\\u00b7\\u2219\\u25e6\\u2023\\u25cb\\u25cf\\u25aa\\u2013\\u2014]|o(?=\\s)|(\\d{1,3}[.)]|\\(\\d{1,2}\\)|\\([a-zA-Z]\\)|[a-zA-Z][.)]|[\\u2460-\\u2473]|[\u{ac00}-\u{d558}][.)]))\\s+(?=\\S)", 0),
    ("^\\s*(?:[-=_*+~#\\u2013\\u2014]{2,}|[-*+\\u2013\\u2014](?=[^\\s\\-=_*+~#\\u2013\\u2014]))", 0),
    ("[{}();=<>\\[\\]]|->|::|//", 0),
    ("\\s*\\(?([A-Za-z])[.)]\\s", 0),
    ("https?:", 0),
    ("^(\\s*\\d{1,3}[.)][ \\t\\u00a0]+)\\d{1,3}[.)][ \\t\\u00a0]+(?=\\S)", 0),
    ("^\\s*(?:[\\u2022\\u00b7\\u25aa\\u25cf\\u25cb\\u25e6\\u2023\\u2013]|o(?=[ \\t\\u00a0])|-(?=[ \\t\\u00a0]))[ \\t\\u00a0]*(?=\\S)", 0),
    ("^(\\s*(?P<m>[A-Za-z]{1,4}[.)])[ \\t\\u00a0]+)(?P=m)[ \\t\\u00a0]+(?=\\S)", 0),
    ("\\n\\s*\\n", 0),
    ("\\s*(?:>\\s*)*\\(?([A-Za-z])[.)]\\s+\\S", 0),
    ("^(\\s*>)+", 0),
    ("\\s*\\(?[A-Za-z][.)]\\s", 0),
    ("[.!?:;]\\s*$", 0),
    ("<figure\\b[^<>]*\\bdata-src=\\\"cid:([^\\\"]+)\\\"", 2),
    ("(?!)", 0),
    ("(?:file)?name\\s*=\\s*\"?([^\";]+)", 2),
    ("\\s*\\r?\\n\\s*", 0),
    ("[^<>()\\\",;]+ \\(.+\\)", 0),
    ("^ {0,3}(```|~~~)", 0),
    (" {0,3}(=+|-{2,})[ \\t]*", 0),
    ("^\\s*([#>|*+\\-]|\\d+[.)]|<|```|~~~|\\{%|\\{\\{)", 0),
    ("^\\s*\\|?\\s*:?-{2,}:?\\s*(\\|\\s*:?-{2,}:?\\s*)*\\|?\\s*$", 0),
    ("(?<!\\\\)\\|", 0),
    ("\\d+", 0),
    ("\\s+", 0),
    ("(?ms)(^[ \\t]*(?:```|~~~).*?^[ \\t]*(?:```|~~~)[^\\n]*$)", 0),
    ("(?is)^<table\\b[^>]*>.*?</table>[ \\t]*$", 24),
    ("(?s)\\A(---|\\+\\+\\+)[ \\t]*\\r?\\n(.*?)\\r?\\n\\1[ \\t]*(?:\\r?\\n|\\Z)", 0),
    ("(?m)^[A-Za-z_][\\w-]*\\s*[:=]", 0),
    ("(?m)^title\\s*[:=]\\s*(.+?)\\s*$", 0),
    ("(?m)^#[ \\t]+\\S", 0),
    ("(?m)^\\S.*\\n=+[ \\t]*$", 0),
    ("(?<!\\\\)\\|$", 0),
    ("^ {0,3}(?:>[ ]?)+", 0),
    ("^[ >]*", 0),
    ("[-*+]\\s|\\d+[.)]\\s", 0),
    ("^([!-9;-~]+):[ \\t]*(.*)$", 0),
    ("^\\s*\\|?\\s*:?-{3,}:?\\s*(\\|\\s*:?-{3,}:?\\s*)*\\|?\\s*$", 0),
    ("^ {0,3}#{1,6}[ \\t]+\\S", 0),
    ("^\\s*(?:[-*+]|\\d{1,3}[.)])[ \\t]+\\S", 0),
    ("^\\s*(?:```|~~~)", 0),
    ("\\[[^\\]\\n]+\\]\\([^)\\s]+\\)", 0),
    ("(?:\\*\\*|__)[^\\s*_][^\\n]*?[^\\s*_](?:\\*\\*|__)|(?<![*\\w])\\*[^\\s*][^\\n*]*[^\\s*]\\*(?![*\\w])", 0),
    ("^\\s*\\|?\\s*:?-{3,}:?\\s*(?:\\|\\s*:?-{3,}:?\\s*)+\\|?\\s*$|^\\s*\\|\\s*:?-{3,}:?\\s*\\|?\\s*$", 0),
    ("^(?:={3,}|-{3,})\\s*$", 0),
    ("^ {0,3}>[ \\t]?\\S", 0),
    ("^(\\s*)([\\-\\*\u{2022}\u{25cb}\u{b7}\\+\u{25aa}\u{2013}\u{318d}\u{25a1}\u{25e6}\u{3147}\u{25c7}\u{2610}\u{25ab}\u{2023}\u{2219}\u{27a2}\u{27a4}\u{2192}\u{2611}\u{2612}\u{2714}\u{2713}])\\s+(\\S.*)$", 0),
    ("^(?:Chapter|CHAPTER|Article|ARTICLE|Section|SECTION|Part|PART|Appendix|APPENDIX|Book|BOOK|Step|STEP)", 0),
    ("^((?:Chapter|CHAPTER|Article|ARTICLE|Section|SECTION|Part|PART|Appendix|APPENDIX|Book|BOOK|Step|STEP))\\s+([\\dIVXLC]+|[A-Za-z]|One|Two|Three|Four|Five|Six|Seven|Eight|Nine|Ten)\\b", 0),
    ("\\n[ \\t]*\\n", 0),
    ("^ {1,3}(?=[\\u2460-\\u2473])", 0),
    ("(?P<cs>(?<!\\\\)(`+)(?!`)(?:[^\\n]|\\n(?![ \\t]*\\n)){1,300}?(?<!`)\\2(?!`))|(?P<fg><figure\\b(?P<fattr>[^<>]{0,2000})>(?P<finner>(?:(?!</figure>|<figure\\b).){0,3000})</figure>)|(?P<md>!\\[(?P<malt>(?:[^\\[\\]\\\\]|\\\\.|\\[[^\\]]{0,200}\\]){0,600})\\](?:\\(\\s*(?P<mdest><[^>\\n]*>|[^\\s()]*(?:\\([^\\s()]*\\)[^\\s()]*)*)(?:\\s+(?:\\\"[^\\\"]*\\\"|'[^']*'|\\([^)]*\\)))?\\s*\\)|\\[(?P<mref>[^\\]]*)\\]))|(?P<im><img\\b(?P<iattr>[^<>]{0,1500}?)/?>)", 18),
    ("\\bsrc\\s*=\\s*(?:\\\"([^\\\"]*)\\\"|'([^']*)'|([^\\s\\\"'>]+))", 2),
    ("\\balt\\s*=\\s*(?:\\\"([^\\\"]*)\\\"|'([^']*)'|([^\\s\\\"'>]+))", 2),
    ("\\bdata-src\\s*=\\s*(?:\\\"([^\\\"]*)\\\"|'([^']*)'|([^\\s\\\"'>]+))", 2),
    ("<figure\\b([^<>]{0,3000})>", 2),
    ("\\bdata-kind=\"([^\"]*)\"", 0),
    ("\\bdata-src=\"", 0),
    ("&(?:[A-Za-z][A-Za-z0-9]*|#\\d+|#[xX][0-9A-Fa-f]+);", 0),
    ("^(?: {0,3})(`{3,}|~{3,})", 0),
    ("\\s+", 0),
    ("<img\\b([^>]*?)/?>", 2),
    ("<[^>]+>", 0),
    (" {0,3}(#{1,6})(?:\\s|$)", 0),
    ("(?:table|figure|fig\\.|\\ud45c|\\uadf8\\ub9bc|\\u8868|\\u56f3|\\u56fe)\\s*\\d", 2),
    ("(?:[,&(\\u2013\\u2014-]|\\b(?:the|an?|of|and|or|to|in|for|with|by|on|at|from|that)|(?:\\uc758|\\ubc0f|\\uc640|\\uacfc|\\uc744|\\ub97c|\\uc704\\ud55c|\\ub300\\ud55c|\\uad00\\ud55c|\\ub530\\ub978))$|\\([^()]*$", 2),
    ("[\\s\\u2502|]*(?:[\\u251c\\u2514\\u2570][\\u2500\\u2574]+ ?|[|+]-{2,} ?|[`\\\\]-{2,} )[^\\s|+-]", 0),
    ("(?<!\\S)(?:\\+-{2,}\\+|[\\u250c\\u256d\\u2554]\\S*[\\u2510\\u256e\\u2557])[ \\t].*(?<=[ \\t])(?:\\+-{2,}\\+|[\\u250c\\u256d\\u2554]\\S*[\\u2510\\u256e\\u2557])(?!\\S)", 0),
    ("(?=.*[|\\u2502vV^\\u25bc\\u25b2\\u2193\\u2191/\\\\])[\\s|\\u2502vV^\\u25bc\\u25b2\\u2193\\u2191/\\\\+.'<>*\\u2500-]*$", 0),
    ("-{2,}>|<-{2,}|[\\u2500]>|[\\u25bc\\u25b2\\u25ba\\u25c4\\u2192\\u2190\\u2193\\u2191]", 0),
    ("[ \\t]*(`{3,})[ \\t]*([\\w+#.-]*)[ \\t]*$", 0),
    ("`[^`]+`|<?\\b(?:https?|ftp)://\\S+|\\bwww\\.\\S+|\\S+@\\S+\\.\\w+", 0),
    ("\\s*(?:#+|//+|--|;+|%+|/\\*+)\\s+\\S", 0),
    ("[;{}\\\\][ \\t\\n\\r\\f\\v]*$|^[ \\t\\n\\r\\f\\v]*(?:[A-Za-z0-9_.@~:/-]*[$%]|>>>|\\.\\.\\.|[A-Z]:\\\\[^<>|]*>)[ \\t\\n\\r\\f\\v]*[A-Za-z0-9_./~\"'\\[({-]|^[ \\t\\n\\r\\f\\v]*(?:[a-z]+[ \\t\\n\\r\\f\\v]+)?[A-Za-z0-9_.\\[\\]\"'$-]+[ \\t\\n\\r\\f\\v]*[-+*/|:.?]?=[ \\t\\n\\r\\f\\v]?[^ \\t\\n\\r\\f\\v=]|^[ \\t\\n\\r\\f\\v]*(?:[A-Za-z0-9_.\\[\\]\"']+[ \\t\\n\\r\\f\\v]*=[ \\t\\n\\r\\f\\v]*)?(?:[a-z]+[ \\t\\n\\r\\f\\v]+){0,2}[A-Za-z_][A-Za-z0-9_.:]*\\([^)]*(?:$|.*[)\\]},:;(\\[{\\\\][ \\t\\n\\r\\f\\v]*(?:\\#.*)?$)|^[ \\t\\n\\r\\f\\v]*</?[A-Za-z!?][^<>]*>|&&|\\|\\||=>[ \\t\\n\\r\\f\\v]*[{(\\[\"']|[A-Za-z0-9_]->[A-Za-z0-9_]|[A-Za-z0-9_]::[A-Za-z0-9_]", 0),
    ("[,\\\\]\\s*$|[({\\[][^)}\\]]*$", 0),
    ("[A-Za-z0-9_.\\\"'>][ \\t\\n\\r\\f\\v]+--?[A-Za-z][A-Za-z0-9_-]*|^[ \\t\\n\\r\\f\\v]*--[a-z][A-Za-z0-9_-]*|(?:^|[ \\t\\n\\r\\f\\v])(?:~|\\.{1,2})?/[A-Za-z_.][A-Za-z0-9_.-]*|^[ \\t\\n\\r\\f\\v]*[^ \\t\\n\\r\\f\\v]+(?:[ \\t\\n\\r\\f\\v][^ \\t\\n\\r\\f\\v]+)*[ \\t\\n\\r\\f\\v]<[a-z][A-Za-z0-9_ -]*>", 0),
    ("[A-Za-z0-9]_[A-Za-z0-9]|[A-Za-z_][A-Za-z0-9_]*\\((?!e?s\\)|[^\\x00-\\x7f])|[A-Za-z_][A-Za-z0-9_-]*\\.[A-Za-z_][A-Za-z0-9_]*\\.[A-Za-z0-9_]|[A-Za-z][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+/[A-Za-z0-9_]|[A-Za-z]/[0-9]|[A-Za-z0-9_]=[\\\"'A-Za-z0-9_$]|[ \\t\\n\\r\\f\\v][:=!<>]?==?[ \\t\\n\\r\\f\\v]|\\$[A-Za-z_{(]|</?[A-Za-z][^<>]*>|^[ \\t\\n\\r\\f\\v]*[\\[{\\\"'].*[\\]}),][ \\t\\n\\r\\f\\v]*$", 0),
    ("[ \\t\\n\\r\\f\\v]*[a-z][A-Za-z0-9_./=:+@-]*(?:[ \\t\\n\\r\\f\\v][A-Za-z0-9_./=:+@-]+){0,4}", 0),
    ("[\\\"'(\\[\\u00ab\\u201c\\u2018]*(?:[A-Z]?[a-z]+|[A-Z]+|(?:[^\\W\\d_a-zA-Z]|[A-Z](?=[^\\W\\d_a-zA-Z]))[^\\W\\d_]*)(?:['\\u2019-](?:[A-Z]?[a-z]+|[A-Z]+|(?:[^\\W\\d_a-zA-Z]|[A-Z](?=[^\\W\\d_a-zA-Z]))[^\\W\\d_]*))*[.,;:!?)\\]\\\"'\\u00bb\\u201d\\u2019\\u2026]*", 0),
    ("[\\u3040-\\u30ff\\u3400-\\u9fff]", 0),
    ("(?=.*[\\[\\](){}<>'\\\"])[^\\w\\s]+", 0),
    ("[\\[(]\\s*[xXvV*]?\\s*[\\])]", 0),
    ("(?<![\\d:])\\d{1,2}:\\d{2}(?::\\d{2})?(?![\\d:])", 0),
    ("\\s*-{5}(BEGIN|END) ([A-Z0-9][A-Z0-9 ]*)-{5}\\s*$", 0),
    ("^\\s*(={1,6}|\\*{2,}|~{2,}|-{3,})\\s+(\\S(?:.{0,78}\\S)?)\\s+\\1\\s*$", 0),
    ("\\d:\\d\\d", 0),
    ("\\(?(?:\\d{1,3}|[a-z]|[ivx]{2,5}|[\\uac00-\\ud558])\\)\\s|\\d{1,3}\\.\\s|[\\-\\*•○·\\+▪–ㆍ□◦ㅇ◇☐▫‣∙➢➤→☑☒✔✓]\\s", 0),
    ("[\\u2e80-\\u30ff\\u3400-\\u9fff\\uf900-\\ufaff\\uff01-\\uff60]", 0),
    ("[^\\W\\d_]", 0),
    ("^\\[(\\d+|(?i:illustration|footnote|blank page|image|sidenote)\\b.*)\\]$", 0),
    ("\\S {2,}\\S", 0),
    ("\\S( {2,})\\S", 0),
    ("^[^\\s:：]{1,24}(?: [^\\s:：]{1,16}){0,2}\\s*[:：]\\s*\\S", 0),
    ("(?:[는은이가을를에의와과로도고며]|에서|으로|에게|하여|하고|하며|하는|있는|위한|및)$", 0),
    ("\\b(?:the|a|an|of|and|or|to|in|for|with|by|on|at|from|that|which|as|is|are|was|were|be)$", 2),
    ("^[^\\s:]{1,20}:\\s", 0),
    ("^\\s*(?:([=\\-_~*#+.^])\\1{2,}|(?:[*\\-_=~#.+^]\\s+){2,}[*\\-_=~#.+^])\\s*$", 0),
    ("^\\s*\\+[-=+:]{2,}\\+\\s*$", 0),
    ("^\\s*[┌┏╔╒╓╭][─━═┬┳╤╦╥┯┰╌┄\\s]*[┐┓╗╕╖╮]\\s*$", 0),
    ("^ {0,3}#{1,6}\\s+\\S", 0),
    ("^(?=#{1,6}\\s)", 0),
    ("[^\\W\\d_]{2}", 0),
    ("\\[[^\\[\\]{}\\\"]*[^\\W\\d_][^\\[\\]{}\\\"]*\\][ \\t]*(?:\\n|$)", 0),
    ("[ \\t\\n\\r\\f\\v]*(?:- )?[A-Za-z0-9_.$/-]+:(?:[ \\t\\n\\r\\f\\v]+[^ \\t\\n\\r\\f\\v].*)?$|[ \\t\\n\\r\\f\\v]*- [^ \\t\\n\\r\\f\\v]|[ \\t\\n\\r\\f\\v]*#", 0),
    ("[ \\t\\n\\r\\f\\v]*(?:- )?[A-Za-z0-9_.-]+:[ \\t\\n\\r\\f\\v]*$", 0),
    ("\\s*\\*", 0),
    ("\\s{2,}(?:#|//|--|;)\\s.*$", 0),
    ("[^\\W\\d_]+", 0),
    ("\\d+", 0),
    ("^\\s*\\[[^\\[\\]]{1,40}\\](?=\\s*\\[)", 0),
    ("(?:\\[a\\]\\s*)?[\\[(<]?(?:$|0|a $|a 0 $|a,? a\\.? 0)", 0),
    ("\\S(?: {2,}|\\t+)\\S.*\\S(?: {2,}|\\t+)\\S|\\|", 0),
    ("\\s*(`{3,})", 0),
    ("\\s+#+$", 0),
    ("\\s*`{4,}\\s*", 0),
    ("[.,;:!?)](?:\\s|$)", 0),
    ("\\d", 0),
];
pub const X_HASHES: usize = 144;
pub const X_CAPTION: usize = 145;
pub const X_UNDONE: usize = 146;
pub const X_BRANCH: usize = 147;
pub const X_BOXES: usize = 148;
pub const X_LINKS: usize = 149;
pub const X_ARROW: usize = 150;
pub const X_FENCE_RE: usize = 151;
pub const X_NEUTRAL: usize = 152;
pub const X_COMMENT: usize = 153;
pub const X_STRONG: usize = 154;
pub const X_OPEN: usize = 155;
pub const X_OPTION: usize = 156;
pub const X_WEAK: usize = 157;
pub const X_COMMAND: usize = 158;
pub const X_PLAIN: usize = 159;
pub const X_LETTERS: usize = 160;
pub const X_SIGNS: usize = 161;
pub const X_BOX: usize = 162;
pub const X_CLOCK_AT: usize = 163;
pub const X_ARMOR: usize = 164;
pub const X_MARKED_RE: usize = 165;
pub const X_CLOCK: usize = 166;
pub const X_ENTRY: usize = 167;
pub const X_CJK_IN: usize = 168;
pub const X_RX26: usize = 169;
pub const X_RX39: usize = 170;
pub const X_RX43: usize = 171;
pub const X_RX66: usize = 172;
pub const X_RX67: usize = 173;
pub const X_RX72: usize = 174;
pub const X_RX73: usize = 175;
pub const X_RX76: usize = 176;
pub const X_RULE_RE: usize = 177;
pub const X_GRID_SEP_RE: usize = 178;
pub const X_BOX_TOP_RE: usize = 179;
pub const X_ATX_RE: usize = 180;
pub const X_HASHSTART: usize = 181;
pub const X_TWOLETTERS: usize = 182;
pub const X_BRTITLE: usize = 183;
pub const X_KVDATA: usize = 184;
pub const X_KVOPEN: usize = 185;
pub const X_STARCONT: usize = 186;
pub const X_TRAILCOMMENT: usize = 187;
pub const X_WORDRUN: usize = 188;
pub const X_DIGITRUN: usize = 189;
pub const X_STAMPNAME: usize = 190;
pub const X_STAMPHEAD: usize = 191;
pub const X_STAMPROW: usize = 192;
pub const X_TICKS: usize = 193;
pub const X_HASHTAIL: usize = 194;
pub const X_TICKRULE: usize = 195;
pub const X_STOPMARK: usize = 196;
pub const X_DIGIT: usize = 197;
