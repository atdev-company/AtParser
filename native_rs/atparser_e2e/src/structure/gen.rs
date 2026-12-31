#![allow(unused_mut, unused_variables, unused_parens, unused_assignments, unreachable_code, dead_code, unused_braces, non_snake_case, unused_labels, unused_imports, clippy::all)]
// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rt::*; use super::rtm::*; use super::rtx::*;  use crate::util::Bail; use std::rc::Rc; use std::cell::RefCell;
pub const G__rx1: usize = 0;
pub const G__rx2: usize = 1;
pub const G__rx3: usize = 2;
pub const G__rx4: usize = 3;
pub const G__rx5: usize = 4;
pub const G__rx6: usize = 5;
pub const G__rx7: usize = 6;
pub const G__rx8: usize = 7;
pub const G__rx9: usize = 8;
pub const G__rx10: usize = 9;
pub const G__rx11: usize = 10;
pub const G__rx12: usize = 11;
pub const G__rx13: usize = 12;
pub const G__rx14: usize = 13;
pub const G__rx15: usize = 14;
pub const G__rx16: usize = 15;
pub const G__rx17: usize = 16;
pub const G__rx18: usize = 17;
pub const G__rx19: usize = 18;
pub const G__rx20: usize = 19;
pub const G__rx21: usize = 20;
pub const G__rx22: usize = 21;
pub const G__rx23: usize = 22;
pub const G__rx24: usize = 23;
pub const G__rx25: usize = 24;
pub const G__rx26: usize = 25;
pub const G__rx27: usize = 26;
pub const G__rx28: usize = 27;
pub const G__rx29: usize = 28;
pub const G__rx30: usize = 29;
pub const G__rx31: usize = 30;
pub const G__rx32: usize = 31;
pub const G__rx33: usize = 32;
pub const G__rx34: usize = 33;
pub const G__rx35: usize = 34;
pub const G__rx36: usize = 35;
pub const G__rx37: usize = 36;
pub const G__rx38: usize = 37;
pub const G__rx39: usize = 38;
pub const G__rx40: usize = 39;
pub const G__rx41: usize = 40;
pub const G__rx42: usize = 41;
pub const G__rx43: usize = 42;
pub const G__rx44: usize = 43;
pub const G__rx45: usize = 44;
pub const G__rx46: usize = 45;
pub const G__rx47: usize = 46;
pub const G__rx48: usize = 47;
pub const G__rx49: usize = 48;
pub const G__rx50: usize = 49;
pub const G__rx51: usize = 50;
pub const G__rx52: usize = 51;
pub const G__rx53: usize = 52;
pub const G__rx54: usize = 53;
pub const G__rx55: usize = 54;
pub const G__rx56: usize = 55;
pub const G__rx57: usize = 56;
pub const G__rx58: usize = 57;
pub const G__rx59: usize = 58;
pub const G__rx60: usize = 59;
pub const G__rx61: usize = 60;
pub const G__rx62: usize = 61;
pub const G__rx63: usize = 62;
pub const G__rx64: usize = 63;
pub const G__rx65: usize = 64;
pub const G__rx66: usize = 65;
pub const G__rx67: usize = 66;
pub const G__rx68: usize = 67;
pub const G__rx69: usize = 68;
pub const G__rx70: usize = 69;
pub const G__rx71: usize = 70;
pub const G__rx72: usize = 71;
pub const G__rx73: usize = 72;
pub const G__rx74: usize = 73;
pub const G__rx75: usize = 74;
pub const G__rx76: usize = 75;
pub const G__rx77: usize = 76;
pub const G__rx78: usize = 77;
pub const G__rx79: usize = 78;
pub const G__rx80: usize = 79;
pub const G__rx81: usize = 80;
pub const G__rx82: usize = 81;
pub const G__rx83: usize = 82;
pub const G__rx84: usize = 83;
pub const G__rx85: usize = 84;
pub const G__rx86: usize = 85;
pub const G__rx87: usize = 86;
pub const G__rx88: usize = 87;
pub const G__rx89: usize = 88;
pub const G__rx90: usize = 89;
pub const G__rx91: usize = 90;
pub const G__rx92: usize = 91;
pub const G__rx93: usize = 92;
pub const G__rx94: usize = 93;
pub const G__rx95: usize = 94;
pub const G__rx96: usize = 95;
pub const G__rx97: usize = 96;
pub const G__rx98: usize = 97;
pub const G__rx99: usize = 98;
pub const G__rx100: usize = 99;
pub const G__rx101: usize = 100;
pub const G__rx102: usize = 101;
pub const G__rx103: usize = 102;
pub const G__rx104: usize = 103;
pub const G__rx105: usize = 104;
pub const G__rx106: usize = 105;
pub const G__rx107: usize = 106;
pub const G__rx108: usize = 107;
pub const G__rx109: usize = 108;
pub const G__rx110: usize = 109;
pub const G__rx111: usize = 110;
pub const G__rx112: usize = 111;
pub const G__rx113: usize = 112;
pub const G__rx114: usize = 113;
pub const G__rx115: usize = 114;
pub const G__rx116: usize = 115;
pub const G__rx117: usize = 116;
pub const G__rx118: usize = 117;
pub const G__rx119: usize = 118;
pub const G__rx120: usize = 119;
pub const G__rx121: usize = 120;
pub const G__rx122: usize = 121;
pub const G__rx123: usize = 122;
pub const G__rx124: usize = 123;
pub const G__rx125: usize = 124;
pub const G__rx126: usize = 125;
pub const G__rx127: usize = 126;
pub const G__rx128: usize = 127;
pub const G__rx129: usize = 128;
pub const G__rx130: usize = 129;
pub const G__rx131: usize = 130;
pub const G__rx132: usize = 131;
pub const G__rx133: usize = 132;
pub const G__rx134: usize = 133;
pub const G__rx135: usize = 134;
pub const G__rx136: usize = 135;
pub const G__rx137: usize = 136;
pub const G__rx138: usize = 137;
pub const G__rx139: usize = 138;
pub const G__rx140: usize = 139;
pub const G__rx141: usize = 140;
pub const G__rx142: usize = 141;
pub const G__rx143: usize = 142;
pub const G__rx144: usize = 143;
pub const G__rx145: usize = 144;
pub const G__rx146: usize = 145;
pub const G__rx147: usize = 146;
pub const G__rx148: usize = 147;
pub const G__rx149: usize = 148;
pub const G__rx150: usize = 149;
pub const G__rx151: usize = 150;
pub const G__rx152: usize = 151;
pub const G__rx153: usize = 152;
pub const G__rx154: usize = 153;
pub const G__rx155: usize = 154;
pub const G__rx156: usize = 155;
pub const G__rx157: usize = 156;
pub const G__rx158: usize = 157;
pub const G__rx159: usize = 158;
pub const G__rx160: usize = 159;
pub const G__rx161: usize = 160;
pub const G__rx162: usize = 161;
pub const G__rx163: usize = 162;
pub const G__rx164: usize = 163;
pub const G__rx165: usize = 164;
pub const G__rx166: usize = 165;
pub const G__rx167: usize = 166;
pub const G__rx168: usize = 167;
pub const G__rx169: usize = 168;
pub const G__rx170: usize = 169;
pub const G__rx171: usize = 170;
pub const G__rx172: usize = 171;
pub const G__rx173: usize = 172;
pub const G__rx174: usize = 173;
pub const G__rx175: usize = 174;
pub const G__rx176: usize = 175;
pub const G__rx177: usize = 176;
pub const G__rx178: usize = 177;
pub const G__rx179: usize = 178;
pub const G__rx180: usize = 179;
pub const G__rx181: usize = 180;
pub const G__rx182: usize = 181;
pub const G__rx183: usize = 182;
pub const G__rx184: usize = 183;
pub const G__rx185: usize = 184;
pub const G__rx186: usize = 185;
pub const G__rx187: usize = 186;
pub const G__rx188: usize = 187;
pub const G__rx189: usize = 188;
pub const G__rx190: usize = 189;
pub const G__rx191: usize = 190;
pub const G__rx192: usize = 191;
pub const G__rx193: usize = 192;
pub const G__rx194: usize = 193;
pub const G__rx195: usize = 194;
pub const G__rx196: usize = 195;
pub const G__rx197: usize = 196;
pub const G__rx198: usize = 197;
pub const G__rx199: usize = 198;
pub const G__rx200: usize = 199;
pub const G__rx201: usize = 200;
pub const G__rx202: usize = 201;
pub const G__rx203: usize = 202;
pub const G__rx204: usize = 203;
pub const G__rx205: usize = 204;
pub const G__rx206: usize = 205;
pub const G__rx207: usize = 206;
pub const G__rx208: usize = 207;
pub const G__rx209: usize = 208;
pub const G__rx210: usize = 209;
pub const G__rx211: usize = 210;
pub const G__rx212: usize = 211;
pub const G__rx213: usize = 212;
pub const G__rx214: usize = 213;
pub const G__rx215: usize = 214;
pub const G__rx216: usize = 215;
pub const G__rx217: usize = 216;
pub const G__rx218: usize = 217;
pub const G__rx219: usize = 218;
pub const G__rx220: usize = 219;
pub const G__rx221: usize = 220;
pub const G__rx222: usize = 221;
pub const G__rx223: usize = 222;
pub const G__rx224: usize = 223;
pub const G__rx225: usize = 224;
pub const G__rx226: usize = 225;
pub const G__rx227: usize = 226;
pub const G__rx228: usize = 227;
pub const G__rx229: usize = 228;
pub const G__rx230: usize = 229;
pub const G__rx231: usize = 230;
pub const G__rx232: usize = 231;
pub const G__rx233: usize = 232;
pub const G__rx234: usize = 233;
pub const G__rx235: usize = 234;
pub const G__rx236: usize = 235;
pub const G__rx237: usize = 236;
pub const G__rx238: usize = 237;
pub const G__rx239: usize = 238;
pub const G__rx240: usize = 239;
pub const G__rx241: usize = 240;
pub const G__rx242: usize = 241;
pub const G__rx243: usize = 242;
pub const G__rx244: usize = 243;
pub const G__rx245: usize = 244;
pub const G__rx246: usize = 245;
pub const G__rx247: usize = 246;
pub const G__rx248: usize = 247;
pub const G__rx249: usize = 248;
pub const G_SENT_END: usize = 249;
pub const G_NOMINAL_END: usize = 250;
pub const G_NOMINAL_STMT: usize = 251;
pub const G_ANGLE_T_RE: usize = 252;
pub const G_BRACKET_RE: usize = 253;
pub const G_NUM_PATTERNS: usize = 254;
pub const G_BULLET_RE: usize = 255;
pub const G_GLYPHBU: usize = 256;
pub const G_GLYPHBU_RE: usize = 257;
pub const G_ENUM_RE: usize = 258;
pub const G_HWP_AMEND_RE: usize = 259;
pub const G_HWP_CAPNUM_RE: usize = 260;
pub const G_ANGLE_CAP_RE: usize = 261;
pub const G__FAQ: usize = 262;
pub const G_BARENUM_RE: usize = 263;
pub const G_ANGLE_ASCII_RE: usize = 264;
pub const G__FMT: usize = 265;
pub const G__RFMT: usize = 266;
pub const G__PPT_OFF: usize = 267;
pub const G_HCONV_FMT_OFF: usize = 268;
pub const G_DASHSUB_RE: usize = 269;
pub const G_NOTE_RE: usize = 270;
pub const G_CAPTION_RE: usize = 271;
pub const G_HNUM_FAMS: usize = 272;
pub const G_HCONV: usize = 273;
pub const G__HWX_CATMARK: usize = 274;
pub const G__HF_DATE: usize = 275;
pub const G__HF_SIG: usize = 276;
pub const G__HF_PAPER: usize = 277;
pub const G__HF_FORMID: usize = 278;
pub const G__HF_NOTE: usize = 279;
pub const G__HF_CLOSE: usize = 280;
pub const G__HF_BULLET: usize = 281;
pub const G__PEEL_LI: usize = 282;
pub const G__HC_CACHE: usize = 283;
pub const G__TOC_TAIL: usize = 284;
pub const G_HWPX_SRC_RULES: usize = 285;
pub const G_HWX_ROW_GUARD: usize = 286;
pub const G_FILL_LINE: usize = 287;
pub const G_MARK_ONLY: usize = 288;
pub const G__ART_RE: usize = 289;
pub const G__MASTLBL_RE: usize = 290;
pub const G__MASTLBL2_RE: usize = 291;
pub const G__EMBARGO_RE: usize = 292;
pub const G__CLOSE_DATE_RE: usize = 293;
pub const G__CLOSE_MONTH_RE: usize = 294;
pub const G__CLOSE_SIGN_RE: usize = 295;
pub const G__CLOSE_TO_RE: usize = 296;
pub const G__CLOSE_TAG_RE: usize = 297;
pub const G__CLOSE_SENT_RE: usize = 298;
pub const G__CLOSE_UNIT_RE: usize = 299;
pub const G__SIG_POST_RE: usize = 300;
pub const G__SIG_ORG_RE: usize = 301;
pub const G__BRKTAB_RE: usize = 302;
pub const G__SECDOT_RE: usize = 303;
pub const G_ATT_TAG_RE: usize = 304;
pub const G_ATTACH_RE: usize = 305;
pub const G_TOP_BULLETS: usize = 306;
pub const G__MSENT_RE: usize = 307;
pub const G_KV_RE: usize = 308;
pub const G_PHONE_RE: usize = 309;
pub const G_UNIT_KV_RE: usize = 310;
pub const G_TITLE_LABEL_RE: usize = 311;
pub const G__KV_NEST: usize = 312;
pub const G__BRKLEAD_RE: usize = 313;
pub const G__BRKLEAD_TOPIC: usize = 314;
pub const G__BRKLEAD_NOT: usize = 315;
pub const G_BHEAD_KV: usize = 316;
pub const G__HM2: usize = 317;
pub const G__TS: usize = 318;
pub const G__CO: usize = 319;
pub const G__NORM_W: usize = 320;
pub const G__NORM_MEMO: usize = 321;
pub const G__CN_SNAP: usize = 322;
pub const G__TOC_HEAD: usize = 323;
pub const G__TOC_ENTRY: usize = 324;
pub const G__NOTE_SUB: usize = 325;
pub const G__TYPP_RE: usize = 326;
pub const G_SECNUM_RE: usize = 327;
pub const G_LETTER_CLOSE_RE: usize = 328;
pub const G_LETTER_DEAR_RE: usize = 329;
pub const G_LETTER_SUBJ_RE: usize = 330;
pub const G__CIRC_ENUM: usize = 331;
pub const G__TL_CLAUSE: usize = 332;
pub const G__SENT_LEAD_RE: usize = 333;
pub const G__TOPIC_CLAUSE: usize = 334;
pub const G_HEADSTYLE_RE: usize = 335;
pub const G_TABBOX0_RE: usize = 336;
pub const G__RA_DATE: usize = 337;
pub const G_SZ_TITLE: usize = 338;
pub const G_NUM_ONLY_RE: usize = 339;
pub const G__TS24: usize = 340;
pub const G__ODTSEP: usize = 341;
pub const G__HF_CHROME_RE: usize = 342;
pub const G__CIRC_PFX: usize = 343;
pub const G_ARROWS: usize = 344;
pub const G__EPUB_KW_RE: usize = 345;
pub const G__EPUB_EQ_RE: usize = 346;
pub const G__EPUB_BYLINE_RE: usize = 347;
pub const G__EPUB_CLAUSE_RE: usize = 348;
pub const G__HW_CLOSE_RE: usize = 349;
pub const G_STARNOTE_RE: usize = 350;
pub const G__DASH_CACHE: usize = 351;
pub const G__LISTSTART: usize = 352;
pub const G__WALK_FAST: usize = 353;
pub const G__MARKW: usize = 354;
pub const G_SUP_A: usize = 355;
pub const G_SUP_B: usize = 356;
pub const G__SUP_RE: usize = 357;
pub const G__USUP: usize = 358;
pub const G__USUP_T: usize = 359;
pub const G__USUP_ANY: usize = 360;
pub const G__NOTE_RE: usize = 361;
pub const G__UREF: usize = 362;
pub const G__WS_ATOM: usize = 363;
pub fn const_pool() -> Vec<P> { vec![
  s(" "),
  s(""),
  s("\u{203b}"),
  s("\u{203b}*\u{ff0a}\u{25cb}\u{25cf}-\u{b7}"),
  s("\u{203b}*\u{ff0a}-\u{b7}"),
  s("\n"),
  s("p"),
  s("formid"),
  s("note"),
  tup(vec![s(":"), s("\u{ff1a}")]),
  s("title"),
  s("paper"),
  s("sig"),
  s("date"),
  s("statement"),
  s("list"),
  s("outline"),
  s("n"),
  s("t"),
  s("odt"),
  s("box"),
  s("table"),
  s("body"),
  s("paragraph"),
  s("s-bodysent"),
  s("hwpx"),
  s("hwx_"),
  s("invis"),
  tup(vec![P::Bool(false), P::Bool(true)]),
  tup(vec![s("hwp"), s("hwpx")]),
  s("s-invis"),
  s(" | "),
  s("figure"),
  s("s-bandmerge"),
  s("cell"),
  s("s-viscell"),
  s("rs"),
  s("row"),
  s("r-hwxsrcrow"),
  s("r"),
  s("s-invis-row"),
  tup(vec![s("p")]),
  s("\u{2022}"),
  s("\u{2610}\u{2611}\u{2612}"),
  s("level"),
  s("ordered"),
  s("marker"),
  s("explicit"),
  s("\u{2610}"),
  s("\u{2610} "),
  s("empty"),
  s("fill"),
  s("mark"),
  s("link"),
  s("num"),
  s("enum"),
  s("prose"),
  s("short"),
  tup(vec![s("fill"), s("empty")]),
  s("-"),
  tup(vec![s("num"), s("empty")]),
  tup(vec![s("short"), s("prose")]),
  tup(vec![s("link"), s("fill")]),
  s("c"),
  s("cs"),
  s("header"),
  s("kids"),
  s("text"),
  s("role"),
  s("style"),
  s("rows"),
  s("ncols"),
  s("kind"),
  s("tabs"),
  s("page"),
  s("s-tabcols"),
  tup(vec![s("docx"), s("doc"), s("odt"), s("rtf")]),
  tup(vec![s("p"), s("figure"), s("img"), s("image")]),
  tup(vec![s("figure"), s("img"), s("image")]),
  s("CENTER"),
  s("s-hwptitlecell"),
  s("<"),
  s("http"),
  tup(vec![s("p"), s("figure")]),
  tup(vec![s("<"), s("-"), s("("), s("[")]),
  s("s-hwptitletab"),
  tup(vec![s("text"), s("cols"), s("links"), s("rsegs")]),
  s("size"),
  s("s-hwpart"),
  s("_art"),
  tup(vec![P::Int(0), P::Int(0)]),
  s("s-hwptsplit"),
  s("s-hwpmastlbl"),
  s("s-hwpembargo"),
  s("sign"),
  s("to"),
  s("tag"),
  s("unit"),
  s("chk"),
  s("sent"),
  s("s-hwpclosers-"),
  tup(vec![s("date"), s("sig")]),
  s("s-hwpsig"),
  s("s-hwpclosers-field"),
  s("s-formtitle"),
  tup(vec![s("table"), s("p")]),
  s("]>\u{300b}\u{3011}"),
  tup(vec![s("."), s("\u{b2e4}")]),
  s("s-brktab1"),
  s("in_cell"),
  s("s-brktab"),
  s("s-masttitle"),
  s("s-mastrow"),
  s("s-markcol"),
  tup(vec![s("docx"), s("doc"), s("odt"), s("rtf"), s("hwp"), s("hwpx")]),
  s("s-toctab"),
  s("s-emptygrid"),
  s("%dx%d"),
  s("rtf"),
  s("hwp"),
  tup(vec![s("docx"), s("doc")]),
  s("html"),
  s("epub"),
  s("s-row-keep"),
  s("s-slidegrid"),
  s("s-captab-band"),
  s("s-captab"),
  s("frame"),
  s("table%dx%d"),
  s("banner"),
  s("row1"),
  tup(vec![s("docx"), s("odt"), s("rtf")]),
  s("s-degband"),
  tup(vec![s("frame"), s("row1")]),
  s("s-degen"),
  s("s-frame"),
  s("s-row1"),
  s("from"),
  s("caption"),
  tup(vec![s("comment")]),
  tup(vec![s("table"), s("figure"), s("eq")]),
  s("pptx"),
  s(":"),
  s(" -"),
  s("\u{ff1a}"),
  tup(vec![s("table"), s("multi")]),
  s("ARROW"),
  s("s-coverorg"),
  s("!?"),
  s("s-hmerge"),
  s("_tocnest"),
  s("- "),
  tup(vec![s("style"), s("bold")]),
  s("stop"),
  s("skip"),
  s("top"),
  s("sub"),
  tup(vec![s("stop"), s("note")]),
  s("^%d\\.\\d{1,3}(?![\\d.])"),
  s(" \u{9}"),
  s("^\\s*%d\\.\\s*\\S"),
  s("heading"),
  s("dash"),
  s("\\1. "),
  s("%d."),
  s("s-typparent"),
  s("last"),
  s("mid"),
  tup(vec![s("bold"), s("style"), P::None]),
  s("bold"),
  s("s-sigblock"),
  s("s-addrbold"),
  s("\u{25a1}\u{25a0}"),
  s("bullet"),
  s("src"),
  s("fam"),
  s("plain"),
  s("s-bpeer"),
  s("\u{590}"),
  s("\u{8ff}"),
  s("rtl"),
  s("latin"),
  tup(vec![P::Int(0), P::Int(2), P::Int(4)]),
  tup(vec![s("docx"), s("odt")]),
  s("e"),
  s("f"),
  s("o"),
  s("s-hwxformrow"),
  s("_ps"),
  s("s-hwxheadfoot"),
  s("\u{25a1}\u{2751}\u{25a0}\u{274f}\u{25c6}\u{25c7}\u{25a3}"),
  s("\u{25a0}\u{274f}\u{25c6}\u{25c7}\u{25a3}"),
  s("s-tabbox0"),
  s("s-hwp3p"),
  tup(vec![s("figure"), s("p")]),
  s("s-mastband"),
  s("s-hwxfwcat"),
  s("s-hwxfwtitle"),
  s("s-hwxfwband"),
  s("."),
  tup(vec![s("header"), s("footer")]),
  tup(vec![s("docx"), s("odt"), s("rtf"), s("doc")]),
  s("_keepcols"),
  s("_shcut"),
  s("s-tabhead2"),
  s("s-tabhead"),
  s("s-gapsplit"),
  s("s-tabprose"),
  tup(vec![s("CENTER"), s("CENTRE"), s("center"), s("centre")]),
  s("tabtitle-keep"),
  s("s-tabtitle"),
  s("s-hnumjoin"),
  s("\u{9}"),
  s("-\u{2013}\u{2014}*+"),
  s("s-brkitems"),
  tup(vec![s("text"), s("cols"), s("links")]),
  s("\u{9} \n"),
  tup(vec![s("footer"), s("header")]),
  s("s-leadtitle"),
  s("<fig>"),
  s(">"),
  s("s-tabsep24"),
  s("pagejoin"),
  s("s-tabcont"),
  s("break"),
  s("s-hwonepagehf"),
  s("footer"),
  s("_srcrows"),
  tup(vec![s("docx"), s("odt"), s("rtf"), s("hwp"), s("hwpx")]),
  tup(vec![s("docx"), s("rtf"), s("doc")]),
  s("docx"),
  tup(vec![s("p"), s("table"), s("figure")]),
  s("nk"),
  s("items"),
  s("s-hstylekeep"),
  tup(vec![s("pptx"), s("ppt")]),
  s("ATPARSER_PPTX_OFF"),
  s(","),
  s("phcue"),
  tup(vec![s("xls"), s("xlsx")]),
  s("s-titlesz"),
  s("s-hwptitletab-t"),
  tup(vec![s("circ")]),
  s("table1x1"),
  s("s-boxtitle"),
  s("s-boxhead"),
  tup(vec![s("table"), s("figure"), s("multi")]),
  s("s-figcap"),
  s("s-bfaceh"),
  s("s-headfrag"),
  s("odt-cols"),
  s("s-hwpamend"),
  s("s-hwpcapnum"),
  s("jo"),
  s("s-hwpartcand"),
  s("s-tocref"),
  s("s-epubtoclink"),
  s("s-epubcap"),
  s("s-tocitem"),
  s("strip"),
  s("para"),
  s("titlelabel"),
  s("s-titlelabel"),
  s("s-msent"),
  s(". "),
  s("s-bandbb"),
  s("s-localbold"),
  s("s-lbtable"),
  tup(vec![s("table"), s("figure")]),
  s("s-bbhead"),
  s("s-numboldrun"),
  s("s-htmlsty"),
  s("doc"),
  s("dec"),
  s("s-lstparent"),
  s("s-attdiv"),
  s("s-attmark"),
  s("attach"),
  s("circd"),
  s("s-hnum"),
  tup(vec![s("docx"), s("doc"), s("rtf")]),
  s("s-bigplain"),
  s("s-italicsub"),
  s("s-epauth"),
  s("s-boldfaq"),
  s("s-hintro"),
  s("s-lblrun"),
  s("s-lblrun-last"),
  s("s-fieldlbl"),
  s("s-angletag"),
  s("bracket"),
  s("s-angleh"),
  s("s-brkhead"),
  s("<>\u{3008}\u{3009}[]\u{3010}\u{3011}\u{300a}\u{300b}\u{226a}\u{226b}() "),
  s("<>\u{3008}\u{3009}[]\u{3010}\u{3011}\u{300a}\u{300b} "),
  s("s-sumbox"),
  s("s-numsib"),
  tup(vec![s("odt"), s("docx")]),
  tup(vec![s("rtf"), s("doc")]),
  s("D"),
  s("s-numface"),
  s("numhead"),
  s("s-numhead"),
  s("inh"),
  s("s-inhhead"),
  s("s-leadsent"),
  s("?"),
  s("["),
  s("s-pleasep"),
  tup(vec![s("style"), s("bold"), s("outline")]),
  s("s-mastlbl"),
  s("s-mastlbl25"),
  s("label"),
  tup(vec![s("style"), s("outline")]),
  s("hdrtitle"),
  s("part_title"),
  s("s-masthead"),
  s("hinfo"),
  s("s-tocrem"),
  tup(vec![s("odt"), s("docx"), s("doc"), s("rtf")]),
  s("s-tiercollapse"),
  s("s-bheadsent"),
  s("s-hwclose"),
  s("s-title-top"),
  s("s-outline"),
  s("s-hstyle"),
  s("s-hbold"),
  s("s-attach"),
  s("s-bhead"),
  s("s-bracket"),
  s("r-rtfauth"),
  s("_attcont"),
  s("s-attlist"),
  tup(vec![s("hwp"), s("hwpx"), s("docx"), s("doc"), s("odt"), s("rtf")]),
  s("s-r156Adep"),
  s("s-circsentkid"),
  s("s-circsentdepth"),
  s("b:"),
  s("s-r151Akid"),
  tup(vec![s("\u{3147}"), s("o"), s("\u{25cb}"), s("\u{25e6}")]),
  s("s-arrownest"),
  s("s-arrowlone"),
  tup(vec![s("bullet"), s("bracket"), s("box")]),
  s("s-odtsamesib"),
  s("assign"),
  tup(vec![s("dec"), s("han"), s("jang"), s("jeol"), s("roman")]),
  tup(vec![s("dec"), s("han"), s("roman"), s("jang"), s("jeol")]),
  tup(vec![s("bracket"), s("box")]),
  tup(vec![s("pp"), s("^\\(\\d")]),
  tup(vec![s("p"), s("^\\d+\\)")]),
  tup(vec![s("d"), s("^\\d")]),
  tup(vec![s("c"), s("^[\u{2460}-\u{2473}]")]),
  tup(vec![s("hp"), s("^\\(?[\u{ac00}-\u{d558}]\\)")]),
  tup(vec![s("h"), s("^[\u{ac00}-\u{d558}]")]),
  tup(vec![s("l"), s("^\\(?[a-zA-Z]")]),
  tup(vec![s("r"), s("^[ivx]")]),
  s("o:"),
  s("o:?"),
  s("\u{ac00}"),
  s("\u{d7a3}"),
  tup(vec![s("\u{2013}"), s("\u{2014}")]),
  tup(vec![s("b:-"), s("b:\u{2013}"), s("b:\u{2014}")]),
  s("\u{25a1}\u{25a0}\u{25c8}\u{25cb}\u{3147}\u{274d}\u{25c7}\u{25aa}\u{25cf}"),
  s("s-r151Asum"),
  s("s-ptopstack"),
  s("s-ptopcont"),
  tup(vec![s("box"), s("table")]),
  s("s-r151Acap"),
  s("s-r151Acap2"),
  s("b:\u{25a1}"),
  s("s-sumnest"),
  tup(vec![s("b:\u{25a1}"), s("b:\u{25a0}"), s("b:\u{25c8}"), s("b:\u{3147}")]),
  s("s-runtoprank"),
  s("s-rankseed"),
  s("s-nestpar"),
  s("s-lstkidflat"),
  s("s-numseqlong"),
  s("s-numseq"),
  tup(vec![s("pptx"), s("ppt"), s("odp")]),
  s("s-listcont"),
  s("comment"),
  s("s-puarule"),
  tup(vec![s("-"), s("\u{2013}"), s("\u{2014}")]),
  s("s-dashsublist"),
  s("s-note"),
  s("*"),
  s("s-notenest"),
  s("s-dashsub"),
  s("^\\s*([\\u2192\\u261e%s])\\s*"),
  s("\u{21b3}"),
  s("s-arrowbu"),
  s("ar"),
  s("s-arabenum"),
  s("s-list"),
  tup(vec![s("paragraph")]),
  s("s-caption"),
  s("\\s*"),
  s("\\s*(\\S.*)$"),
  s("[^%s]: %s"),
  s("footnote"),
  s("cols"),
  s("s-starfn"),
  s("[^%s]"),
  s("\u{fff9}"),
  s(")"),
  s("\u{fffa}"),
  s("mM"),
  s("\u{b2}\u{b3}"),
  s("sprbd"),
  s("u"),
  s("s-tabfn"),
  s("s"),
  s("spbrd"),
  s("rest"),
  s("[^%d]: %s"),
  s("s-pseudofn"),
  s("[^%d]"),
  s("(\u{b2e4}|\u{b2c8}\u{b2e4}|\u{c138}\u{c694}|\u{d574}\u{c694}|\u{c5b4}\u{c694}|\u{c544}\u{c694}|\u{c5d0}\u{c694}|\u{c608}\u{c694}|\u{c2b5}\u{b2c8}\u{ae4c}|\u{c2dc}\u{c624})\\s*[.\u{3002}!?]?\\s*[\\\"\u{201d}\u{2019}')]*\\s*$|[.\u{3002}]\\s*$"),
  s("(\u{c74c}|\u{d568}|\u{c784}|\u{b428})\\s*[.\u{3002}]?\\s*$"),
  s("(\u{c74c}|\u{d568}|\u{c784}|\u{b428}|\u{b2d8})\\s*[.\u{3002}]?\\s*[)\\]\u{300d}\u{300f}]*\\s*$"),
  s("^\\s*(<[^<>]{1,120}>|\u{ff1c}[^\u{ff1c}\u{ff1e}]{1,120}\u{ff1e}|\u{3008}[^\u{3008}\u{3009}]{1,120}\u{3009})\\s*$"),
  s("^\\s*(<[^<>]{2,40}>|\u{3008}[^\u{3008}\u{3009}]{2,40}\u{3009}|\\[[^\\[\\]]{2,40}\\]|\u{3010}[^\u{3010}\u{3011}]{2,80}\u{3011}|\u{300a}[^\u{300a}\u{300b}]{2,40}\u{300b}|\u{226a}[^\u{226a}\u{226b}]{2,40}\u{226b})\\s*$"),
  s("^\u{c81c}\\s*\\d+\\s*\u{d3b8}"),
  s("^\u{c81c}\\s*\\d+\\s*\u{c7a5}"),
  s("^\u{c81c}\\s*\\d+\\s*\u{c808}"),
  s("^\u{c81c}\\s*\\d+\\s*\u{ad00}"),
  s("^\u{c81c}\\s*\\d+\\s*\u{c870}(\\s*\u{c758}\\s*\\d+)?\\s*[(\\[]"),
  s("^[\u{2160}\u{2161}\u{2162}\u{2163}\u{2164}\u{2165}\u{2166}\u{2167}\u{2168}\u{2169}]+\\s*[.)]?\\s|^(?:I|II|III|IV|V|VI|VII|VIII|IX|X)\\.\\s"),
  s("^\\d+\\.\\d+\\.?\\s"),
  s("^\\d+\\.\\d+\\.\\d+\\.?\\s"),
  s("^\\d+\\.\\s"),
  s("^[\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}]\\.\\s"),
  s("^\\(?\\d+\\)\\s"),
  s("^\\(?[\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}]\\)\\s"),
  s("^[\u{2460}\u{2461}\u{2462}\u{2463}\u{2464}\u{2465}\u{2466}\u{2467}\u{2468}\u{2469}\u{246a}\u{246b}\u{246c}\u{246d}\u{246e}]\\s?"),
  s("^[\u{278a}\u{278b}\u{278c}\u{278d}\u{278e}\u{278f}\u{2790}\u{2791}\u{2792}\u{2793}\u{2776}\u{2777}\u{2778}\u{2779}\u{277a}\u{277b}\u{277c}\u{277d}\u{277e}\u{277f}]\\s?"),
  s("^\\s*(o(?=\\s)|[\\ue000-\\uf8ff\\U000f0000-\\U000ffffd\u{2022}\u{b7}\u{2219}\u{25e6}\u{2023}\u{2043}\u{25cb}\u{25cf}\u{25ce}\u{25c7}\u{25c6}\u{25a1}\u{25a0}\u{25aa}\u{25ab}\u{25b6}\u{25b7}\u{25ba}\u{25b8}\u{27a2}\u{27a4}\u{21d2}\u{21e8}\u{2794}\u{279c}\u{2799}\u{279b}\u{279d}\u{279e}\u{2713}\u{2714}\u{203b}\u{2605}\u{2606}\u{274d}\u{274f}\u{2751}\u{25a3}\u{25c8}\u{25c9}\u{3147}\u{2013}\u{2014}*+\\-])\\s*"),
  s("^\\s*(\\(?\\d{1,2}\\)|\\d{1,2}\\.(?!\\d)(?!\\s*\\d{1,2}\\.)|[\u{2460}-\u{2473}]|[\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}]\\.|\\(?[\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}]\\)|[a-zA-Z]\\)|\\([a-zA-Z]\\)|[ivx]+\\)|[a-z]\\.|(?:i{1,3}|iv|vi{0,3}|ix|x)\\.)\\s+"),
  s("^[<\u{ff1c}\u{3008}]\\s*(?:\u{c804}\u{bb38}\\s*)?(?:\u{ac1c}\u{c815}|\u{c2e0}\u{c124}|\u{c0ad}\u{c81c}|\u{bcf8}\u{c870}\u{c2e0}\u{c124}|\u{c81c}\u{baa9}\u{ac1c}\u{c815}|\u{ac1c}\u{c815}\\s*\u{bc0f}\\s*\u{c2e0}\u{c124})\\b[^<>\u{ff1c}\u{ff1e}\u{3008}\u{3009}]*[>\u{ff1e}\u{3009}]$"),
  s("^[<\u{ff1c}\u{3008}\\[]\\s*(?:\u{d45c}|\u{adf8}\u{b9bc}|\u{b3c4}\u{d45c}|\u{c0ac}\u{c9c4}|\u{b3c4}|Table|Figure|Fig\\.?)\\s*[0-9IVX\u{2160}-\u{216b}]+"),
  s("^\\s*(<[^<>]{2,80}>|\u{3008}[^\u{3008}\u{3009}]{2,80}\u{3009}|&lt;[^<>]{2,80}&gt;)\\s*$"),
  s("^\\s*(\\d{1,2})\\s+(?=[^\\W\\d_])"),
  s("^\\s*(<[^<>]{2,80}>|&lt;[^<>]{2,80}&gt;)\\s*$"),
  s("^\\s*[-\u{2013}\u{2014}]\\s*\\S.{2,}\\S\\s*[-\u{2013}\u{2014}]\\s*$"),
  s("^\\s*(\\*{1,3}|\u{203b}|\u{c8fc}\\s*\\d*\\))\\s*\\S"),
  s("^\\s*[<\u{3008}\\[(]?\\s*(\u{adf8}\u{b9bc}|\u{d45c}|\u{b3c4}\u{d45c}|\u{c0ac}\u{c9c4}|Figure|Fig\\.|Table|Chart|\u{cc28}\u{d2b8})\\s*[\\d\\-.]+"),
  s("\\s+"),
  s("[(\u{ff08}][^)\u{ff09}]*[)\u{ff09}]?"),
  s("\\s"),
  s("\u{b144}\\s*\u{c6d4}\\s*\u{c77c}|\\d{4}|\u{adc0}\u{d558}|\u{adc0}\u{c911}|\u{c11c}\u{ba85}|\\(\u{c778}\\)|[:\u{ff1a}]"),
  s("(?:[\u{ac00}-\u{d7a3}A-Za-z] )+[\u{ac00}-\u{d7a3}A-Za-z]"),
  s("\\s*(?:[\u{25a1}\u{25a0}]|[\u{2460}-\u{2473}]|\\(\\s*\\d{1,2}\\s*\\))"),
  s("\\[\\s*\u{bcc4}\u{c9c0}|\u{c11c}\u{c2dd}\\s*[>\\]\u{ff3d}]|[*\u{ff0a}\u{203b}]"),
  s("\u{b144}\\s*\u{c6d4}\\s*\u{c77c}|\u{adc0}\u{d558}|\u{adc0}\u{c911}|\\(\u{c778}\\)"),
  s("[(\u{ff08}\\[\u{ff3b}][^)\u{ff09}\\]\u{ff3d}]*[)\u{ff09}\\]\u{ff3d}]?"),
  s("(?:\u{c11c}|\u{d45c}|\u{c99d}|\u{c7a5}|\u{c6d0}|\u{c2e0}\u{ccad}|\u{c591}\u{c2dd}|\u{c11c}\u{c2dd}|\u{baa9}\u{b85d}|\u{ba85}\u{bd80}|\u{b300}\u{c7a5})$"),
  s("\u{d45c}.{0,2}$"),
  s("[\u{1100}-\u{11ff}\u{3040}-\u{30ff}\u{3130}-\u{318f}\u{3400}-\u{9fff}\u{ac00}-\u{d7af}]"),
  s("[,;:\\-\u{2013}\u{2014}(\\[/&]\\s*$|\\.\\.\\.\\s*$|\u{2026}\\s*$"),
  s("(?i)(?:^|\\s)(?:for|of|and|or|to|the|a|an|in|on|with|by|at|from|as|into|under)\\s*$"),
  s("[,;:\\-\u{2013}\u{2014}(\\[/&]\\s*$"),
  s("[a-z\u{df}-\u{ff})\\]}.,;:]"),
  s("[.!?:;,()\\[\\]\\d]|[-\u{2013}\u{2014}]\\s*$"),
  s("(?i)(?:part|section|annex|chapter|appendix)\\b"),
  s("(20\\d\\d\\s*\u{b144}\\s*(\\d{1,2}\\s*\u{c6d4})?\\s*(\\d{1,2}\\s*\u{c77c})|20\\d\\d\\s*\\.\\s*\\d{1,2}\\s*\\.\\s*\\d{1,2}|\u{b144}\\s*\u{c6d4}\\s*\u{c77c})"),
  s("\\(\\s*\u{c11c}\\s*\u{ba85}|\\(\\s*\u{c778}\\s*\\)|\u{adc0}\\s*\u{d558}|\u{c11c}\u{ba85}\\s*\u{b610}\u{b294}\\s*\u{c778}|\\(\u{b0a0}\u{c778}|\u{c9c1}\u{c778}"),
  s("\\d+\\s*mm\\s*[\u{d7}xX*]\\s*\\d+\\s*mm"),
  s("^\\s*(\\[\\s*\u{bcc4}\u{c9c0}|\u{25a0}|\\[\\s*\u{c11c}\u{c2dd}|<\\s*\u{c11c}\u{c2dd}|\u{bcc4}\u{c9c0}\\s*\u{c81c})"),
  s("^\\s*\u{203b}"),
  s("(\u{d569}\u{b2c8}\u{b2e4}|\u{bc14}\u{b78d}\u{b2c8}\u{b2e4}|\u{b4dc}\u{b9bd}\u{b2c8}\u{b2e4}|\u{bc14}\u{b78c})\\.?\\s*$"),
  s("^\\s*([\u{25a1}\u{25cb}\u{25e6}\u{25a3}\u{25b6}\u{25c6}\u{25a0}\u{25cf}\u{318d}\u{b7}\\-]|\\d+[.)]|[\u{ac00}-\u{d558}][.)]|[\u{2160}\u{2161}\u{2162}\u{2163}\u{2164}IVX]+[.)]|\\(\\d+\\)|\u{c81c}\\d+)"),
  s("^\\s*(?:[-*+]\\s+|[\u{2022}\u{25cb}\u{25cf}\u{25e6}\u{25a1}\u{25a0}\u{25aa}\u{25ab}\u{25c7}\u{25c6}\u{3147}\u{b7}\u{2219}\u{25b6}\u{25ba}\u{2610}\u{2611}\u{2612}\u{203b}\u{318d}]\\s*|\\d{1,3}[.)]\\s*|\\(\\d{1,3}\\)\\s*|[\u{ac00}-\u{d558}][.)]\\s*|\\([\u{ac00}-\u{d558}]\\)\\s*|[\u{2460}-\u{2473}\u{3251}-\u{325f}]\\s*)\\S"),
  s("\\s*[\\(\\[\u{ff08}\u{3014}<\u{ff1c}]"),
  s("^\\s*\u{c81c}\\s*\\d+\\s*(\u{c870}|\u{d56d})"),
  s("\\s*\\n\\s*"),
  s("[-\\u2010-\\u2015]"),
  s("^(?P<t>.{4,120}?)(?:[.\u{b7}\u{2026}_\\-\u{2013}\\s]{2,}|\\s)(?P<n>\\d{1,3})\\s*$"),
  s("\\W+"),
  s("^\\s*[.\u{2026}_\\-\u{2013}\u{2014}\u{b7}]{6,}\\s*$"),
  s("^\\s*[\u{2022}\u{b7}\u{2219}\u{25e6}\u{25cb}\u{25cf}\u{25ce}\u{25c7}\u{25c6}\u{25a1}\u{25a0}\u{25aa}\u{25ab}\u{25b6}\u{25b7}\u{25ba}\u{25b8}\u{27a2}\u{27a4}\u{2713}\u{2714}\u{2717}\u{2610}\u{2611}\u{2612}\u{2751}\u{274d}\u{25fb}\u{25fc}\\-\u{2013}*]?\\s*$"),
  s("[.\u{2026}\u{b7}_\\-\u{2013}\\s]{3,}"),
  s("[\\ue000-\\uf8ff\u{2610}\u{2611}\u{2612}\u{25a1}\u{25a0}\u{2713}\u{2714}\u{25cb}\u{25cf}]+"),
  s("\\S+@\\S+\\.\\w+|https?://|www\\."),
  s("[\\d.,%\\s:/()\\-\u{2013}\u{20a9}$\u{a3}\u{20ac}]+"),
  s("\\(?\\d{1,3}[.)]"),
  s("^[^:]{2,30}:\\s*\\S"),
  s("\\d{1,3}"),
  s("[^\\W\\d_]"),
  s("\\d{1,2}(\\.\\d{1,2})*\\.?|[A-Za-z]\\.?"),
  s("\\d+\\.\\d+.*"),
  s("\\d{1,2}[.)]"),
  s("\\s*[<\u{ff1c}]\\s*[^<>]{3,100}?\\s*[>\u{ff1e}]\\s*"),
  s("^\\s*\u{c81c}\\s*\\d+\\s*\u{c870}(?:\\s*\u{c758}\\s*\\d+)?\\s*[(\u{ff08}][^()\u{ff08}\u{ff09}]{1,40}[)\u{ff09}]"),
  s("[(\u{ff08}\\[<]"),
  s("[)\u{ff09}\\]>]$"),
  s("(\u{bcf4}\\s*\u{b3c4}\\s*(\u{cc38}\\s*\u{ace0}\\s*)?|\u{d574}\\s*\u{ba85}\\s*|\u{c124}\\s*\u{ba85}\\s*|\u{cc38}\\s*\u{ace0}\\s*|\u{c815}\\s*\u{c815}\\s*|\u{bc18}\\s*\u{bc15}\\s*|\u{c124}\\s*\u{ba85}\\s*\u{b7}?\\s*\u{d574}\\s*\u{ba85}\\s*)?\u{c790}\\s*\u{b8cc}"),
  s("\u{bcf4}\\s*\u{b3c4}\\s*(\u{d574}\\s*\u{ba85}|\u{c124}\\s*\u{ba85}|\u{c815}\\s*\u{c815}|\u{bc18}\\s*\u{bc15}|\u{cc38}\\s*\u{ace0})\\s*\u{c790}\\s*\u{b8cc}"),
  s("(\u{bcf4}\\s*\u{b3c4}\\s*(\u{c2dc}\\s*\u{c810}|\u{c77c}\\s*\u{c2dc})|\u{bc30}\\s*\u{d3ec}\\s*(\u{c2dc}\\s*\u{c810}|\u{c77c}\\s*\u{c2dc}|\u{c77c}))(\\s|:|$)|^\\d{1,2}\u{c6d4}\\s*\\d{1,2}\u{c77c}\\s*\\(.\\).{0,30}(\u{c774}\u{d6c4}|\u{c870}\u{ac04}|\u{c11d}\u{ac04}|\u{bd80}\u{d130})$"),
  s("^(?:(?:19|20)?[0-9O\u{3147}O\u{25cb} ]{0,4}\\s*\u{b144}\\s*[0-9O\u{3147}O\u{25cb} ]{0,3}\\s*\u{c6d4}\\s*[0-9O\u{3147}O\u{25cb} ]{0,3}\\s*\u{c77c}?|(?:19|20)\\d{2}\\s*[.]\\s*\\d{1,2}\\s*[.]\\s*(?:\\d{1,2}\\s*[.]?)?)\\s*\\.?$"),
  s("^(?:19|20)\\d{2}\\s*\u{b144}\\s*\\d{1,2}\\s*\u{c6d4}\\s*$"),
  s("[(\u{ff08}]\\s*(?:(?:\u{c11c}\u{ba85}|\u{b0a0}\u{c778}|\u{c9c1}\u{c778}|\u{b3c4}\u{c7a5}|\u{c778}|\u{b610}\u{b294}|/|\u{b7}|,|\\s)+)\\s*[)\u{ff09}]\\s*$"),
  s("^[^.!?\u{3002}]{2,40}\\s(?:\u{adc0}\u{d558}|\u{adc0}\u{c911})\\s*$|^[^\\s.!?\u{3002}]{2,30}(?:\u{adc0}\u{d558}|\u{adc0}\u{c911})\\s*$"),
  s("^\\s*[\\[<\u{3008}\u{3010}(]\\s*(?:\u{bcc4}\\s*\u{c9c0}|\u{c11c}\\s*\u{c2dd}|\u{c591}\\s*\u{c2dd}|\u{bcc4}\\s*\u{cca8}\\s*\u{c591}\\s*\u{c2dd}|\u{bcc4}\\s*\u{cca8}\\s*\u{c11c}\\s*\u{c2dd})\\s*(?:\u{c11c}\u{c2dd}|\u{c591}\u{c2dd})?\\s*(?:\u{c81c}?\\s*[0-9]+\\s*(?:[-\u{c758}]\\s*[0-9]+\\s*)?\u{d638}?\\s*)?(?:\u{c11c}\\s*\u{c2dd}|\u{c591}\\s*\u{c2dd})?\\s*[\\]>\u{3009}\u{3011})]\\s*(?:[<\u{3008}(\\[]\\s*(?:\u{ac1c}\u{c815}|\u{c2e0}\u{c124}|\u{c804}\u{bb38}\u{ac1c}\u{c815})[^>\u{3009})\\]]{0,40}[>\u{3009})\\]])?\\s*$"),
  s("^(?:\u{c704}\\s*(?:\u{c640}|\u{c758}|\u{c5d0}|\u{c0ac}\u{d56d}|\u{b0b4}\u{c6a9}|\u{bcf8}\u{c778}|\u{ae30}\u{c7ac})|\u{c774}\\s*(?:\u{addc}\u{c815}|\u{ace0}\u{c2dc}|\u{addc}\u{ce59}|\u{c601}|\u{bc95}|\u{d6c8}\u{b839}|\u{c9c0}\u{ce68}|\u{c870}\u{b840}|\u{c608}\u{addc}|\u{c694}\u{b839})(?:\u{c740}|\u{b294})\\s|\u{c774}\u{d558}\\s)[^\\n]{6,}(?:\u{d569}\u{b2c8}\u{b2e4}|\u{c785}\u{b2c8}\u{b2e4}|\u{c2b5}\u{b2c8}\u{b2e4}|\u{d55c}\u{b2e4}|\u{b41c}\u{b2e4}|\u{c788}\u{b2e4}|\u{c5c6}\u{b2e4}|\u{c774}\u{b2e4})\\s*\\.\\s*$|^[^\\n]{4,}(?:\u{c744}|\u{b97c})\\s*(?:\u{b2e4}\u{c74c}|\u{c544}\u{b798}|\u{bcc4}\u{c9c0}|\u{bd99}\u{c784})(?:\u{acfc}|\u{c640})?\\s*\u{ac19}\u{c774}\\s*(?:\u{ac1c}\u{c815}|\u{d55c}\u{b2e4}|\u{c815}\u{d55c}\u{b2e4}|\u{c2e0}\u{c124}\u{d55c}\u{b2e4})[^\\n]{0,6}\\.\\s*$"),
  s("^[(\u{ff08}\\[<\u{3008}]\\s*\u{b2e8}\\s*\u{c704}\\s*[:\u{ff1a}]?[^)\u{ff09}\\]>\u{3009}]{1,40}[)\u{ff09}\\]>\u{3009}]\\s*$"),
  s("^[\u{ac00}-\u{d7a3}A-Za-z0-9()\u{b7}\u{318d}&.\\- ]{2,30}?\\s?(?:\u{c7a5}\u{ad00}|\u{cc28}\u{ad00}|\u{ccad}\u{c7a5}|\u{cc98}\u{c7a5}|\u{c704}\u{c6d0}\u{c7a5}|\u{c9c0}\u{c0ac}|\u{c2dc}\u{c7a5}|\u{ad70}\u{c218}|\u{ad6c}\u{ccad}\u{c7a5}|\u{ad50}\u{c721}\u{ac10}|\u{ad50}\u{c721}\u{c7a5}|\u{cd1d}\u{c7a5}|\u{d559}\u{c7a5}|\u{d68c}\u{c7a5}|\u{c774}\u{c0ac}\u{c7a5}|\u{b300}\u{d45c}\u{c774}\u{c0ac}|\u{c6d0}\u{c7a5}|\u{c18c}\u{c7a5}|\u{c0ac}\u{c7a5}|\u{ad00}\u{c7a5}|\u{b2e8}\u{c7a5}|\u{ad6d}\u{c7a5}|\u{bcf8}\u{bd80}\u{c7a5}|\u{c13c}\u{d130}\u{c7a5}|\u{c2e4}\u{c7a5})\\s*(?:\\(\u{c9c1}\u{c778}\u{c0dd}\u{b7b5}\\)|\u{c9c1}\u{c778}\u{c0dd}\u{b7b5})?\\s*$"),
  s("^(?:[\u{ac00}-\u{d7a3}A-Za-z()\u{b7}\u{318d}&.]{2,20}\\s+[\u{ac00}-\u{d7a3}A-Za-z()\u{b7}\u{318d}&. ]{1,20}(?:\u{acfc}|\u{d300}|\u{bd80}|\u{ad6d}|\u{c2e4}|\u{cc98}|\u{ccad}|\u{c6d0}|\u{b2e8}|\u{c13c}\u{d130})|[\u{ac00}-\u{d7a3}A-Za-z()\u{b7}\u{318d}&.]{2,24}(?:\u{c13c}\u{d130}|\u{acf5}\u{b2e8}|\u{acf5}\u{c0ac}|\u{d611}\u{d68c}|\u{c7ac}\u{b2e8}|\u{d611}\u{c758}\u{d68c}|\u{c5f0}\u{d569}\u{d68c}|\u{c704}\u{c6d0}\u{d68c}|\u{c5f0}\u{b9f9}|\u{c870}\u{d569}|\u{bcf8}\u{bd80}|\u{c0ac}\u{bb34}\u{ad6d}|\u{c5f0}\u{ad6c}\u{c6d0}|\u{b300}\u{d559}\u{ad50}|\u{bcd1}\u{c6d0}))\\s*$"),
  s("\\s*[(\u{ff08}]\\s*[\u{c6d4}\u{d654}\u{c218}\u{baa9}\u{ae08}\u{d1a0}\u{c77c}]\\s*[)\u{ff09}]\\s*\\.?$"),
  s("[\u{b144}.]"),
  s("[\u{25a1}\u{2610}\u{2611}\u{25a0}]"),
  s("[\u{25a1}\u{2610}\u{2611}]\\s*(?:\u{b3d9}\u{c758}|\u{c608}|\u{c544}\u{b2c8}\u{c624}|\u{d574}\u{b2f9}|\u{c788}\u{c74c}|\u{c5c6}\u{c74c})(?:\\s*(?:\u{c548}\\s*\u{d568}|\u{d558}\u{c9c0}\\s*\u{c54a}\u{c74c}|\u{d568}))?\\s*$"),
  s("^[0-9\u{2160}\u{2161}\u{2162}\u{2163}\u{2164}\u{2165}\u{2166}\u{2167}\u{2168}\u{2169}\u{2460}-\u{2473}\u{2474}-\u{2487}\u{ac00}-\u{d7a3}]{1,2}[.)]|^[(\u{ff08}]?\\d"),
  s("[\u{ac00}-\u{d7a3}A-Za-z()\u{b7}\u{318d}&.]{3,16}(?:\u{acfc}|\u{d300}|\u{bd80}|\u{ad6d}|\u{c2e4}|\u{cc98}|\u{ccad}|\u{c6d0}|\u{b2e8})"),
  s("^(?:[\\w()\u{b7}/\u{318d}]|\\s(?=[\\w(]))+\\s*[:\u{ff1a}]\\s*$"),
  s("^[(\u{ff08}]\\s*(?:\u{c55e}|\u{b4a4}|\u{c81c}?\\s*\\d+)\\s*(?:\u{cabd}|\u{ba74}|\u{d398}\u{c774}\u{c9c0})\\s*[)\u{ff09}]$"),
  s("[.\u{3002}]\\s*$"),
  s("^\\s*[<\\uff1c]\\s*[^<>\\uff1c\\uff1e]{3,80}?\\s*[>\\uff1e]\\s*$"),
  s("\u{baa9}\\s*\u{cc28}|\u{bcfc} \u{c218}|\u{bd99}\\s*\u{c784}|\u{cc38}\u{ace0}"),
  s("\\s*(?:[0-9]{1,3}|[IVXivx]{1,5}|[\\u2160-\\u216b\\u2460-\\u2473\\u3260-\\u326d\\u3131-\\u314e])\\s*[.)]?\\s*"),
  s("\\s*(table|tab\\.)\\s*\\d+\\s*[-\u{2013}\u{2014}:.]\\s*\\S"),
  s("[.!?\u{3002}\u{2026}]\\s*$|[,\u{ff0c}\u{3001}:;]\\s*$"),
  s("[\\\"\u{201c}\u{201d}'\u{2018}\u{2019}\u{ab}\u{bb}\u{201e}]"),
  s("https?:|www\\.|\\S@\\S"),
  s("\\b(?:e\\.g|i\\.e)\\.|[.!?]\\s+\\S"),
  s("(?:(?:Section|Article|Sec\\.|Clause|Part|Chapter|\\u00a7)\\s*)?(?:\\d+|[IVXLC]+)(?:[.\\-]\\d+)*[.)]?\\s+([A-Z][^.!?;:]{2,70})\\."),
  s("[,\u{ff0c}\u{3001}]\\s*$"),
  s("[\\d\\s.,\\-\u{2013}/()%:~\u{2019}\u{2018}'`]+"),
  s("[^\\W_]"),
  s("^[^\\W\\d_]{1,4}(?:\\s[^\\W\\d_]{1,4})?\\s*[:\u{ff1a}]\\s*(\\S.*)$"),
  s("^\\s*(?:[\\[<(\u{3010}\u{3008}]\\s*(?:\u{bd99}\\s*\u{c784}|\u{bcc4}\\s*\u{cca8}|\u{bcc4}\\s*\u{c9c0}|\u{bd80}\\s*\u{b85d}|\u{cca8}\\s*\u{bd80})[^\\]>)\u{3011}\u{3009}]{0,30}[\\]>)\u{3011}\u{3009}]|(?:\u{bd99}\\s*\u{c784}|\u{bcc4}\\s*\u{cca8}|\u{bcc4}\\s*\u{c9c0}|\u{bd80}\\s*\u{b85d})\\s*\\d+\\s*)\\s*$"),
  s("^\\s*[\\[<(\u{3010}\u{3008}]?\\s*(\u{bd99}\\s*\u{c784}|\u{bcc4}\\s*\u{cca8}|\u{bcc4}\\s*\u{c9c0}|\u{bd80}\\s*\u{b85d}|\u{cca8}\\s*\u{bd80}|\u{cc38}\\s*\u{ace0}|Appendix|Annex|Attachment)(\\s*\\d+|\\s*[#\\-]\\s*\\d+)?\\s*[\\]>)\u{3011}\u{3009}.:]?(\\s|$)"),
  s("^[^\\W\\d_]{1,4}(?:\\s[^\\W\\d_]{1,4})?\\s*[:\u{ff1a}]\\s*\\S"),
  s("(?<![\\d.])(?:(?:\\+\\d{1,3}[-.\\s]?)?\\(?0\\d{1,2}\\)?[-.)]\\s?\\d{3,4}[-.]\\d{4}|(?!(?:19|20)\\d\\d-(?:19|20)\\d\\d)\\d{4}-\\d{4})(?![\\d.])"),
  s("^[^\\W\\d_]{1,4}\\s*[:\u{ff1a}]\\s*\\S{1,8}(?:\\s*[,/\u{b7}]\\s*\\S{1,8})*\\s*$"),
  s("^\\s*\u{c81c}\\s*\u{baa9}\\s*[:\u{ff1a}]\\s*\\S"),
  s("\\([^()]*\\)|\\d\\s*[:\u{ff1a}]\\s*\\d"),
  s("^\\s*\\([^()]{1,10}\\)\\s*\\S"),
  s("(\u{b294}|\u{c740}|\u{c744}|\u{b97c}|\u{c640}|\u{acfc}|\u{c5d0}|\u{c758}|\u{b3c4}|\u{ba70}|\u{ace0})\\s*,?\\s*$"),
  s("^\\s*[\\[\u{3010}]\\s*[^\\[\\]\u{3010}\u{3011}\\d\\s][^\\[\\]\u{3010}\u{3011}\\d]{0,9}?\\s*\\d{1,2}\\s*[\\]\u{3011}]\\s*[^\\s\\[\\]].{3,90}$"),
  s("[\\]\u{3011}]\\s*.*?[\u{ac00}-\u{d7a3}A-Za-z0-9)][^\u{d558}\u{b418}\u{c788}\u{c5c6}\u{ac19}\\s\u{b294}\u{c740}][\u{c740}\u{b294}]\\s+\\S+\\s+\\S"),
  s("^\\s*[\\[\u{3010}]\\s*(?:\u{adf8}\u{b9bc}|\u{c0ac}\u{c9c4}|\u{d45c}|\u{b3c4}|\u{bd99}\\s*\u{c784}|\u{bcc4}\\s*\u{cca8}|\u{cc38}\\s*\u{ace0}|\u{ad00}\u{b828}|\u{c8fc}|Fig|Table|\\^)"),
  s("\\([^()]*\\)"),
  s("^[^:\u{ff1a}]{1,40}[:\u{ff1a}]$"),
  s("^\\s*\\([^()]{1,10}\\)\\s*\\S|\\S\\s*[:\u{ff1a}]\\s*\\S"),
  s("[(\\[<\u{ff08}\u{3010}\u{3008}]"),
  s("\\s\\d{1,3}$"),
  s("\u{c81c}\\s*\u{baa9}\\s*:"),
  s("\\W"),
  s("^\\s*[\\[<\u{3010}\u{3008}(]\\s*(\u{bd99}\\s*\u{c784}|\u{bcc4}\\s*\u{cca8}|\u{bcc4}\\s*\u{c9c0}|\u{cca8}\\s*\u{bd80}|\u{cc38}\\s*\u{ace0})\\s*\\d*\\s*[\\]>\u{3011}\u{3009})]\\s*(\\S.*)$"),
  s("[\\s\\[\\]<>()\u{300c}\u{300d}\u{3010}\u{3011}\u{3008}\u{3009}\\d.]+"),
  s("^\\s*(\\d+)\\s*\\.\\s*\\S"),
  s("^\\s*[<\\[(]?\\s*(\u{bd99}\\s*\u{c784}|\u{bcc4}\\s*\u{cca8}|\u{cc38}\\s*\u{ace0})\\s*[>\\])]?\\s*(\\d+)\\s*\\.\\s*\\S"),
  s("(?i)^[\\s#\\-*]*(?:\u{baa9}\\s*\u{cc28}|\u{cc28}\\s*\u{b840}|contents|table of contents)\\s*$"),
  s("\\S.*?(?:[\\s.\u{b7}\u{2026}\\-]{1,}|\\t)\\d{1,4}\\s*$"),
  s("^\\s*[\\-\u{2013}\u{b7}\u{318d}\u{2219}\u{2022}*]\\s"),
  s("^\\s*([0-9]+[.)]|[\u{ac00}-\u{d7a3}][.)]|[\u{2460}-\u{2473}\u{278a}-\u{2793}\u{2776}-\u{277f}])"),
  s("[0-9:\u{ff1a}()\u{ff08}\u{ff09}\u{2192}~,\u{ff0c}]|[\u{ac00}-\u{d7a3}]{2,}(\u{c740}|\u{b294}|\u{c744}|\u{b97c}|\u{c774}|\u{ac00})(\\s|$)|[\u{ac00}-\u{d7a3}]{2,}(\u{d558}\u{b294}|\u{b418}\u{b294}|\u{c788}\u{b294})"),
  s("^\\s*(\\d{1,3})\\.\\s*\\S"),
  s("^\\s*(\\d{1,2})\\s?[-\\u2013]\\s+(?=\\S)"),
  s("^\\s*(\\d{1,2})\\.\\s+(?=\\S)(?!\\d{1,2}\\.)"),
  s("^\\s*(\\d{1,2})\\)\\s*(?=\\S)"),
  s("^\\s*\\((\\d{1,2})\\)\\s*(?=\\S)"),
  s("^(\\s*\\d{1,2})\\s?[-\\u2013]\\s+"),
  s("^\\s*(\\(?[0-9a-zA-Z]{1,3}[.)]|[-\\u2022\\u25cb\\u25a1\\u2610])\\s"),
  s("^\\s*(?:\\d{1,2}(?:\\.\\d{1,2})*[a-z]?|[A-Z])[.):]?\\s+\\S"),
  s("\\s*(\\S+)"),
  s("\\d"),
  s("^(yours\\s+(sincerely|faithfully|truly)|(with\\s+)?(best|kind|warm|many)\\s+(wishes|regards|thanks)|regards|sincerely|cordially)\\s*[,.!]?\\s*$"),
  s("^(dear|to whom it may concern)\\b"),
  s("^(subject|re|ref)\\s*[:.]"),
  s("^\\s*[\u{278a}-\u{2793}\u{2776}-\u{277f}\u{2460}-\u{2473}]"),
  s("[\u{ac00}-\u{d7a3}]{2,}(\u{c744}|\u{b97c}|\u{c740})\\s+\\S|[\u{ac00}-\u{d7a3}]{2,}[^\u{d558}\u{b418}\u{c788}\u{c5c6}\u{ac19}]\u{b294}\\s+\\S|[\u{ac00}-\u{d7a3}]{2,}(\u{c774}|\u{ac00})\\s+[\u{ac00}-\u{d7a3}]|\u{c218}\u{b85d}|[\u{c73c}\u{d558}]\u{ba74}\\s|\u{c9c0}\u{b9cc}|[\u{c73c}\u{d558}]\u{ba70}\\s|[,\u{ff0c}]"),
  s("^(\u{b530}\u{b77c}\u{c11c}|\u{b610}\u{d55c}|\u{adf8}\u{b7ec}\u{b098}|\u{adf8}\u{b9ac}\u{ace0}|\u{d55c}\u{d3b8}|\u{c774}\u{c5d0}|\u{c544}\u{c6b8}\u{b7ec}|\u{d2b9}\u{d788}|\u{b2e4}\u{b9cc})[,\u{ff0c}\\s]"),
  s("[\u{ac00}-\u{d7a3}]{2,}(\u{c740}|\u{b294})$"),
  s("[\u{ac00}-\u{d7a3}A-Za-z0-9)][^\u{d558}\u{b418}\u{c788}\u{c5c6}\u{ac19}\\s\u{b294}\u{c740}][\u{c740}\u{b294}]\\s+\\S"),
  s("\\s*[(\u{ff08}]"),
  s("\\s*[(\u{ff08}][^()\u{ff08}\u{ff09}]{0,40}[)\u{ff09}]"),
  s("heading|headline|\u{c81c}\u{baa9}|\u{ac1c}\u{c694}"),
  s("^(<[^<>]{2,}>|\u{ff1c}[^\u{ff1c}\u{ff1e}]{2,}\u{ff1e}|\u{3008}[^\u{3008}\u{3009}]{2,}\u{3009}|\u{3010}[^\u{3010}\u{3011}]{2,}\u{3011}|\\[[^\\[\\]]{2,}\\]|[\u{25a1}\u{25a0}\u{2751}\u{274f}\u{25c6}\u{25c7}\u{25a3}]\\s*\\S.*)$"),
  s("#?([0-9a-fA-F]{6})"),
  s("[\\W\\d_]+"),
  s("^\\W*(?:\\d{0,4}\\s*\u{b144}\\s*\\d{0,2}\\s*\u{c6d4}\\s*\\d{0,2}\\s*\u{c77c}?|\\d{4}\\s*[.\\-/]\\s*\\d{1,2}\\s*[.\\-/]\\s*\\d{1,2}\\s*\\.?)\\W*$"),
  s("[A-Za-z\u{ac00}-\u{d7a3}\\u4e00-\\u9fff]"),
  s("\\(?[0-9]{1,2}[.)]|[IVX\u{2160}-\u{216b}]+\\."),
  s("\u{baa9}\\s*\u{cc28}|\u{cc28}\\s*\u{b840}|contents"),
  s("https?://|www\\.|[:\u{ff1a}]\\s*\\S"),
  s("[:\u{ff1a}]$"),
  s("\u{baa9}\\s*\u{cc28}|\u{cc28}\\s*\u{b840}|contents|[0-9]"),
  s("[\u{ac00}-\u{d7a3}]"),
  s("\u{c790}\u{b8cc}$|press\\s*release|news\\s*release"),
  s("\\s*(?:[\\[\u{300e}\u{3010}<\u{ff1c}]|\\d+(?:[-.]\\d+)*[.)\\-]?\\s*[\u{2460}-\u{2473}\u{ac00}-\u{d7a3}\\ue000-\\uf8ff\\U000f0000-\\U000ffffd]?[.)]?\\s)"),
  s("\\s*\\d+(?:-\\d+)*-?[\u{2460}-\u{2473}\\ue000-\\uf8ff\\U000f0000-\\U000ffffd]"),
  s("\\s*(table|tab\\.|\u{d45c})\\s*\\d"),
  s("^\\s*(\u{c81c}\\s*\\d+\\s*(\u{c870}|\u{c7a5}|\u{c808}|\u{ad00})(\\s*\u{c758}\\s*\\d+)?|[\u{2160}\u{2161}\u{2162}\u{2163}\u{2164}\u{2165}\u{2166}\u{2167}\u{2168}\u{2169}]+\\.?|\\d{1,2}\\.|[\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}]\\.)\\s*$"),
  s("\\t+"),
  s("<[a-z]+>"),
  s("(?i)(?:\\btel\\b|\\bfax\\b|e-?mail|@|www\\.|https?:|copyright|\\u00a9|\u{c804}\u{d654}|\u{d329}\u{c2a4}|\u{c8fc}\u{c18c}|\\d{2,4}-\\d{3,4}-\\d{4}|-(?:ro|gil|si|gu|dong|do)\\b|[\u{b85c}\u{ae38}]\\s*\\d+|\\bpage\\b|\u{cabd})"),
  s("[\\W\\d_]*"),
  s("^\\d{1,3}[.)]\\s"),
  s("[:;,]\\s*$"),
  s("^\\s*[\\(\\[]?\\s*[\\w.]{1,8}[\\)\\].:]?\\s+[a-z\\u00e0-\\u024f]"),
  s("^\\(?(\\d{1,3})[.)]?$"),
  s("^[a-z\\u00e0-\\u024f]"),
  s("[.\u{2026}\u{b7}_\\-\u{2013}]{4,}\\s*\\d{0,4}\\s*$"),
  s("[.\u{3002}:;,]\\s*$"),
  s("(\u{b2e4}|\u{b2c8}\u{b2e4}|\u{c138}\u{c694})\\s*[?]?\\s*$"),
  s("[;\u{ff1b},\u{ff0c}]\\s*(?:and|or)?\\s*$"),
  s("(?i)^\\s*(heading|\u{c81c}\u{baa9}|\u{d45c}\u{c81c})\\s*\\d\\s*$"),
  s("[-\u{2013}:\u{ff1a}]\\s*$"),
  s("[?\\uff1f\\u061f]\\s*$"),
  s("[.!?:;\u{3002}\u{ff1f}\u{ff01}\u{2026})\\]\\\"\u{201d}\u{2019}]\\s*$"),
  s("^\\(?\\w{1,3}[.)]$"),
  s("\\s*\\d{1,4}\\s*"),
  s("\\s\\d{1,3}\\s*$"),
  s("[\\d\\s.,\\-\u{2013}/()%:~+*$\u{20ac}\u{a3}\u{20a9}\u{c6d0}]+"),
  s("^[^\\W\\d_]{3,9}\\s+[^\\W\\d_]{1,2}\\s*[:\u{ff1a}]\\s*\\S"),
  s("(\u{d558}\u{ace0}|\u{d558}\u{ba70}|\u{d558}\u{c5ec}|\u{ac10}\u{c548}\u{d558}\u{c5ec}),\\s*$"),
  s("^\\s*[\\[(<\u{3008}]?\\s*(\u{adf8}\u{b9bc}|\u{c0ac}\u{c9c4}|\u{b3c4}\u{d45c}|\u{d45c}|Figure|Fig\\.|Table|Photo)\\s*[\\]\\)>\u{3009}\\d.:]"),
  s("[\\ue000-\\uf8ff\\U000f0000-\\U000ffffd]"),
  s("\\d+\\.\\s"),
  s("^\\s*[<\\[(\u{3010}\u{3008}]\\s*(\u{bd99}\\s*\u{c784}|\u{cca8}\\s*\u{bd80}|\u{bcc4}\\s*\u{cca8}|\u{bcc4}\\s*\u{c9c0})\\s*\\d+\\s*[>\\])\u{3011}\u{3009}]"),
  s("^\\s*(19|20)\\d\\d\\s*\\."),
  s("\\d\\s*:\\s*\\d\\d\\s*$"),
  s("(?i)^\\s*(table of contents|contents|\u{baa9}\\s*\u{cc28}|\u{cc28}\\s*\u{b840})\\s*:?\\s*$"),
  s("^\\s*\\(?([a-z]|[ivx]{1,4})[.)]\\s"),
  s("https?://|www\\.|\u{b05d}|(\u{c870}\u{ac04}|\u{c11d}\u{ac04}).*\\d|\\d.*(\u{c870}\u{ac04}|\u{c11d}\u{ac04})"),
  s("[\u{ac00}-\u{d7a3}A-Za-z]"),
  s("[\\d\\s.,]+"),
  s("\\s*\\([^()]{1,10}\\)\\s*"),
  s("^\\W{0,3}\\s*\\([^()]{1,10}\\)\\s*\\S"),
  s("[:\u{ff1a}]"),
  s("^\\(?(\\d{1,2}(?:\\.\\d{1,2})*)([a-z]?)([.):]?)\\s+\\S"),
  s("\\d+"),
  s("\\S+"),
  s("^\\(?([0-9]+(\\.[0-9]+)*[a-z]?|[a-zA-Z]|[ivxIVX]+)[.)]?\\s"),
  s("^\\S+\\s+[0-9]+[a-z]?[.)]?\\s"),
  s("(?i)please\\s+\\w+"),
  s("[\\u1100-\\u11ff\\u3040-\\u9fff\\uac00-\\ud7af]"),
  s("^\\(?([0-9]+(\\.[0-9]+)*[a-z]?|[a-zA-Z]|[ivxIVX]+)[.)]?\\s|^\\S+\\s+[0-9]+[a-z]?[.)]?(\\s|$)"),
  s("^(.*\\S)(?:\\s+|\\.{2,}\\s*|\\t)(\\d{1,4})\\s*$"),
  s("^\\s*[\\u2460-\\u2473\\u2776-\\u2793\\u24eb-\\u24f4\\U000f02b1-\\U000f02c4]"),
  s("^\\s*[<\u{ff1c}\u{3008}\u{3010}\\[\u{300a}\u{226a}]"),
  s("\\s*[*\\u203b]"),
  s("^\\s*(?:key\\s*-?\\s*words?|index terms|keywords? plus|abstract|summary|keyword|\u{d0a4}\u{c6cc}\u{b4dc}|\u{c8fc}\u{c81c}\u{c5b4}|\u{d575}\u{c2ec}\u{c5b4}|\u{d575}\u{c2ec} \u{c6a9}\u{c5b4}|\u{c0c9}\u{c778}\u{c5b4}|\u{cd08}\u{b85d}|\u{c694}\u{c57d}|Schl\u{fc}sselw\u{f6}rter|mots[- ]cl\u{e9}s|palabras clave)\\s*[:\u{ff1a}]\\s*\\S"),
  s("=.*\\(\\s*\\d+(?:\\.\\d+)?\\s*\\)\\s*$"),
  s("^\\s*(?:(?:edited|translated|written|illustrated|compiled|narrated|foreword|photographs?|text|words|music)\\s+by|by|von|par|door|di|por|(?:\u{c9c0}\u{c740}\u{c774}|\u{c800}\u{c790}|\u{ae00}|\u{adf8}\u{b9bc}|\u{c62e}\u{ae34}\u{c774}|\u{c5ee}\u{c740}\u{c774}|\u{c5ee}\u{c74c}|\u{c62e}\u{ae40}|\u{d3b8}\u{c800}|\u{c9c0}\u{c74c})(?=[\\s:\u{ff1a}]))\\s*[:\u{ff1a}]?\\s*\\S"),
  s("^\\s*\\(\\s*(?:[a-z]|[ivx]{1,4}|\\d{1,3})\\s*\\)\\s*[a-z]"),
  s("(?:[:;]|[;,]\\s*(?:and|or))\\s*$"),
  s("[.!?\u{3002}]\\s*$"),
  s("(?:(?:\u{adc0}\u{d558}|\u{adc0}\u{c911}|\u{b2d8}\u{aed8})\\s*$)|(?:^\\s*[\\[<(\u{3010}\u{3008}]?\\s*\u{bd99}\\s*\u{c784}\\s*(?:\\d+\\s*)?[.:\u{ff1a})]\\s*\\S)|(?:^\\s*(?:\u{c73c}\u{b85c}\u{c11c}?|\u{c5d0}\u{c11c}|\u{c5d0}\u{ac8c}|\u{bc0f}|\u{c73c}\u{b85c}\u{bd80}\u{d130}|\u{ae4c}\u{c9c0}|\u{bd80}\u{d130}|\u{b77c}\u{ace0}|\u{c774}\u{b77c}\u{ace0})\\s+\\S)"),
  s("^\\s*\\*(?!\\*)\\s*\\S"),
  s("^\\s*[\\u2013\\u2014]\\s*\\S"),
  s("[.!?\u{3002}\u{201d}\u{2019})\\]]\\s*$"),
  s("^\\s*[\\u3010<\\u226a\\[\\u300a\\u3008]"),
  s("^\\s*\u{25a1}\\s"),
  s("\\s[-\u{2013}]\\s|[.!?]\\s+\\S"),
  s("^\\d{1,2}\\s+[^\\W\\d_]+\\s*[.,;:]"),
  s("^\\s*[\\u0621-\\u064a\\u066e-\\u06d3]{1,3}\\s?[.)]\\s*\\S"),
  s("[a-z][a-z]"),
  s("(?:https?://|www\\.)"),
  s("[A-Za-z,]$"),
  s("\\s*([\u{e000}-\u{f8ff}\\U000f0000-\\U000ffffd])\\1{4,}\\s*"),
  s("\u{fff9}([*\u{2020}\u{2021}\u{a7}]{1,3})\u{fffb}"),
  s("\u{fff9}(\\d{1,3})(?:\u{fffa}([^\u{fffb}]*))?\u{fffb}"),
  s("(?<=\\S)\u{fff9}(\\d{1,3})(?:\u{fffa}([^\u{fffb}]*))?\u{fffb}"),
  s("pyeon"),
  s("jang"),
  s("jeol"),
  s("gwan"),
  s("roman"),
  s("dec2"),
  s("dec3"),
  s("han"),
  s("paren"),
  s("hanparen"),
  s("circ"),
  s("\u{25b3}\u{ffed}\u{22c4}\u{25fe}"),
  s("^\\s*(["),
  s("])\\s*"),
  tup(vec![s("ragfig"), s("ragchart"), s("ragcompact"), s("ragkeepkind"), s("pptmempty"), s("pptmlead"), s("mathparen"), s("mathnotitle"), s("capnotitle")]),
  s("ppt"),
  tup(vec![s("repfig")]),
  tup(vec![s("dec"), s("han"), s("roman"), s("circd"), s("jang"), s("jeol")]),
  s("pptxxy"),
  s("mathtex"),
  s("onerowtext"),
  s("mainsib"),
  s("crumbcard"),
  s("dtplain"),
  s("attinline"),
  s("attnoname"),
  s("attsrc"),
  s("hlinkonly"),
  s("odpimpl"),
  s("odpdeck"),
  s("odpsolo"),
  s("odplabels"),
  s("odpcards"),
  s("odpnofmt"),
  s("odpsizeunit"),
  s("odpxmlorder"),
  s("odpnocaps"),
  s("odpoutplain"),
  s("tocnest"),
  s("mdpass"),
  s("mdpassmulti"),
  s("mdpasshtml"),
  s("mdpasstitle"),
  s("emlbrlist"),
  s("epubpb"),
  s("epubplainsz"),
  s("epubnotes"),
  s("epubth1row"),
  s("epubcolonh"),
  s("epubtabsplit"),
  s("epubrow2prose"),
  s("epubnum1"),
  s("epub1colth"),
  s("figlegacyid"),
  s("figvlm"),
  s("figstd"),
  s("mdfigstd"),
  s("pagehf"),
  s("metastd"),
  s("odttmgap"),
  s("odtshapep"),
  s("odtlistclu"),
  s("odtttlast"),
  s("odttbold"),
  s("hwxsliv0"),
  s("hwxfullrow"),
  s("hwxfwband"),
  s("hwxfwtitle"),
  s("hwxfwcat"),
  s("hwxtailfw"),
  s("hwxkeepecol"),
  s("hwxdate"),
  s("hwxdash"),
  s("hwxrow1keep"),
  s("hwxformrow"),
  s("hwxsplitedge"),
  s("hwxrowtext"),
  s("odtcut"),
  s("hwpxsrcrow"),
  s("hwpxnoform"),
  s("hwpxautocap"),
  s("hwpxsrcgrid"),
  s("dldotlist"),
  s("dlkidflat"),
  s("dllstparent"),
  s("dltypparent"),
  s("dldotparent"),
  s("docxtoclist"),
  s("pdfhsplit"),
  s("pdfboxcol"),
  s("pdfaxislabel"),
  s("pdflabelindent"),
  s("pdflabelbody"),
  s("pdfladderlow"),
  s("pdfboxhead"),
  s("pdfletterinit"),
  s("pdfdeepind"),
  s("pdfladderpara"),
  s("pdfladdercarry"),
  s("pdfnoteflat"),
  s("pdflabelform"),
  s("pdflabelcluster"),
  s("pdfcapsub"),
  s("pdfdropguard"),
  s("pdfroman"),
  s("pdflistwrap"),
  s("pdffigtext"),
  s("sheetnumname"),
  s("hwkeepgrid"),
  s("xlsrowspan"),
  s("sheetside"),
  s("namedtitlepptx"),
  s("hwkeeptail"),
  s("hwfullrowblk"),
  s("hwxheadfoot"),
  s("hwp3p"),
  s("hwunwrapnest"),
  s("hwonepagehf"),
  s("hwfloatsort"),
  s("hwfwlongnum"),
  s("hwfullrow"),
  s("pdfsmallbold"),
  s("pdfvalueline"),
  s("pdfleadbold"),
  s("pdfitlevel"),
  s("pdfitlabel"),
  s("pdfgongmun"),
  s("pdfinvtitle"),
  s("htmlfilebtn"),
  s("xlscaption"),
  s("sheetnumrun"),
  s("xlsxcaption"),
  s("pdftitleright"),
  s("pdflonehead"),
  s("htmlir"),
  s("htmlmail0"),
  s("htmlmobdup"),
  s("htmlth1row"),
  s("htmlrootexpnt"),
  s("htmlrootexp"),
  s("odtnoauth"),
  s("odtauthonlyk"),
  s("odtnodot"),
  s("odtescsharp"),
  s("odtsep"),
  s("odtpgtab"),
  s("capnotitle"),
  s("tbllabel"),
  s("odpmempty"),
  s("odpmlead"),
  s("pptmempty"),
  s("pptmlead"),
  s("dxrowline"),
  s("linklabelplain"),
  s("pdfheadcont"),
  s("hwtinypichwp"),
  s("hwtinypic"),
  s("hwformnote"),
  s("pdfrunparent"),
  s("htmlsty"),
  s("rtfcompact"),
  s("sheethead"),
  s("relnobase"),
  s("odpcompact"),
  s("odpfig"),
  s("odprep"),
  s("namedtitle"),
  s("repfig"),
  s("hwlaytbl"),
  s("hwunwrap"),
  s("docxscaps"),
  s("anchorabove"),
  s("dochfend"),
  s("dochf"),
  s("mailtoplain"),
  s("pdfcontpage"),
  s("pdfcontweak"),
  s("pdfcontmerge"),
  s("pdfwraprow"),
  s("pdfcompact"),
  s("pdfvarytitle"),
  s("pdfchromebody"),
  s("pdfleafrun"),
  s("hwampbare"),
  s("hwpmempty"),
  s("hwpmlead"),
  s("pdflistglyph"),
  s("pdflistglyph2"),
  s("pdflistjamo"),
  s("pdflisthan"),
  s("hwfig"),
  s("mdcompact"),
  s("fmtzero"),
  s("sheetnote2"),
  s("fmtgenfit"),
  s("xlscompact"),
  s("csvcompact"),
  s("hwcompact"),
  s("pdfstrayspace"),
  s("ragfig"),
  s("ragkeepkind"),
  s("ragchart"),
  s("ragcompact"),
  s("ragnofig"),
  s("ragkeepalt"),
  s("ragchartnodata"),
  s("ragnochart"),
  s("pdfcontrow"),
  s("pdficonfig"),
  s("pdftitlerun"),
  s("pdfparts"),
  s("docxfloat"),
  s("hwpleafrun"),
  s("mailcomment"),
  s("ltmailat"),
  s("rtfmarginnum"),
  s("rtfpagechrome"),
  s("rtfasciirule"),
  s("rtflinkbare"),
  s("mathparen"),
  s("mathnotitle"),
  s("mathfn"),
  s("pdfcards"),
  s("pdfrepair"),
  s("linkmerge"),
  s("keeprel"),
  s("fmtsect"),
  s("odttailrows"),
  s("odtbodyns"),
  s("clauselist"),
  s("pdfclause"),
  s("rtffigrow"),
  s("rtfcellpict"),
  s("mailsplit"),
  s("sheetgeneric"),
  s("pdfunit"),
  s("pdfsecrun"),
  s("pdfclauseitem"),
  s("pdfsubhead"),
  s("pdfladder"),
  s("pdftocmulti"),
  s("pdfunifloor"),
  s("noticetitle"),
  s("labelpara2"),
  s("odsvalue"),
  s("odsdefsheet"),
  s("odssparsepair"),
  s("odsairy2"),
  s("odsrulebox"),
  s("xlsxrulebox"),
  s("odsbox"),
  s("oleview"),
  s("sheetbox"),
  s("dxtail"),
  s("dxemptycol"),
  s("odthkeep"),
  s("odtprecmid"),
  s("odtprec"),
  s("odtprecstyle"),
  s("odtprecnum"),
  s("odttitlex"),
  s("odtauthonly2"),
  s("odtauthonly3"),
  s("dxauth"),
  s("dxauthkeep"),
  s("dxauthonly"),
  s("dxtitle"),
  s("dxlabel"),
  s("dxpeers"),
  s("dxrecall"),
  s("dxchrome"),
  s("dxfield"),
  s("dxcompact"),
  s("dxauthtitle"),
  s("hwpcapnum"),
  s("hwpamend"),
  s("attmark"),
  s("dotfield"),
  s("hwpsub2"),
  s("hwpfront2"),
  s("hwpart"),
  s("hwponetitle"),
  s("hwpsig"),
  s("hwpfam"),
  s("hwpprecover"),
  s("hwpchain"),
  s("hwpbulbig"),
  s("hwpmastsz"),
  s("hwpclosers"),
  s("odtauthonly"),
  s("odtauthkeep"),
  s("odtauthtitle"),
  s("odtauth"),
  s("r158Btoc"),
  s("r156Asib"),
  s("r156Abrk"),
  s("r156Afld"),
  s("r156Alab"),
  s("r156Asent"),
  s("r156Aone"),
  s("r156Aprot"),
  s("r156Adep"),
  s("r156Aseq"),
  s("r151Bcompact"),
  s("r151Acap2"),
  s("r151Akid"),
  s("r151Acap"),
  s("r151Asum"),
  s("mastlbl25"),
  s("tl1"),
  s("hwpslv26"),
  s("hwpslv26n"),
  s("r153Bfigcap"),
  s("r153Bnosq"),
  s("leadfigord"),
  s("hwplogolbl"),
  s("pgcut25"),
  s("tabedge25"),
  s("tabedge25e"),
  s("explface25"),
  s("keepgrid25"),
  s("r155Ademo2"),
  s("r153Ademo"),
  s("xfsty"),
  s("lnsplitx"),
  s("bfaceh"),
  s("lblrun"),
  s("mastxs"),
  s("sliver24o"),
  s("sliver24"),
  s("tabsep24"),
  s("tabhdr24"),
  s("explface"),
  s("pleasep"),
  s("brkph"),
  s("r152Anumpeer"),
  s("r152Atsodt"),
  s("sibx"),
  s("nnpeer"),
  s("fillnot"),
  s("glyphtop"),
  s("toptitle"),
  s("titlepar"),
  s("sumdash"),
  s("titlesent"),
  s("fieldlbl"),
  s("brunlbl"),
  s("lbtable"),
  s("hintro0"),
  s("hwpembargo"),
  s("hwptitletab"),
  s("gridvis"),
  s("hwpmast2"),
  s("hwpmastlbl"),
  s("hwptsplit"),
  s("hwptitlecell"),
  s("mastlbl"),
  s("leadsent"),
  s("titlebold"),
  s("colontitle"),
  s("degband"),
  s("odtuntitle2"),
  s("odtuntitle"),
  s("oneoff"),
  s("tlbig2"),
  s("tlbig"),
  s("lnsplit"),
  s("bandroman"),
  s("numrole2"),
  s("sumbox"),
  s("colonlead2"),
  s("colonlead"),
  s("covtitle"),
  s("numlead"),
  s("numrole"),
  s("defbold"),
  s("onetitle"),
  s("tsface3"),
  s("parpeer"),
  s("tsface2"),
  s("tocitem"),
  s("orgmast"),
  s("title2p"),
  s("floatbelow"),
  s("spacerow"),
  s("csvnoterows"),
  s("csvtitlerows"),
  s("xlsonecell"),
  s("xlstitlerun"),
  s("odstitlerow"),
  s("sheettitle"),
  s("notelabel"),
  s("sheetnotes"),
  s("blanksheet"),
  s("sheettextbox"),
  s("sheetsparse"),
  s("sheetwide2xls"),
  s("sheetwide2"),
  s("sheetwide"),
  s("sheetstack"),
  s("sheetghost"),
  s("sheetunit"),
  s("sheetairy"),
  s("olethin"),
  s("tblover2"),
  s("tstyle25"),
  s("bigplo25"),
  s("subpara"),
  s("olevalid"),
  s("olechart"),
  s("olegrid"),
  s("attdiv"),
  s("clicon"),
  s("clrow"),
  s("clcol"),
  s("optnest"),
  s("rtfnumface"),
  s("headfrag"),
  s("attkv2"),
  s("bandsib"),
  s("bandhead"),
  s("tabtitle0"),
  s("tabpart"),
  s("bandlum"),
  s("pleasepara"),
  s("odtlisth"),
  s("tabtitlepos"),
  s("tabdark"),
  s("rtfshade"),
  s("hidshape"),
  s("tblbul"),
  s("numseqdgm"),
  s("mastband"),
  s("tabcont"),
  s("starnote"),
  s("labelpara"),
  s("odtcols"),
  s("odtmixbold"),
  s("odtbrk0"),
  s("odtalpha"),
  s("odtmaster"),
  s("hstylekeep"),
  s("tabboldband"),
  s("tabshade"),
  s("stepnum"),
  s("odtsamesib"),
  s("odtparen"),
  s("odtfirst"),
  s("robust97"),
  s("enclcirc"),
  s("brkhead"),
  s("brkcirc3"),
  s("enclbul3"),
  s("enclbul2"),
  s("brktab1"),
  s("brktab"),
  s("enclbul"),
  s("robust94"),
  s("tblay"),
  s("ptopstack"),
  s("ptopcont"),
  s("ptopdepth"),
  s("arrownest"),
  s("leadnest"),
  s("alphanest"),
  s("tabbox0"),
  s("robust91"),
  s("fhdr"),
  s("odtnoh1up"),
  s("clgrp"),
  s("cltbl"),
  s("ampbare"),
  s("ltlit"),
  s("tjoin2"),
  s("twintitle"),
  s("dgmbul"),
  s("dgmlead"),
  s("numface"),
  s("lblface"),
  s("tgodt"),
  s("odtlongh"),
  s("odtrunhdr"),
  s("chartfmt"),
  s("charttl"),
  s("repband2"),
  s("repband"),
  s("odtnoh1first"),
  s("angletag"),
  s("robust86"),
  s("puacirc"),
  s("hlit"),
  s("dtsib"),
  s("numfaceul"),
  s("nnbreak"),
  s("gapbold"),
  s("sssub"),
  s("bandbb"),
  s("dotitem"),
  s("metachrome"),
  s("hfixpeer"),
  s("linksp"),
  s("navfile"),
  s("mainwide"),
  s("robust84"),
  s("longtitle"),
  s("frontol"),
  s("szsib"),
  s("odtnoh1one"),
  s("odtnoh1sec"),
  s("odttitlebox"),
  s("odtnoh1"),
  s("notenest"),
  s("circrestart"),
  s("odtoutl"),
  s("pptxnestnote"),
  s("pptnestind"),
  s("nestpar"),
  s("pptxnestind"),
  s("pptxleadtab"),
  s("pptleadtab"),
  s("pptnestnote"),
  s("pptlead2"),
  s("pptlead"),
  s("pptstarsp"),
  s("pptxstarsp"),
  s("pptxlead2"),
  s("pptxlead"),
  s("pptxrank"),
  s("ulsub"),
  s("hwpxul"),
  s("ladderflat"),
  s("lstparent"),
  s("typparent"),
  s("typparent2"),
  s("lstkidflat"),
  s("dotparent"),
  s("ladderdepth"),
  s("fmtretry"),
  s("txtsniff"),
  s("encfix"),
  s("enccp1252"),
  s("zipsalv2"),
  s("zipname"),
  s("rankseed"),
  s("runtoprank"),
  s("hwclose"),
  s("bheadsent"),
  s("hmergecirc"),
  s("tabnote"),
  s("hmergeenum"),
  s("hwpgrp"),
  s("rtfstar"),
  s("fmtesc"),
  s("footlow"),
  s("htmlauth"),
  s("htmlimpl"),
  s("epubauth"),
  s("epubpre"),
  s("epubtoc"),
  s("epubimpl"),
  s("epubsect"),
  s("epubhang"),
  s("epubtoclink"),
  s("epubbare"),
  s("epubspan"),
  s("epubdt"),
  s("epubnote"),
  s("epubmetatitle"),
  s("epubbare2"),
  s("epublabel"),
  s("epubreflist"),
  s("epubtoc2"),
  s("epubcap"),
  s("epubdash"),
  s("alink"),
  s("inlsp"),
  s("rtfnotepard"),
  s("mastjoin2"),
  s("mastjoin"),
  s("htmlbr"),
  s("attpage1"),
  s("tabpage0"),
  s("angchild"),
  s("circbox"),
  s("circseq"),
  s("bparen"),
  s("bpeer"),
  s("clausecirc"),
  s("numrun"),
  s("circsent2"),
  s("circsent"),
  s("circfam2"),
  s("circfam"),
  s("notebox"),
  s("brkcirc2"),
  s("tlhead"),
  s("brkcirc"),
  s("sumcirc"),
  s("sumnest"),
  s("circlast"),
  s("circrole"),
  s("angleh"),
  s("invismerge"),
  s("mastline"),
  s("invisspan"),
  s("bandmerge"),
  s("viscell"),
  s("tabheadseg"),
  s("rtfeqruby"),
  s("rtfchk"),
  s("circkid"),
  s("attkid"),
  s("hwpcapside"),
  s("kvparen"),
  s("attsib"),
  s("plainsolo"),
  s("rtfnum"),
  s("rtfauth"),
  s("rtfboldalign"),
  s("rtfslivervm"),
  s("rtfulhead"),
  s("rtfhfbody"),
  s("rtfdemote"),
  s("rtflblval"),
  s("rtfsecdot"),
  s("rtfboldcolon"),
  s("rtfuskip"),
  s("rtfvmdup"),
  s("rtfbv"),
  s("rtftypedtab"),
  s("rtfshp"),
  s("rtfstyname2"),
  s("rtfpn"),
  s("rtfstylefs"),
  s("rtfbslnl"),
  s("coverorg"),
  s("arabenum"),
  s("mirrorhead"),
  s("captab"),
  s("leadcaps2"),
  s("leadtitle"),
  s("encl"),
  s("encl_bullet"),
  s("boxtitle"),
  s("boxhead"),
  s("circfont"),
  s("famfill"),
  s("bigsec"),
  s("titleshift"),
  s("masthead"),
  s("sizestack"),
  s("tabhead"),
  s("hmerge2"),
  s("formbanner"),
  s("titlelead"),
  s("dotfam"),
  s("nnfam"),
  s("mhmerge"),
  s("notelist"),
  s("anglecap"),
  s("lblsib"),
  s("dashsub"),
  s("boldfaq"),
  s("ulrank"),
  s("slidegrid"),
  s("leadlabel"),
  s("numseqlong"),
  s("obullet"),
  s("odfsig"),
  s("scriptmirror"),
  s("subtitleph"),
  s("msent"),
  s("tiercollapse"),
  s("tabheadnum0"),
  s("tspeer"),
  s("famgap"),
  s("puanum"),
  s("tocleafss"),
  s("sibpost"),
  s("numsibss"),
  s("nnpar"),
  s("olsame"),
  s("italicsub"),
  s("edgeblank"),
  s("zipcrc"),
  s("bigplain"),
  s("numseq"),
  s("tiergap"),
  s("anglecap2"),
  s("localbold"),
  s("tabprose"),
  s("pdfmarkdec"),
  s("pdfcidbullet"),
  s("pdfwrapstack"),
  s("pdfitshort"),
  s("pdfdecattach"),
  s("pdfvecbullet"),
  s("pdfmarkcol"),
  s("row1keep3"),
  s("rowkeep4"),
  s("titlemerge"),
  s("leadtitle2"),
  s("tslead"),
  s("rtflisttext"),
  s("cardhead"),
  s("phgeom"),
  s("boldcolon"),
  s("boldover"),
  s("phlabel"),
  s("titletail2"),
  s("starfn"),
  s("notelist_hwp"),
  s("cardlabel"),
  s("leadtitle3"),
  s("puasym"),
  s("bheadlist"),
  s("tocreflist"),
  s("tocref"),
  s("tocreflv"),
  s("pgmerge"),
  s("outkv2"),
  s("outkv"),
  s("tabhead3"),
  s("tabheadnum2"),
  s("tabheadnum"),
  s("titlesz"),
  s("leadplain"),
  s("boldlead"),
  s("r13guards"),
  s("capstier"),
  s("logo2"),
  s("r15chrome"),
  s("imgattach"),
  s("imgtight"),
  s("titletail"),
  s("front"),
  s("front_dup"),
  s("caps"),
  s("odtscaps"),
  s("smallcaps"),
  s("boldpara"),
  s("solotitle"),
  s("decktitle"),
  s("rtfsliver"),
  s("rtfstyname"),
  s("tocleaf"),
  s("bbhead"),
  s("mastpre"),
  s("numrunbox"),
  s("tocrem"),
  s("row1bold"),
  s("attdup"),
  s("subhead"),
  s("subheadall"),
  s("subheadtrail"),
  s("chartraw"),
  s("chartcat"),
  s("odfval"),
  s("smartgrid"),
  s("tmerge3"),
  s("tmerge2"),
  s("mast2"),
  s("tablestack"),
  s("gridlong"),
  s("fieldtitle"),
  s("puarule"),
  s("solonotab"),
  s("lbjoin"),
  s("leftclu"),
  s("cbmark"),
  s("puabu"),
  s("bucont"),
  s("otherbu"),
  s("hwpemptyrow"),
  s("famlong"),
  s("solohead"),
  s("leadcaps"),
  s("attachss"),
  s("glyphbu"),
  s("odfsliver"),
  s("bflead"),
  s("sliver3"),
  s("rtfsliver3"),
  s("arrowbu"),
  s("capfold"),
  s("pseudofn"),
  s("pseudoraise"),
  s("titleph"),
  s("leadslide"),
  s("hwpcovrow"),
  s("hwpemptycol"),
  s("hwpsplit2"),
  s("tbhdrall"),
  s("gapsplitx"),
  s("gapsplit"),
  s("masttitle"),
  s("pptx_spacecols"),
  s("rtfshptxt"),
  s("puacell"),
  s("tabfn"),
  s("toctab"),
  s("bodysent"),
  s("listcont"),
  s("hookbu"),
  s("numboldrun"),
  s("sigblock"),
  s("addrbold"),
  s("numsib"),
  s("dashsublist"),
  s("lbsplit2"),
  s("lbsplit3"),
  s("inhhead"),
  s("wrapcomma"),
  s("subshort"),
  s("lbsplit"),
  tup(vec![s("invis")]),
  s("\u{25a1}\u{25a0}\u{25c6}\u{25c7}\u{25a3}\u{274f}\u{2751}\u{25fc}\u{25fb}"),
  s("^\\s*["),
  s("\u{25cb}\u{25cf}\u{25ce}\u{274d}\u{f02b0}-\u{f02bf}\u{2460}-\u{2473}\u{2776}-\u{277f}\u{278a}-\u{2793}]\\s*(.*\\S)\\s*$"),
  s("dot"),
  s("rpar"),
  s("par"),
  s("\u{21d2}\u{21e8}\u{2794}\u{279c}\u{2799}\u{279b}\u{279d}\u{279e}"),
  s("\\s*(?:[\\d(*\u{203b}\u{c8fc}\\-\u{2013}\u{2014}+\u{2022}\u{b7}\u{2219}\u{25e6}\u{2023}\u{2043}\u{25cb}\u{25cf}\u{25ce}\u{25c7}\u{25c6}\u{25a1}\u{25a0}\u{25aa}\u{25ab}\u{25b6}\u{25b7}\u{25ba}\u{25b8}\u{27a2}\u{27a4}\u{21d2}\u{21e8}\u{2794}\u{279c}\u{2799}\u{279b}\u{279d}\u{279e}\u{2713}\u{2714}\u{2605}\u{2606}\u{274d}\u{274f}\u{2751}\u{25a3}\u{25c8}\u{25c9}\u{3147}\u{2460}-\u{2473}\u{e000}-\u{f8ff}\u{f0000}-\u{ffffd}\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}"),
  s("]|o\\s|[a-zA-Z][.)]|(?:i{1,3}|iv|vi{0,3}|ix|x)\\.|[ivx]+\\))"),
  tup(vec![s("\u{fff9}"), s("\u{fffb}")]),
  s("\u{2070}\u{b9}\u{b2}\u{b3}\u{2074}\u{2075}\u{2076}\u{2077}\u{2078}\u{2079}"),
  s("0123456789"),
  s("[%s]"),
  s("^\\s*(?:\\ufff9(?P<s>\\d{1,3})(?:\\ufffa[^\\ufffb]*)?\\ufffb\\s*|(?P<u>[%s]{1,3})\\s*|\\((?P<p>\\d{1,3})\\)\\s+|\\[(?P<b>\\d{1,3})\\]\\s+|(?P<r>\\d{1,3})\\)\\s*|(?P<d>\\d{1,3})\\s+)(?P<rest>\\S.*)$"),
  s("(?<=[^\\s\\d%s])([%s]{1,2})(?![%s\\d])"),
] }
pub const NGLOBALS: usize = 364;
pub fn fv__hwx_bandlabel() -> P { P::Func(Rc::new(|a: &[P]| f__hwx_bandlabel(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hwx_catrow() -> P { P::Func(Rc::new(|a: &[P]| f__hwx_catrow(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hwx_firsttitle() -> P { P::Func(Rc::new(|a: &[P]| f__hwx_firsttitle(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_t2p_ok() -> P { P::Func(Rc::new(|a: &[P]| f_t2p_ok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_org_line() -> P { P::Func(Rc::new(|a: &[P]| f_org_line(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(1) { Some(x) => x.clone(), None => k(1) }))) }
pub fn fv__hf_row() -> P { P::Func(Rc::new(|a: &[P]| f__hf_row(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hf_fieldrow() -> P { P::Func(Rc::new(|a: &[P]| f__hf_fieldrow(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__peel_tight() -> P { P::Func(Rc::new(|a: &[P]| f__peel_tight(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hf_runs() -> P { P::Func(Rc::new(|a: &[P]| f__hf_runs(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__tocref_ids() -> P { P::Func(Rc::new(|a: &[P]| f__tocref_ids(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_page_cut_keep() -> P { P::Func(Rc::new(|a: &[P]| f_page_cut_keep(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_num_family() -> P { P::Func(Rc::new(|a: &[P]| f_num_family(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__iter_paras() -> P { P::Func(Rc::new(|a: &[P]| f__iter_paras(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(1) { Some(x) => x.clone(), None => P::Bool(true) }))) }
pub fn fv_body_style() -> P { P::Func(Rc::new(|a: &[P]| f_body_style(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__join_cells() -> P { P::Func(Rc::new(|a: &[P]| f__join_cells(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__cell_text() -> P { P::Func(Rc::new(|a: &[P]| f__cell_text(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hwx_src() -> P { P::Func(Rc::new(|a: &[P]| f__hwx_src(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_merge_invisible_columns() -> P { P::Func(Rc::new(|a: &[P]| f_merge_invisible_columns(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__cell_full() -> P { P::Func(Rc::new(|a: &[P]| f__cell_full(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__fig_only() -> P { P::Func(Rc::new(|a: &[P]| f__fig_only(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_merge_band_row() -> P { P::Func(Rc::new(|a: &[P]| f_merge_band_row(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_merge_invisible_cells() -> P { P::Func(Rc::new(|a: &[P]| f_merge_invisible_cells(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__inv_row_loop() -> P { P::Func(Rc::new(|a: &[P]| f__inv_row_loop(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_merge_invisible_rows() -> P { P::Func(Rc::new(|a: &[P]| f_merge_invisible_rows(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_marker_column_list() -> P { P::Func(Rc::new(|a: &[P]| f_marker_column_list(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__tab_cell() -> P { P::Func(Rc::new(|a: &[P]| f__tab_cell(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__tab_score() -> P { P::Func(Rc::new(|a: &[P]| f__tab_score(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_tab_tables() -> P { P::Func(Rc::new(|a: &[P]| f_tab_tables(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_toc_table_lines() -> P { P::Func(Rc::new(|a: &[P]| f_toc_table_lines(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__merge_label_row() -> P { P::Func(Rc::new(|a: &[P]| f__merge_label_row(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(2) { Some(x) => x.clone(), None => P::Bool(false) }))) }
pub fn fv__title_row_ok() -> P { P::Func(Rc::new(|a: &[P]| f__title_row_ok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hwp_titlecell() -> P { P::Func(Rc::new(|a: &[P]| f__hwp_titlecell(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hwp_titletab() -> P { P::Func(Rc::new(|a: &[P]| f__hwp_titletab(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hwp_artsplit() -> P { P::Func(Rc::new(|a: &[P]| f__hwp_artsplit(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(1) { Some(x) => x.clone(), None => P::None }))) }
pub fn fv__hwp_artundo() -> P { P::Func(Rc::new(|a: &[P]| f__hwp_artundo(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hwp_titlesplit() -> P { P::Func(Rc::new(|a: &[P]| f__hwp_titlesplit(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(2) { Some(x) => x.clone(), None => P::None }, match a.get(3) { Some(x) => x.clone(), None => P::None }))) }
pub fn fv__hwp_mastlabel() -> P { P::Func(Rc::new(|a: &[P]| f__hwp_mastlabel(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hwp_embargo() -> P { P::Func(Rc::new(|a: &[P]| f__hwp_embargo(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__despace() -> P { P::Func(Rc::new(|a: &[P]| f__despace(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hwp_closers() -> P { P::Func(Rc::new(|a: &[P]| f__hwp_closers(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(1) { Some(x) => x.clone(), None => P::Bool(false) }))) }
pub fn fv__hwp_brktab() -> P { P::Func(Rc::new(|a: &[P]| f__hwp_brktab(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_degen_tables() -> P { P::Func(Rc::new(|a: &[P]| f_degen_tables(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(1) { Some(x) => x.clone(), None => P::Bool(false) }))) }
pub fn fv__form_like() -> P { P::Func(Rc::new(|a: &[P]| f__form_like(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__has_content() -> P { P::Func(Rc::new(|a: &[P]| f__has_content(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__tph_ok() -> P { P::Func(Rc::new(|a: &[P]| f__tph_ok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__ulsub_ok() -> P { P::Func(Rc::new(|a: &[P]| f__ulsub_ok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__secdot() -> P { P::Func(Rc::new(|a: &[P]| f__secdot(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__is_heading_text() -> P { P::Func(Rc::new(|a: &[P]| f__is_heading_text(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(1) { Some(x) => x.clone(), None => P::Int(80) }, match a.get(2) { Some(x) => x.clone(), None => P::Bool(false) }))) }
pub fn fv__auth_ok() -> P { P::Func(Rc::new(|a: &[P]| f__auth_ok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__outkv2_ok() -> P { P::Func(Rc::new(|a: &[P]| f__outkv2_ok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__next_is_table() -> P { P::Func(Rc::new(|a: &[P]| f__next_is_table(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__arrow_led() -> P { P::Func(Rc::new(|a: &[P]| f__arrow_led(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__bhead_kv() -> P { P::Func(Rc::new(|a: &[P]| f__bhead_kv(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__label_colon() -> P { P::Func(Rc::new(|a: &[P]| f__label_colon(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__kv_nested() -> P { P::Func(Rc::new(|a: &[P]| f__kv_nested(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__seq() -> P { P::Func(Rc::new(|a: &[P]| f__seq(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__letter_spaced() -> P { P::Func(Rc::new(|a: &[P]| f__letter_spaced(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__opening_pair() -> P { P::Func(Rc::new(|a: &[P]| f__opening_pair(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lax_pair_ok() -> P { P::Func(Rc::new(|a: &[P]| f__lax_pair_ok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__merge_title_lines() -> P { P::Func(Rc::new(|a: &[P]| f__merge_title_lines(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(2) { Some(x) => x.clone(), None => P::Bool(false) }))) }
pub fn fv__bullet_ranks() -> P { P::Func(Rc::new(|a: &[P]| f__bullet_ranks(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__count_norm() -> P { P::Func(Rc::new(|a: &[P]| f__count_norm(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__count_norm0() -> P { P::Func(Rc::new(|a: &[P]| f__count_norm0(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__att_divider() -> P { P::Func(Rc::new(|a: &[P]| f__att_divider(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__att_listcont() -> P { P::Func(Rc::new(|a: &[P]| f__att_listcont(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__toc_group() -> P { P::Func(Rc::new(|a: &[P]| f__toc_group(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__sumbox_run() -> P { P::Func(Rc::new(|a: &[P]| f__sumbox_run(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__in_note_block() -> P { P::Func(Rc::new(|a: &[P]| f__in_note_block(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lstparent_dec() -> P { P::Func(Rc::new(|a: &[P]| f__lstparent_dec(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__typparent() -> P { P::Func(Rc::new(|a: &[P]| f__typparent(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__next_content() -> P { P::Func(Rc::new(|a: &[P]| f__next_content(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__tbl_sizes_le() -> P { P::Func(Rc::new(|a: &[P]| f__tbl_sizes_le(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__empty_after() -> P { P::Func(Rc::new(|a: &[P]| f__empty_after(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__angle_tag() -> P { P::Func(Rc::new(|a: &[P]| f__angle_tag(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__bold_run() -> P { P::Func(Rc::new(|a: &[P]| f__bold_run(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lbl_transp() -> P { P::Func(Rc::new(|a: &[P]| f__lbl_transp(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lbl_run() -> P { P::Func(Rc::new(|a: &[P]| f__lbl_run(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__bold_run_numbered() -> P { P::Func(Rc::new(|a: &[P]| f__bold_run_numbered(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__letter_filter() -> P { P::Func(Rc::new(|a: &[P]| f__letter_filter(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__sent_lead_bullet() -> P { P::Func(Rc::new(|a: &[P]| f__sent_lead_bullet(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__blen() -> P { P::Func(Rc::new(|a: &[P]| f__blen(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(3) { Some(x) => x.clone(), None => P::Bool(false) }, match a.get(4) { Some(x) => x.clone(), None => P::Bool(false) }))) }
pub fn fv__bhead_peers() -> P { P::Func(Rc::new(|a: &[P]| f__bhead_peers(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(4).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__bhead_style_ok() -> P { P::Func(Rc::new(|a: &[P]| f__bhead_style_ok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(3) { Some(x) => x.clone(), None => P::None }))) }
pub fn fv__body_font() -> P { P::Func(Rc::new(|a: &[P]| f__body_font(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__script_of() -> P { P::Func(Rc::new(|a: &[P]| f__script_of(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__script_flip() -> P { P::Func(Rc::new(|a: &[P]| f__script_flip(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__fill_lum() -> P { P::Func(Rc::new(|a: &[P]| f__fill_lum(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__luma601() -> P { P::Func(Rc::new(|a: &[P]| f__luma601(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__band_visible() -> P { P::Func(Rc::new(|a: &[P]| f__band_visible(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__banner_bold() -> P { P::Func(Rc::new(|a: &[P]| f__banner_bold(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__bold_band() -> P { P::Func(Rc::new(|a: &[P]| f__bold_band(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(4).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__shade_banner() -> P { P::Func(Rc::new(|a: &[P]| f__shade_banner(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(4).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__edge_trim() -> P { P::Func(Rc::new(|a: &[P]| f__edge_trim(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(3) { Some(x) => x.clone(), None => P::Bool(false) }))) }
pub fn fv__rulea_titleok() -> P { P::Func(Rc::new(|a: &[P]| f__rulea_titleok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__rulea_peel() -> P { P::Func(Rc::new(|a: &[P]| f__rulea_peel(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lift_head_rows() -> P { P::Func(Rc::new(|a: &[P]| f__lift_head_rows(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__row_flat() -> P { P::Func(Rc::new(|a: &[P]| f__row_flat(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__compact_cols() -> P { P::Func(Rc::new(|a: &[P]| f__compact_cols(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(1) { Some(x) => x.clone(), None => P::Bool(false) }))) }
pub fn fv__gap_split() -> P { P::Func(Rc::new(|a: &[P]| f__gap_split(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lift_prose_rows() -> P { P::Func(Rc::new(|a: &[P]| f__lift_prose_rows(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__t0ok() -> P { P::Func(Rc::new(|a: &[P]| f__t0ok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(4).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lift_title_rows() -> P { P::Func(Rc::new(|a: &[P]| f__lift_title_rows(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__merge_number_only() -> P { P::Func(Rc::new(|a: &[P]| f__merge_number_only(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_split_item_lines() -> P { P::Func(Rc::new(|a: &[P]| f_split_item_lines(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lift_lead_title() -> P { P::Func(Rc::new(|a: &[P]| f__lift_lead_title(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__cell_key() -> P { P::Func(Rc::new(|a: &[P]| f__cell_key(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__tab_cont() -> P { P::Func(Rc::new(|a: &[P]| f__tab_cont(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hwp_onepage_hf() -> P { P::Func(Rc::new(|a: &[P]| f__hwp_onepage_hf(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__stamp_srcrows() -> P { P::Func(Rc::new(|a: &[P]| f__stamp_srcrows(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_infer() -> P { P::Func(Rc::new(|a: &[P]| f_infer(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(1) { Some(x) => x.clone(), None => P::None }))) }
pub fn fv__same_circ_series() -> P { P::Func(Rc::new(|a: &[P]| f__same_circ_series(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__circsent_depth() -> P { P::Func(Rc::new(|a: &[P]| f__circsent_depth(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__r151_kid() -> P { P::Func(Rc::new(|a: &[P]| f__r151_kid(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lone_arrows() -> P { P::Func(Rc::new(|a: &[P]| f__lone_arrows(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__epub_nothead() -> P { P::Func(Rc::new(|a: &[P]| f__epub_nothead(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__hw_closing() -> P { P::Func(Rc::new(|a: &[P]| f__hw_closing(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__demote_masthead() -> P { P::Func(Rc::new(|a: &[P]| f__demote_masthead(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__assign_levels() -> P { P::Func(Rc::new(|a: &[P]| f__assign_levels(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__marker_kind() -> P { P::Func(Rc::new(|a: &[P]| f__marker_kind(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__is_item_text() -> P { P::Func(Rc::new(|a: &[P]| f__is_item_text(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__note_after_item() -> P { P::Func(Rc::new(|a: &[P]| f__note_after_item(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(2) { Some(x) => x.clone(), None => P::Bool(false) }))) }
pub fn fv__note_between() -> P { P::Func(Rc::new(|a: &[P]| f__note_between(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__doc_bullet_ranks() -> P { P::Func(Rc::new(|a: &[P]| f__doc_bullet_ranks(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__dash_ok() -> P { P::Func(Rc::new(|a: &[P]| f__dash_ok(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lists() -> P { P::Func(Rc::new(|a: &[P]| f__lists(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__captions() -> P { P::Func(Rc::new(|a: &[P]| f__captions(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__blocks_lists() -> P { P::Func(Rc::new(|a: &[P]| f__blocks_lists(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_resolve_markfn() -> P { P::Func(Rc::new(|a: &[P]| f_resolve_markfn(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_sup_wrap() -> P { P::Func(Rc::new(|a: &[P]| f_sup_wrap(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__walk_strings() -> P { P::Func(Rc::new(|a: &[P]| f__walk_strings(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__paras_in_order() -> P { P::Func(Rc::new(|a: &[P]| f__paras_in_order(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, match a.get(1) { Some(x) => x.clone(), None => P::Bool(false) }))) }
pub fn fv__unit_sup() -> P { P::Func(Rc::new(|a: &[P]| f__unit_sup(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?, a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv__lift_table_notes() -> P { P::Func(Rc::new(|a: &[P]| f__lift_table_notes(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub fn fv_resolve_pseudofn() -> P { P::Func(Rc::new(|a: &[P]| f_resolve_pseudofn(a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?))) }
pub const FN_NAMES: &[&str] = &["_hwx_bandlabel", "_hwx_catrow", "_hwx_firsttitle", "t2p_ok", "org_line", "_hf_row", "_hf_fieldrow", "_peel_tight", "_hf_runs", "_hconv_env", "hconv", "_tocref_ids", "page_cut_keep", "num_family", "_iter_paras", "body_style", "_join_cells", "_cell_text", "_hwx_src", "merge_invisible_columns", "_cell_full", "_fig_only", "merge_band_row", "merge_invisible_cells", "_inv_row_loop", "merge_invisible_rows", "marker_column_list", "_tab_cell", "_tab_score", "tab_tables", "toc_table_lines", "_merge_label_row", "_title_row_ok", "_hwp_titlecell", "_hwp_titletab", "_hwp_artsplit", "_hwp_artundo", "_hwp_titlesplit", "_hwp_mastlabel", "_hwp_embargo", "_despace", "_hwp_closers", "_hwp_brktab", "degen_tables", "_form_like", "_has_content", "_tph_ok", "_ulsub_ok", "_secdot", "_is_heading_text", "_auth_ok", "_outkv2_ok", "_next_is_table", "_arrow_led", "_bhead_kv", "_label_colon", "_kv_nested", "_seq", "_letter_spaced", "_opening_pair", "_lax_pair_ok", "_merge_title_lines", "_bullet_ranks", "_count_norm", "_count_norm0", "_att_divider", "_att_listcont", "_toc_group", "_sumbox_run", "_in_note_block", "_lstparent_dec", "_typparent", "_next_content", "_tbl_sizes_le", "_empty_after", "_angle_tag", "_bold_run", "_lbl_transp", "_lbl_run", "_bold_run_numbered", "_letter_filter", "_sent_lead_bullet", "_blen", "_bhead_peers", "_bhead_style_ok", "_body_font", "_script_of", "_script_flip", "_fill_lum", "_luma601", "_band_visible", "_banner_bold", "_bold_band", "_shade_banner", "_edge_trim", "_rulea_titleok", "_rulea_peel", "_lift_head_rows", "_row_flat", "_compact_cols", "_gap_split", "_lift_prose_rows", "_t0ok", "_lift_title_rows", "_merge_number_only", "split_item_lines", "_lift_lead_title", "_cell_key", "_tab_cont", "_hwp_onepage_hf", "_stamp_srcrows", "infer", "_same_circ_series", "_circsent_depth", "_r151_kid", "_lone_arrows", "_epub_nothead", "_hw_closing", "_demote_masthead", "_assign_levels", "_marker_kind", "_is_item_text", "_note_after_item", "_note_between", "_doc_bullet_ranks", "_dash_ok", "_lists", "_captions", "_blocks_lists", "resolve_markfn", "sup_wrap", "_may_have_char", "_walk_strings", "_paras_in_order", "_unit_sup", "_lift_table_notes", "resolve_pseudofn"];
pub fn f__hwx_bandlabel(mut v_txt: P) -> R<P> {
let mut v_core = P::Unb;
let mut v_flat = P::Unb;
let mut v_t = P::Unb;
v_t = m_strip(&(rx_sub(glr(29), &k(0), &{ let b1x0 = v_txt.clone(); if !truthy(&b1x0) { k(1) } else { b1x0 } }, None)?), 3)?;
v_core = m_strip(&(rx_sub(glr(29), &k(0), &rx_sub(glr(30), &k(0), &rd(&v_t)?, None)?, None)?), 3)?;
v_flat = meth(chk(&v_core)?, "replace", &[k(0), k(1)], &[])?;
if (truthy(chk(&v_flat)?) && eq(&(getitem(chk(&v_t)?, &P::Int(0))?), &(k(2)))? && le(&(P::Int(len(&(rx_sub(glr(31), &k(1), &rd(&v_t)?, None)?))?)), &(P::Int(40)))? && !(truthy(&(m_rx(glr(249), 1, &rd(&v_t)?)?)))) {
return Ok(P::Bool(true));
}
if (!(truthy(chk(&v_flat)?)) || truthy(&(m_rx(glr(32), 1, &rd(&v_t)?)?)) || truthy(&(m_rx(glr(249), 1, &rd(&v_core)?)?)) || contains(&(k(3)), &(getitem(chk(&v_core)?, &P::Int(0))?))?) {
return Ok(P::Bool(false));
}
if (truthy(&(m_rx(glr(33), 2, &rd(&v_core)?)?)) && ge(&(P::Int(len(chk(&v_flat)?)?)), &(P::Int(3)))?) {
return Ok(P::Bool(true));
}
return Ok(P::Bool(le(&(P::Int(len(chk(&v_flat)?)?)), &(P::Int(8)))?));
Ok(P::None)
}

pub fn f__hwx_catrow(mut v_txt: P) -> R<P> {
let mut v_core = P::Unb;
let mut v_t = P::Unb;
v_t = m_strip(&(rx_sub(glr(29), &k(0), &{ let b2x0 = v_txt.clone(); if !truthy(&b2x0) { k(1) } else { b2x0 } }, None)?), 3)?;
if (!(truthy(chk(&v_t)?)) || gt(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(120)))? || !(truthy(&(m_rx(glr(274), 0, &rd(&v_t)?)?))) || truthy(&(m_rx(glr(35), 1, &rd(&v_t)?)?))) {
return Ok(P::Bool(false));
}
v_core = m_strip(&(rx_sub(glr(29), &k(0), &rx_sub(glr(30), &k(0), &rd(&v_t)?, None)?, None)?), 3)?;
return Ok(P::Bool(!((truthy(&(m_rx(glr(249), 1, &rd(&v_t)?)?)) || truthy(&(m_rx(glr(249), 1, &rd(&v_core)?)?)) || truthy(&(m_rx(glr(36), 1, &rd(&v_t)?)?))))));
Ok(P::None)
}

pub fn f__hwx_firsttitle(mut v_txt: P) -> R<P> {
let mut v_flat = P::Unb;
let mut v_t = P::Unb;
v_t = m_strip(&(rx_sub(glr(29), &k(0), &{ let b3x0 = v_txt.clone(); if !truthy(&b3x0) { k(1) } else { b3x0 } }, None)?), 3)?;
if !(({ let c4 = P::Int(2); let c5 = P::Int(len(chk(&v_t)?)?); if le(&c4, &c5)? { let c6 = P::Int(50); le(&c5, &c6)? } else { false } } && truthy(&(f__rulea_titleok(rd(&v_t)?)?)) && !(truthy(&(m_rx(glr(249), 1, &rd(&v_t)?)?))) && !contains(&(k(4)), &(getitem(chk(&v_t)?, &P::Int(0))?))?)) {
return Ok(P::Bool(false));
}
v_flat = rx_sub(glr(29), &k(1), &rx_sub(glr(37), &k(0), &rd(&v_t)?, None)?, None)?;
return Ok(P::Bool((truthy(&(m_rx(glr(38), 1, &rd(&v_flat)?)?)) || truthy(&(m_rx(glr(39), 1, &rd(&v_flat)?)?)))));
Ok(P::None)
}

pub fn f_t2p_ok(mut v_ta: P, mut v_tb: P) -> R<P> {
let a9 = tup(vec![m_strip(&({ let b7x0 = v_ta.clone(); if !truthy(&b7x0) { k(1) } else { b7x0 } }), 3)?, m_strip(&({ let b8x0 = v_tb.clone(); if !truthy(&b8x0) { k(1) } else { b8x0 } }), 3)?]);
let u10 = unpack(&a9.clone(), 2)?;
v_ta = u10[0].clone();
v_tb = u10[1].clone();
if (!(truthy(&v_ta)) || !(truthy(&v_tb)) || truthy(&(m_rx(glr(40), 1, &add(&v_ta, &v_tb)?)?))) {
return Ok(P::Bool(false));
}
if (truthy(&(m_rx(glr(41), 1, &v_ta.clone())?)) || truthy(&(m_rx(glr(42), 1, &v_ta.clone())?))) {
return Ok(P::Bool(false));
}
if (truthy(&(m_rx(glr(42), 1, &v_tb.clone())?)) || truthy(&(m_rx(glr(43), 1, &v_tb.clone())?))) {
return Ok(P::Bool(false));
}
if truthy(&(m_rx(glr(44), 0, &v_tb.clone())?)) {
return Ok(P::Bool(false));
}
return Ok(P::Bool(true));
Ok(P::None)
}

pub fn f_org_line(mut v_ta: P, mut v_tb: P) -> R<P> {
let a13 = tup(vec![m_strip(&({ let b11x0 = v_ta.clone(); if !truthy(&b11x0) { k(1) } else { b11x0 } }), 3)?, m_strip(&({ let b12x0 = v_tb.clone(); if !truthy(&b12x0) { k(1) } else { b12x0 } }), 3)?]);
let u14 = unpack(&a13.clone(), 2)?;
v_ta = u14[0].clone();
v_tb = u14[1].clone();
if (!(truthy(&v_ta)) || contains(&v_ta, &(k(5)))? || gt(&(P::Int(len(&v_ta)?)), &(P::Int(40)))? || truthy(&(m_rx(glr(40), 1, &v_ta.clone())?))) {
return Ok(P::Bool(false));
}
if (gt(&(P::Int(len(&(meth(&v_ta, "split", &[], &[])?))?)), &(P::Int(5)))? || truthy(&(m_rx(glr(45), 1, &v_ta.clone())?)) || truthy(&(m_rx(glr(46), 0, &v_ta.clone())?))) {
return Ok(P::Bool(false));
}
return Ok({ let b15x0 = P::Bool(!(truthy(&v_tb))); if !truthy(&b15x0) { P::Bool(gt(&(P::Int(len(&v_tb)?)), &(add(&(P::Int(len(&v_ta)?)), &(P::Int(8)))?))?) } else { b15x0 } });
Ok(P::None)
}

pub fn f__hf_row(mut v_row: P) -> R<P> {
let mut v_c = P::Unb;
let mut v_c0t = P::Unb;
let mut v_first = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c1 = P::Unb;
let mut v_n = P::Unb;
let mut v_t = P::Unb;
let mut v_ts = P::Unb;
v_ts = list(vec![]);
v_first = P::None;
v_n = P::Int(0);
v_c0t = k(1);
{ let mut it16 = mkiter(&v_row.clone())?; while let Some(x17) = it16.next() {
v_c = x17;
if !(truthy(&(f__has_content(rd(&v_c)?)?))) {
continue;
}
v_n = iadd(&rd(&v_n)?, &P::Int(1))?;
if eq(chk(&v_n)?, &(P::Int(1)))? {
v_c0t = m_strip(&(meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l18: {
{ let mut it19 = mkiter(&m_get_s(chk(&v_c)?, "kids", Some(list(vec![])))?)?; while let Some(x20) = it19.next() {
v_k__c1 = x20;
if eq(&(getitem_s(chk(&v_k__c1)?, "t")?), &(k(6)))? {
__o.push(m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_k__c1)?, "text", Some(k(1)))?, None)?), 3)?);
}
} }
}
list(__o) }], &[])?), 3)?;
}
{ let mut it21 = mkiter(&m_get_s(chk(&v_c)?, "kids", Some(list(vec![])))?)?; while let Some(x22) = it21.next() {
v_k = x22;
if (!eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(6)))? || truthy(&(m_get_s(chk(&v_k)?, "outline", None)?)) || truthy(&(m_get_s(chk(&v_k)?, "_tocref", None)?)) || truthy(&(m_rx(glr(335), 1, &{ let b23x0 = m_get_s(&({ let b24x0 = m_get_s(chk(&v_k)?, "pinfo", None)?; if !truthy(&b24x0) { dict_from(vec![])? } else { b24x0 } }), "style_name", None)?; if !truthy(&b23x0) { k(1) } else { b23x0 } })?))) {
return Ok(tup(vec![k(1), rd(&v_n)?, P::Bool(false), P::None, k(1)]));
}
v_t = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_k)?, "text", Some(k(1)))?, None)?), 3)?;
if truthy(chk(&v_t)?) {
let _ = m_append(chk(&v_ts)?, rd(&v_t)?)?;
if is_none(chk(&v_first)?) {
v_first = rd(&v_k)?;
}
}
} }
} }
return Ok(tup(vec![meth(&(k(0)), "join", &[rd(&v_ts)?], &[])?, rd(&v_n)?, P::Bool(true), rd(&v_first)?, rd(&v_c0t)?]));
Ok(P::None)
}

pub fn f__hf_fieldrow(mut v_row: P) -> R<P> {
let mut v_c__c2 = P::Unb;
let mut v_c__c3 = P::Unb;
let mut v_c__c4 = P::Unb;
if lt(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l25: {
{ let mut it26 = mkiter(&v_row.clone())?; while let Some(x27) = it26.next() {
v_c__c2 = x27;
if truthy(&(f__has_content(rd(&v_c__c2)?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(2)))? {
return Ok(P::Bool(false));
}
return Ok({ let b28x0 = { let mut __r = false;
'l29: {
{ let mut it30 = mkiter(&v_row.clone())?; while let Some(x31) = it30.next() {
v_c__c3 = x31;
if !(truthy(&(f__has_content(rd(&v_c__c3)?)?))) { __r = true; break 'l29; }
} }
}
P::Bool(__r) }; if !truthy(&b28x0) { { let mut __r = false;
'l32: {
{ let mut it33 = mkiter(&v_row.clone())?; while let Some(x34) = it33.next() {
v_c__c4 = x34;
if gt(&(getitem_s(chk(&v_c__c4)?, "rs")?), &(P::Int(1)))? { __r = true; break 'l32; }
} }
}
P::Bool(__r) } } else { b28x0 } });
Ok(P::None)
}

pub fn f__peel_tight(mut v_ps: P) -> R<P> {
let mut v_out = P::Unb;
let mut v_q = P::Unb;
v_out = list(vec![]);
{ let mut it35 = mkiter(&v_ps.clone())?; while let Some(x36) = it35.next() {
v_q = x36;
if (truthy(chk(&v_out)?) && !(truthy(&(m_get_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "_rulea_h", None)?))) && truthy(&(m_rx(glr(282), 0, &m_get_s(chk(&v_q)?, "text", Some(k(1)))?)?)) && truthy(&(m_rx(glr(282), 0, &m_get_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "text", Some(k(1)))?)?))) {
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(chk(&v_q)?)?; setitem_s(&__d, "_tight", P::Bool(true))?; __d })?;
} else {
let _ = m_append(chk(&v_out)?, rd(&v_q)?)?;
}
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__hf_runs(mut v_rows: P, mut v_nc: P) -> R<P> {
let c_rows = Rc::new(RefCell::new(v_rows.clone()));
let mut v__fl = P::Unb;
let mut v_c = P::Unb;
let mut v_c0t = P::Unb;
let mut v_c__c6 = P::Unb;
let mut v_c__c7 = P::Unb;
let mut v_c__c8 = P::Unb;
let mut v_fp = P::Unb;
let mut v_full = P::Unb;
let mut v_good = P::Unb;
let mut v_i = P::Unb;
let mut v_idx = P::Unb;
let mut v_info = P::Unb;
let mut v_j = P::Unb;
let mut v_k = P::Unb;
let mut v_lead = P::Unb;
let mut v_ln = P::Unb;
let mut v_mk = P::Unb;
let mut v_n = P::Unb;
let mut v_ok = P::Unb;
let mut v_ps = P::Unb;
let mut v_q = P::Unb;
let mut v_r2__c8 = P::Unb;
let mut v_res = P::Unb;
let mut v_ri = P::Unb;
let mut v_row = P::Unb;
let mut v_spans = P::Unb;
let mut v_t = P::Unb;
let mut v_tail = P::Unb;
let mut v_title_done = P::Unb;
let mut v_x = P::Unb;
let mut v_x__c10 = P::Unb;
let mut v_x__c11 = P::Unb;
let mut v_x__c12 = P::Unb;
let mut v_x__c9 = P::Unb;
let mut v_y__c13 = P::Unb;
v_n = P::Int(len(&(cget(&c_rows)?))?);
if (lt(chk(&v_n)?, &(P::Int(2)))? || lt(&v_nc, &(P::Int(2)))?) {
return Ok(dict_from(vec![])?);
}
v_spans = { let c_rows = c_rows.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_ri = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_c__c5 = P::Unb;
let mut v_r2__c5 = P::Unb;
Ok({ let mut __r = false;
'l37: {
{ let mut it38 = mkiter(&cget(&c_rows)?)?; while let Some(x39) = it38.next() {
v_r2__c5 = x39;
{ let mut it40 = mkiter(&rd(&v_r2__c5)?)?; while let Some(x41) = it40.next() {
v_c__c5 = x41;
if { let c42 = getitem_s(chk(&v_c__c5)?, "r")?; let c43 = v_ri.clone(); if lt(&c42, &c43)? { let c44 = add(&(getitem_s(chk(&v_c__c5)?, "r")?), &(getitem_s(chk(&v_c__c5)?, "rs")?))?; lt(&c43, &c44)? } else { false } } { __r = true; break 'l37; }
} }
} }
}
P::Bool(__r) })
})) };
v_info = list(vec![]);
{ let mut it45 = mkiter(&cget(&c_rows)?)?; let mut cn47: i64 = 0; while let Some(x46) = it45.next() {
v_ri = P::Int(cn47);
v_row = x46;
cn47 += 1;
let a48 = f__hf_row(rd(&v_row)?)?;
let u49 = unpack(&a48.clone(), 5)?;
v_t = u49[0].clone();
v_k = u49[1].clone();
v_ok = u49[2].clone();
v_fp = u49[3].clone();
v_c0t = u49[4].clone();
v_good = { let b50x0 = rd(&v_ok)?; if truthy(&b50x0) { let b50x1 = P::Bool({ let c51 = P::Int(1); let c52 = rd(&v_k)?; if le(&c51, &c52)? { let c53 = P::Int(2); le(&c52, &c53)? } else { false } }); if truthy(&b50x1) { let b50x2 = { let b54x0 = P::Bool(ge(&v_nc, &(P::Int(3)))?); if !truthy(&b54x0) { { let b55x0 = P::Bool(eq(chk(&v_k)?, &(P::Int(1)))?); if truthy(&b55x0) { P::Bool(ge(&(getitem_s(&(getitem(&({ let mut __o: Vec<P> = Vec::new();
'l56: {
{ let mut it57 = mkiter(&rd(&v_row)?)?; while let Some(x58) = it57.next() {
v_c__c6 = x58;
if truthy(&(f__has_content(rd(&v_c__c6)?)?)) {
__o.push(rd(&v_c__c6)?);
}
} }
}
list(__o) }), &P::Int(0))?), "cs")?), &v_nc)?) } else { b55x0 } } } else { b54x0 } }; if truthy(&b50x2) { let b50x3 = P::Bool(!is_none(chk(&v_fp)?)); if truthy(&b50x3) { let b50x4 = { let mut __r = true;
'l59: {
{ let mut it60 = mkiter(&rd(&v_row)?)?; while let Some(x61) = it60.next() {
v_c__c7 = x61;
if !(eq(&(getitem_s(chk(&v_c__c7)?, "rs")?), &(P::Int(1)))?) { __r = false; break 'l59; }
} }
}
P::Bool(__r) }; if truthy(&b50x4) { let b50x5 = P::Bool(!(truthy(&(call(&rd(&v_spans)?, &[rd(&v_ri)?])?)))); if truthy(&b50x5) { P::Bool(!(truthy(&({ let mut __r = false;
'l62: {
{ let mut it63 = mkiter(&cget(&c_rows)?)?; while let Some(x64) = it63.next() {
v_r2__c8 = x64;
{ let mut it65 = mkiter(&rd(&v_r2__c8)?)?; while let Some(x66) = it65.next() {
v_c__c8 = x66;
if ({ let c67 = getitem_s(chk(&v_c__c8)?, "r")?; let c68 = rd(&v_ri)?; if le(&c67, &c68)? { let c69 = add(&(getitem_s(chk(&v_c__c8)?, "r")?), &(getitem_s(chk(&v_c__c8)?, "rs")?))?; lt(&c68, &c69)? } else { false } } && !eq(&(getitem_s(chk(&v_c__c8)?, "r")?), chk(&v_ri)?)?) { __r = true; break 'l62; }
} }
} }
}
P::Bool(__r) })))) } else { b50x5 } } else { b50x4 } } else { b50x3 } } else { b50x2 } } else { b50x1 } } else { b50x0 } };
let _ = m_append(chk(&v_info)?, tup(vec![rd(&v_t)?, rd(&v_k)?, rd(&v_good)?, rd(&v_fp)?, rd(&v_row)?, rd(&v_c0t)?]))?;
} }
v_lead = list(vec![]);
v_i = P::Int(0);
v_title_done = P::Bool(false);
while lt(chk(&v_i)?, chk(&v_n)?)? {
let a70 = getitem(chk(&v_info)?, &rd(&v_i)?)?;
let u71 = unpack(&a70.clone(), 6)?;
v_t = u71[0].clone();
v_k = u71[1].clone();
v_good = u71[2].clone();
v_fp = u71[3].clone();
v_row = u71[4].clone();
v_c0t = u71[5].clone();
if !(truthy(chk(&v_good)?)) {
break;
}
v_c = if truthy(&(m_rx(glr(278), 0, &rd(&v_t)?)?)) { k(7) } else { if truthy(&(m_rx(glr(279), 0, &rd(&v_t)?)?)) { k(8) } else { P::None } };
if (is_none(chk(&v_c)?) && !(truthy(chk(&v_title_done)?)) && truthy(&({ let mut __r = true;
'l72: {
{ let mut it73 = mkiter(&rd(&v_lead)?)?; while let Some(x74) = it73.next() {
v_x__c9 = x74;
if !((eq(chk(&v_x__c9)?, &(k(7)))? || eq(chk(&v_x__c9)?, &(k(8)))?)) { __r = false; break 'l72; }
} }
}
P::Bool(__r) }))) {
v_full = { let b75x0 = P::Bool(eq(chk(&v_k)?, &(P::Int(1)))?); if truthy(&b75x0) { let b75x1 = P::Bool(eq(&(P::Int(len(chk(&v_row)?)?)), &(P::Int(1)))?); if truthy(&b75x1) { P::Bool(ge(&(getitem_s(&(getitem(&({ let mut __o: Vec<P> = Vec::new();
'l76: {
{ let mut it77 = mkiter(&rd(&v_row)?)?; while let Some(x78) = it77.next() {
v_x__c10 = x78;
if truthy(&(f__has_content(rd(&v_x__c10)?)?)) {
__o.push(rd(&v_x__c10)?);
}
} }
}
list(__o) }), &P::Int(0))?), "cs")?), &v_nc)?) } else { b75x1 } } else { b75x0 } };
if (truthy(chk(&v_full)?) && ge(&v_nc, &(P::Int(3)))? && le(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(60)))? && !(truthy(&(m_rx(glr(281), 0, &rd(&v_t)?)?))) && !(truthy(&(m_rx(glr(55), 0, &rd(&v_t)?)?))) && !(truthy(&(m_rx(glr(280), 1, &rd(&v_t)?)?))) && !(truthy(&(m_startswith(chk(&v_t)?, &k(9), false)?))) && ge(chk(&v_n)?, &(P::Int(3)))? && lt(&(add(chk(&v_i)?, &(P::Int(1)))?), chk(&v_n)?)? && ge(&(getitem(&(getitem(chk(&v_info)?, &add(chk(&v_i)?, &(P::Int(1)))?)?), &P::Int(1))?), &(P::Int(2)))? && !(truthy(&(f__hf_fieldrow(getitem(&(cget(&c_rows)?), &add(chk(&v_i)?, &(P::Int(1)))?)?)?)))) {
v_c = k(10);
}
}
if is_none(chk(&v_c)?) {
break;
}
if eq(chk(&v_c)?, &(k(10)))? {
v_title_done = P::Bool(true);
}
let _ = m_append(chk(&v_lead)?, rd(&v_c)?)?;
v_i = iadd(&rd(&v_i)?, &P::Int(1))?;
}
v_j = sub(chk(&v_n)?, &(P::Int(1)))?;
v_tail = list(vec![]);
while ge(chk(&v_j)?, chk(&v_i)?)? {
let a79 = getitem(chk(&v_info)?, &rd(&v_j)?)?;
let u80 = unpack(&a79.clone(), 6)?;
v_t = u80[0].clone();
v_k = u80[1].clone();
v_good = u80[2].clone();
v_fp = u80[3].clone();
v_row = u80[4].clone();
v_c0t = u80[5].clone();
if !(truthy(chk(&v_good)?)) {
break;
}
if truthy(&(m_rx(glr(279), 0, &rd(&v_t)?)?)) {
v_c = k(8);
} else {
if truthy(&(m_rx(glr(56), 0, &rd(&v_t)?)?)) {
v_c = P::None;
} else {
if truthy(&(m_rx(glr(277), 1, &rd(&v_t)?)?)) {
v_c = k(11);
} else {
if truthy(&(m_rx(glr(276), 1, &rd(&v_t)?)?)) {
v_c = k(12);
} else {
if (truthy(&(m_rx(glr(275), 1, &rd(&v_t)?)?)) && (eq(chk(&v_k)?, &(P::Int(1)))? || (ge(&v_nc, &(P::Int(3)))? && truthy(&(m_rx(glr(275), 1, &rd(&v_c0t)?)?))))) {
v_c = k(13);
} else {
if (eq(chk(&v_k)?, &(P::Int(1)))? && truthy(&(m_rx(glr(280), 1, &rd(&v_t)?)?)) && gt(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(12)))?) {
v_c = k(14);
} else {
v_c = P::None;
}
}
}
}
}
}
if is_none(chk(&v_c)?) {
break;
}
let _ = m_append(chk(&v_tail)?, rd(&v_j)?)?;
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
}
v__fl = set_from(vec![])?;
if truthy(&(P::Bool(hconv(&(P::None), "hwxtailfw")?))) {
while ge(chk(&v_j)?, chk(&v_i)?)? {
let a81 = getitem(chk(&v_info)?, &rd(&v_j)?)?;
let u82 = unpack(&a81.clone(), 6)?;
v_t = u82[0].clone();
v_k = u82[1].clone();
v_good = u82[2].clone();
v_fp = u82[3].clone();
v_row = u82[4].clone();
v_c0t = u82[5].clone();
if (truthy(chk(&v_good)?) && eq(chk(&v_k)?, &(P::Int(1)))? && eq(&(P::Int(len(chk(&v_row)?)?)), &(P::Int(1)))? && ge(&(getitem_s(&(getitem(&({ let mut __o: Vec<P> = Vec::new();
'l83: {
{ let mut it84 = mkiter(&rd(&v_row)?)?; while let Some(x85) = it84.next() {
v_x__c11 = x85;
if truthy(&(f__has_content(rd(&v_x__c11)?)?)) {
__o.push(rd(&v_x__c11)?);
}
} }
}
list(__o) }), &P::Int(0))?), "cs")?), &v_nc)? && !(truthy(&(m_rx(glr(56), 0, &rd(&v_t)?)?)))) {
let _ = m_append(chk(&v_tail)?, rd(&v_j)?)?;
let _ = meth(chk(&v__fl)?, "add", &[rd(&v_j)?], &[])?;
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
} else {
break;
}
}
}
v_idx = add(&(list(items(&(list(b_range(as_i(&P::Int(0))?, as_i(&P::Int(len(chk(&v_lead)?)?))?, as_i(&P::Int(1))?)?)))?)), chk(&v_tail)?)?;
if ge(&(P::Int(len(chk(&v_idx)?)?)), chk(&v_n)?)? {
return Ok(dict_from(vec![])?);
}
v_res = { let mut __o: Vec<(P, P)> = Vec::new();
'l86: {
{ let mut it87 = mkiter(&rd(&v_idx)?)?; while let Some(x88) = it87.next() {
v_x__c12 = x88;
{ let __k = rd(&v_x__c12)?; let __v = { let __d = b_dict_copy(&(getitem(&(getitem(chk(&v_info)?, &rd(&v_x__c12)?)?), &P::Int(3))?))?; setitem_s(&__d, "text", getitem(&(getitem(chk(&v_info)?, &rd(&v_x__c12)?)?), &P::Int(0))?)?; setitem_s(&__d, "_fwrow", P::Bool(true))?; __d }; __o.push((__k, __v)); }
} }
}
dict_from(__o)? };
{ let mut it89 = mkiter(&rd(&v__fl)?)?; while let Some(x90) = it89.next() {
v_x = x90;
v_ps = list(vec![]);
{ let mut it91 = mkiter(&getitem(&(getitem(chk(&v_info)?, &rd(&v_x)?)?), &P::Int(4))?)?; while let Some(x92) = it91.next() {
v_c = x92;
{ let mut it93 = mkiter(&m_get_s(chk(&v_c)?, "kids", Some(list(vec![])))?)?; while let Some(x94) = it93.next() {
v_k = x94;
if !eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(6)))? {
continue;
}
{ let mut it95 = mkiter(&{ let mut __o: Vec<P> = Vec::new();
'l97: {
{ let mut it98 = mkiter(&meth(glr(57), "split", &[m_get_s(chk(&v_k)?, "text", Some(k(1)))?], &[])?)?; while let Some(x99) = it98.next() {
v_y__c13 = x99;
if truthy(&(m_strip(chk(&v_y__c13)?, 3)?)) {
__o.push(rd(&v_y__c13)?);
}
} }
}
list(__o) })?; while let Some(x96) = it95.next() {
v_ln = x96;
if (truthy(&(P::Bool(hconv(&(P::None), "hwxdash")?))) && truthy(&(m_rx(glr(58), 2, &m_strip(chk(&v_ln)?, 3)?)?))) {
continue;
}
v_q = { let __d = b_dict_copy(chk(&v_k)?)?; setitem_s(&__d, "text", m_strip(chk(&v_ln)?, 3)?)?; setitem_s(&__d, "in_cell", P::Bool(false))?; setitem_s(&__d, "_fwrow", P::Bool(true))?; setitem_s(&__d, "mail_nolist", P::Bool(true))?; __d };
if !is_none(&(m_get_s(chk(&v_q)?, "list", None)?)) {
v_mk = { let b100x0 = m_get_s(&({ let b101x0 = getitem_s(chk(&v_q)?, "list")?; if !truthy(&b101x0) { dict_from(vec![])? } else { b101x0 } }), "marker", None)?; if !truthy(&b100x0) { k(1) } else { b100x0 } };
if (truthy(chk(&v_mk)?) && !(truthy(&(m_startswith(&(getitem_s(chk(&v_q)?, "text")?), &rd(&v_mk)?, true)?)))) {
let a102 = add(&(add(chk(&v_mk)?, &(k(0)))?), &(getitem_s(chk(&v_q)?, "text")?))?;
{ let __vv = a102.clone(); setitem_s(chk(&v_q)?, "text", __vv)?; }
}
let _ = meth(chk(&v_q)?, "pop", &[k(15), P::None], &[])?;
}
let _ = meth(chk(&v_q)?, "pop", &[k(16), P::None], &[])?;
let _ = m_append(chk(&v_ps)?, rd(&v_q)?)?;
} }
} }
} }
if truthy(chk(&v_ps)?) {
let a103 = f__peel_tight(rd(&v_ps)?)?;
{ let __vv = a103.clone(); setitem_s(&(getitem(chk(&v_res)?, &rd(&v_x)?)?), "_ps", __vv)?; }
}
} }
return Ok(rd(&v_res)?);
Ok(P::None)
}

pub fn f__tocref_ids(mut v_seq: P) -> R<P> {
let mut v____c14 = P::Unb;
let mut v_b = P::Unb;
let mut v_b__c14 = P::Unb;
let mut v_b__c15 = P::Unb;
let mut v_b__c16 = P::Unb;
let mut v_flat = P::Unb;
let mut v_hit = P::Unb;
let mut v_i = P::Unb;
let mut v_j = P::Unb;
let mut v_k = P::Unb;
let mut v_key = P::Unb;
let mut v_keys = P::Unb;
let mut v_kk = P::Unb;
let mut v_lines = P::Unb;
let mut v_m = P::Unb;
let mut v_m__c17 = P::Unb;
let mut v_out = P::Unb;
let mut v_q__c19 = P::Unb;
let mut v_q__c20 = P::Unb;
let mut v_t = P::Unb;
let mut v_t__c16 = P::Unb;
let mut v_toc = P::Unb;
let mut v_v__c18 = P::Unb;
v_key = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_t = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
return Ok(meth(&(rx_sub(glr(60), &k(1), &v_t.clone(), None)?), "lower", &[], &[])?);
Ok(P::None)
})) };
v_flat = { let mut __o: Vec<P> = Vec::new();
'l104: {
{ let mut it105 = mkiter(&f__iter_paras(v_seq.clone(), P::Bool(true))?)?; while let Some(x106) = it105.next() {
let u107 = unpack(&x106, 2)?;
v_b__c14 = u107[0].clone();
v____c14 = u107[1].clone();
__o.push(rd(&v_b__c14)?);
} }
}
list(__o) };
v_lines = { let mut __o: Vec<P> = Vec::new();
'l108: {
{ let mut it109 = mkiter(&rd(&v_flat)?)?; while let Some(x110) = it109.next() {
v_b__c15 = x110;
__o.push(tup(vec![m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(chk(&v_b__c15)?, "text", Some(k(1)))?, None)?), 3)?, rd(&v_b__c15)?]));
} }
}
list(__o) };
v_hit = { let mut __o: Vec<P> = Vec::new();
'l111: {
{ let mut it112 = mkiter(&rd(&v_lines)?)?; while let Some(x113) = it112.next() {
let u114 = unpack(&x113, 2)?;
v_t__c16 = u114[0].clone();
v_b__c16 = u114[1].clone();
__o.push(if (truthy(chk(&v_t__c16)?) && !(truthy(&(m_get_s(chk(&v_b__c16)?, "list", None)?)))) { m_rx(glr(284), 0, &rd(&v_t__c16)?)? } else { P::None });
} }
}
list(__o) };
v_toc = dict_from(vec![])?;
v_i = P::Int(0);
while lt(chk(&v_i)?, &(P::Int(len(chk(&v_lines)?)?)))? {
if truthy(&(getitem(chk(&v_hit)?, &rd(&v_i)?)?)) {
v_j = rd(&v_i)?;
while (lt(chk(&v_j)?, &(P::Int(len(chk(&v_lines)?)?)))? && truthy(&(getitem(chk(&v_hit)?, &rd(&v_j)?)?))) {
v_j = iadd(&rd(&v_j)?, &P::Int(1))?;
}
if (ge(&(sub(chk(&v_j)?, chk(&v_i)?)?), &(P::Int(4)))? && ge(&(P::Int(len(&({ let mut __o: Vec<P> = Vec::new();
'l115: {
{ let mut it116 = mkiter(&slice(chk(&v_hit)?, &rd(&v_i)?, &rd(&v_j)?)?)?; while let Some(x117) = it116.next() {
v_m__c17 = x117;
__o.push(b_int(&(m_group1(chk(&v_m__c17)?, Some(&k(17)))?))?);
} }
}
set_from(__o)? }))?)), &(P::Int(3)))?) {
{ let ra120 = as_i(&rd(&v_i)?)?; let rb121 = as_i(&rd(&v_j)?)?; let rc122 = as_i(&P::Int(1))?; if rc122 == 0 { return err("range step"); } let mut it118 = ra120 - rc122;
loop { it118 += rc122; if (rc122 > 0 && it118 >= rb121) || (rc122 < 0 && it118 <= rb121) { break; }
v_k = P::Int(it118);
let a123 = call(&rd(&v_key)?, &[m_group1(&(getitem(chk(&v_hit)?, &rd(&v_k)?)?), Some(&k(18)))?])?;
{ let __vv = a123.clone(); setitem(chk(&v_toc)?, &rd(&v_k)?, __vv)?; }
} }
}
v_i = rd(&v_j)?;
} else {
v_i = iadd(&rd(&v_i)?, &P::Int(1))?;
}
}
if !(truthy(chk(&v_toc)?)) {
return Ok(set_from(vec![])?);
}
v_keys = { let mut __o: Vec<P> = Vec::new();
'l124: {
{ let mut it125 = mkiter(&meth(chk(&v_toc)?, "values", &[], &[])?)?; while let Some(x126) = it125.next() {
v_v__c18 = x126;
if ge(&(P::Int(len(chk(&v_v__c18)?)?)), &(P::Int(4)))? {
__o.push(rd(&v_v__c18)?);
}
} }
}
set_from(__o)? };
v_out = set_from(vec![])?;
{ let mut it127 = mkiter(&rd(&v_lines)?)?; let mut cn129: i64 = 0; while let Some(x128) = it127.next() {
v_k = P::Int(cn129);
let u130 = unpack(&x128, 2)?;
v_t = u130[0].clone();
v_b = u130[1].clone();
cn129 += 1;
if (contains(chk(&v_toc)?, chk(&v_k)?)? || !(truthy(chk(&v_t)?)) || gt(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(150)))? || truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) {
continue;
}
v_m = m_rx(glr(284), 0, &rd(&v_t)?)?;
v_kk = if truthy(chk(&v_m)?) { call(&rd(&v_key)?, &[m_group1(chk(&v_m)?, Some(&k(18)))?])? } else { call(&rd(&v_key)?, &[rd(&v_t)?])? };
if (ge(&(P::Int(len(chk(&v_kk)?)?)), &(P::Int(4)))? && truthy(&({ let mut __r = false;
'l131: {
{ let mut it132 = mkiter(&rd(&v_toc)?)?; while let Some(x133) = it132.next() {
v_q__c19 = x133;
if lt(chk(&v_q__c19)?, chk(&v_k)?)? { __r = true; break 'l131; }
} }
}
P::Bool(__r) })) && (contains(chk(&v_keys)?, chk(&v_kk)?)? || truthy(&({ let mut __r = false;
'l134: {
{ let mut it135 = mkiter(&rd(&v_keys)?)?; while let Some(x136) = it135.next() {
v_q__c20 = x136;
if (eq(&(slice(chk(&v_q__c20)?, &P::None, &P::Int(3))?), &(slice(chk(&v_kk)?, &P::None, &P::Int(3))?))? && ge(&(P::Float(seqmatch_ratio(as_s(&slice(chk(&v_q__c20)?, &P::None, &P::Int(24))?)?, as_s(&slice(chk(&v_kk)?, &P::None, &P::Int(24))?)?)?)), &(P::Float(f64::from_bits(0x3feb333333333333))))?) { __r = true; break 'l134; }
} }
}
P::Bool(__r) })))) {
let _ = meth(chk(&v_out)?, "add", &[id_of(chk(&v_b)?)?], &[])?;
}
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f_page_cut_keep(mut v_grid: P, mut v_cuts: P) -> R<P> {
let c_grid = Rc::new(RefCell::new(v_grid.clone()));
let mut v_above = P::Unb;
let c_band = Rc::new(RefCell::new(P::Unb));
let mut v_g__c22 = P::Unb;
let mut v_k__c27 = P::Unb;
let c_nc = Rc::new(RefCell::new(P::Unb));
let c_odt = Rc::new(RefCell::new(P::Unb));
let mut v_prose_tail = P::Unb;
let mut v_sig = P::Unb;
let mut v_x__c22 = P::Unb;
if !(truthy(&(P::Bool(hconv(&(P::None), "pgmerge")?)))) {
return Ok(list(items(&v_cuts)?));
}
v_sig = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_row = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_c__c21 = P::Unb;
let mut v_x__c21 = P::Unb;
return Ok({ let mut __o: Vec<P> = Vec::new();
'l137: {
{ let mut it138 = mkiter(&v_row.clone())?; while let Some(x139) = it138.next() {
v_c__c21 = x139;
{ let mut it140 = mkiter(&tup(vec![getitem_s(chk(&v_c__c21)?, "c")?, add(&(getitem_s(chk(&v_c__c21)?, "c")?), &(getitem_s(chk(&v_c__c21)?, "cs")?))?]))?; while let Some(x141) = it140.next() {
v_x__c21 = x141;
__o.push(rd(&v_x__c21)?);
} }
} }
}
set_from(__o)? });
Ok(P::None)
})) };
cset(&c_odt, { let b142x0 = P::Bool(hconv(&(P::None), "odtcut")?); if truthy(&b142x0) { P::Bool(eq(&(if truthy(glr(266)) { getitem(glr(266), &P::Int(-1))? } else { getitem(glr(265), &P::Int(0))? }), &(k(19)))?) } else { b142x0 } });
cset(&c_nc, b_minmax({ let mut __o: Vec<P> = Vec::new();
'l143: {
{ let mut it144 = mkiter(&cget(&c_grid)?)?; while let Some(x145) = it144.next() {
v_g__c22 = x145;
{ let mut it146 = mkiter(&rd(&v_g__c22)?)?; while let Some(x147) = it146.next() {
v_x__c22 = x147;
__o.push(add(&(getitem_s(chk(&v_x__c22)?, "c")?), &(getitem_s(chk(&v_x__c22)?, "cs")?))?);
} }
} }
}
__o }, None, Some(&P::Int(0)), true)?);
cset(&c_band, { let c_nc = c_nc.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_row = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
return Ok({ let b148x0 = P::Bool(gt(&(cget(&c_nc)?), &(P::Int(1)))?); if truthy(&b148x0) { let b148x1 = P::Bool(eq(&(P::Int(len(&v_row)?)), &(P::Int(1)))?); if truthy(&b148x1) { P::Bool(ge(&(getitem_s(&(getitem(&v_row, &P::Int(0))?), "cs")?), &(cget(&c_nc)?))?) } else { b148x1 } } else { b148x0 } });
Ok(P::None)
})) });
v_prose_tail = { let c_grid = c_grid.clone(); let c_nc = c_nc.clone(); let c_odt = c_odt.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_c__c24 = P::Unb;
let mut v_c__c26 = P::Unb;
let mut v_row__c23 = P::Unb;
let mut v_row__c25 = P::Unb;
if truthy(&(cget(&c_odt)?)) {
return Ok({ let mut __r = true;
'l149: {
{ let mut it150 = mkiter(&slice(&(cget(&c_grid)?), &v_k.clone(), &P::None)?)?; while let Some(x151) = it150.next() {
v_row__c23 = x151;
if !((le(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l152: {
{ let mut it153 = mkiter(&rd(&v_row__c23)?)?; while let Some(x154) = it153.next() {
v_c__c24 = x154;
if truthy(&(f__has_content(rd(&v_c__c24)?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(1)))? && (eq(&(P::Int(len(chk(&v_row__c23)?)?)), &(P::Int(1)))? || le(&(cget(&c_nc)?), &(P::Int(1)))?))) { __r = false; break 'l149; }
} }
}
P::Bool(__r) });
}
return Ok({ let mut __r = true;
'l155: {
{ let mut it156 = mkiter(&slice(&(cget(&c_grid)?), &v_k.clone(), &P::None)?)?; while let Some(x157) = it156.next() {
v_row__c25 = x157;
if !(le(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l158: {
{ let mut it159 = mkiter(&rd(&v_row__c25)?)?; while let Some(x160) = it159.next() {
v_c__c26 = x160;
if truthy(&(f__has_content(rd(&v_c__c26)?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(1)))?) { __r = false; break 'l155; }
} }
}
P::Bool(__r) });
Ok(P::None)
})) };
v_above = { let c_band = c_band.clone(); let c_grid = c_grid.clone(); let c_odt = c_odt.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_j = P::Unb;
v_j = sub(&v_k, &(P::Int(1)))?;
if truthy(&(cget(&c_odt)?)) {
while (gt(chk(&v_j)?, &(P::Int(0)))? && truthy(&(getitem(&(cget(&c_grid)?), &rd(&v_j)?)?)) && truthy(&(call(&cget(&c_band)?, &[getitem(&(cget(&c_grid)?), &rd(&v_j)?)?])?))) {
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
}
}
return Ok(getitem(&(cget(&c_grid)?), &rd(&v_j)?)?);
Ok(P::None)
})) };
return Ok({ let mut __o: Vec<P> = Vec::new();
'l161: {
{ let mut it162 = mkiter(&v_cuts.clone())?; while let Some(x163) = it162.next() {
v_k__c27 = x163;
if (truthy(&(call(&rd(&v_prose_tail)?, &[rd(&v_k__c27)?])?)) || !((truthy(&(getitem(&(cget(&c_grid)?), &sub(chk(&v_k__c27)?, &(P::Int(1)))?)?)) && truthy(&(getitem(&(cget(&c_grid)?), &rd(&v_k__c27)?)?)) && truthy(&(call(&rd(&v_above)?, &[rd(&v_k__c27)?])?)) && eq(&(call(&rd(&v_sig)?, &[call(&rd(&v_above)?, &[rd(&v_k__c27)?])?])?), &(call(&rd(&v_sig)?, &[getitem(&(cget(&c_grid)?), &rd(&v_k__c27)?)?])?))?))) {
__o.push(rd(&v_k__c27)?);
}
} }
}
list(__o) });
Ok(P::None)
}

pub fn f_num_family(mut v_text: P) -> R<P> {
let mut v_fam = P::Unb;
let mut v_rx = P::Unb;
let mut v_t = P::Unb;
v_t = m_strip(&v_text, 3)?;
{ let mut it164 = mkiter(&if false { rev_slice(glr(254))? } else { gl(254) })?; while let Some(x165) = it164.next() {
let u166 = unpack(&x165, 2)?;
v_fam = u166[0].clone();
v_rx = u166[1].clone();
if truthy(&(m_rx(chk(&v_rx)?, 0, &rd(&v_t)?)?)) {
return Ok(rd(&v_fam)?);
}
} }
return Ok(P::None);
Ok(P::None)
}

pub fn f__iter_paras(mut v_blocks: P, mut v_top: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_c = P::Unb;
let mut v_row = P::Unb;
let mut __out: Vec<P> = Vec::new();
{ let mut it167 = mkiter(&v_blocks.clone())?; while let Some(x168) = it167.next() {
v_b = x168;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? {
__out.push(tup(vec![rd(&v_b)?, v_top.clone()]));
} else {
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
__out.extend(items(&f__iter_paras(getitem_s(chk(&v_b)?, "kids")?, v_top.clone())?)?);
} else {
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? {
{ let mut it169 = mkiter(&getitem_s(chk(&v_b)?, "rows")?)?; while let Some(x170) = it169.next() {
v_row = x170;
{ let mut it171 = mkiter(&rd(&v_row)?)?; while let Some(x172) = it171.next() {
v_c = x172;
__out.extend(items(&f__iter_paras(getitem_s(chk(&v_c)?, "kids")?, P::Bool(false))?)?);
} }
} }
}
}
}
} }
return Ok(list(__out));
}

pub fn f_body_style(mut v_blocks: P) -> R<P> {
let mut v__ = P::Unb;
let mut v__r = P::Unb;
let mut v_b = P::Unb;
let mut v_bold = P::Unb;
let mut v_bold2 = P::Unb;
let mut v_cnt = P::Unb;
let mut v_cnt_top = P::Unb;
let mut v_n = P::Unb;
let mut v_sent = P::Unb;
let mut v_st = P::Unb;
let mut v_sz = P::Unb;
let mut v_sz2 = P::Unb;
let mut v_t = P::Unb;
let mut v_top = P::Unb;
if (!is_none(&(P::None)) && !contains(&(P::None), &(k(22)))?) {
v__r = meth(&(P::None), "body_style", &[v_blocks.clone(), P::Bool(truthy(&(P::Bool(hconv(&(P::None), "bodysent")?))))], &[])?;
if !is_none(chk(&v__r)?) {
return Ok(rd(&v__r)?);
}
}
v_cnt = counter(vec![])?;
v_cnt_top = counter(vec![])?;
{ let mut it173 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x174) = it173.next() {
let u175 = unpack(&x174, 2)?;
v_b = u175[0].clone();
v_top = u175[1].clone();
v_st = { let b176x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b176x0) { dict_from(vec![])? } else { b176x0 } };
if truthy(&(m_get_s(chk(&v_b)?, "_tabnote", None)?)) {
v_top = P::Bool(false);
} else {
if !eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? {
continue;
}
}
v_n = P::Int(len(&(m_strip(&({ let b177x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b177x0) { k(1) } else { b177x0 } }), 3)?))?);
{ let o178 = rd(&v_cnt)?; let k179 = tup(vec![div(&(b_round(&(mul(&(m_get_s(chk(&v_st)?, "size", Some(P::Int(10)))?), &(P::Int(2)))?), None)?), &(P::Int(2)))?, P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)))]); let __cur = getitem(&o178, &k179)?; let __n = iadd(&__cur, &rd(&v_n)?)?; setitem(&o178, &k179, __n)?; }
if truthy(chk(&v_top)?) {
{ let o180 = rd(&v_cnt_top)?; let k181 = tup(vec![div(&(b_round(&(mul(&(m_get_s(chk(&v_st)?, "size", Some(P::Int(10)))?), &(P::Int(2)))?), None)?), &(P::Int(2)))?, P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)))]); let __cur = getitem(&o180, &k181)?; let __n = iadd(&__cur, &rd(&v_n)?)?; setitem(&o180, &k181, __n)?; }
}
} }
if (ge(&(b_sum(&items(&(meth(chk(&v_cnt_top)?, "values", &[], &[])?))?, None)?), &(P::Int(300)))? && ge(&(b_sum(&items(&(meth(chk(&v_cnt_top)?, "values", &[], &[])?))?, None)?), &(mul(&(P::Float(f64::from_bits(0x3fd0000000000000))), &(b_sum(&items(&(meth(chk(&v_cnt)?, "values", &[], &[])?))?, None)?))?))? && truthy(chk(&v_cnt)?) && !eq(&(getitem(&(getitem(&(getitem(&(meth(chk(&v_cnt_top)?, "most_common", &[P::Int(1)], &[])?), &P::Int(0))?), &P::Int(0))?), &P::Int(0))?), &(getitem(&(getitem(&(getitem(&(meth(chk(&v_cnt)?, "most_common", &[P::Int(1)], &[])?), &P::Int(0))?), &P::Int(0))?), &P::Int(0))?))?) {
v_cnt = rd(&v_cnt_top)?;
}
if !(truthy(chk(&v_cnt)?)) {
return Ok(tup(vec![P::Float(f64::from_bits(0x4024000000000000)), P::Bool(false)]));
}
let a182 = getitem(&(meth(chk(&v_cnt)?, "most_common", &[P::Int(1)], &[])?), &P::Int(0))?;
let u183 = unpack(&a182.clone(), 2)?;
let u184 = unpack(&u183[0].clone(), 2)?;
v_sz = u184[0].clone();
v_bold = u184[1].clone();
v__ = u183[1].clone();
if (truthy(chk(&v_bold)?) && truthy(&(P::Bool(hconv(&(P::None), "bodysent")?)))) {
v_sent = counter(vec![])?;
{ let mut it185 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x186) = it185.next() {
let u187 = unpack(&x186, 2)?;
v_b = u187[0].clone();
v_top = u187[1].clone();
if !eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? {
continue;
}
v_t = m_strip(&({ let b188x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b188x0) { k(1) } else { b188x0 } }), 3)?;
if (truthy(chk(&v_t)?) && truthy(&(m_rx(glr(249), 1, &rd(&v_t)?)?))) {
v_st = { let b189x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b189x0) { dict_from(vec![])? } else { b189x0 } };
{ let o190 = rd(&v_sent)?; let k191 = tup(vec![div(&(b_round(&(mul(&(m_get_s(chk(&v_st)?, "size", Some(P::Int(10)))?), &(P::Int(2)))?), None)?), &(P::Int(2)))?, P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)))]); let __cur = getitem(&o190, &k191)?; let __n = iadd(&__cur, &P::Int(len(chk(&v_t)?)?))?; setitem(&o190, &k191, __n)?; }
}
} }
if truthy(chk(&v_sent)?) {
let a192 = getitem(&(meth(chk(&v_sent)?, "most_common", &[P::Int(1)], &[])?), &P::Int(0))?;
let u193 = unpack(&a192.clone(), 2)?;
let u194 = unpack(&u193[0].clone(), 2)?;
v_sz2 = u194[0].clone();
v_bold2 = u194[1].clone();
v__ = u193[1].clone();
if !(truthy(chk(&v_bold2)?)) {
let _ = k(24);
let _ = k(1);
let _ = list(vec![rd(&v_sz)?, rd(&v_bold)?]);
let _ = list(vec![rd(&v_sz2)?, rd(&v_bold2)?]);
return Ok(tup(vec![rd(&v_sz2)?, rd(&v_bold2)?]));
}
}
}
return Ok(tup(vec![rd(&v_sz)?, rd(&v_bold)?]));
Ok(P::None)
}

pub fn f__join_cells(mut v_cells: P) -> R<P> {
let mut v_c__c28 = P::Unb;
let mut v_c__c30 = P::Unb;
let mut v_c__c34 = P::Unb;
let mut v_k__c29 = P::Unb;
let mut v_k__c34 = P::Unb;
let mut v_notes = P::Unb;
let mut v_p0 = P::Unb;
let mut v_p__c31 = P::Unb;
let mut v_p__c32 = P::Unb;
let mut v_p__c33 = P::Unb;
let mut v_parts = P::Unb;
if truthy(&({ let mut __r = true;
'l195: {
{ let mut it196 = mkiter(&v_cells.clone())?; while let Some(x197) = it196.next() {
v_c__c28 = x197;
if !((le(&(P::Int(len(&(getitem_s(chk(&v_c__c28)?, "kids")?))?)), &(P::Int(1)))? && truthy(&({ let mut __r = true;
'l198: {
{ let mut it199 = mkiter(&getitem_s(chk(&v_c__c28)?, "kids")?)?; while let Some(x200) = it199.next() {
v_k__c29 = x200;
if !(eq(&(getitem_s(chk(&v_k__c29)?, "t")?), &(k(6)))?) { __r = false; break 'l198; }
} }
}
P::Bool(__r) })))) { __r = false; break 'l195; }
} }
}
P::Bool(__r) })) {
v_parts = { let mut __o: Vec<P> = Vec::new();
'l201: {
{ let mut it202 = mkiter(&v_cells.clone())?; while let Some(x203) = it202.next() {
v_c__c30 = x203;
if (truthy(&(getitem_s(chk(&v_c__c30)?, "kids")?)) && truthy(&(m_strip(&(m_get_s(&(getitem(&(getitem_s(chk(&v_c__c30)?, "kids")?), &P::Int(0))?), "text", Some(k(1)))?), 3)?))) {
__o.push(getitem(&(getitem_s(chk(&v_c__c30)?, "kids")?), &P::Int(0))?);
}
} }
}
list(__o) };
if !(truthy(chk(&v_parts)?)) {
return Ok(list(vec![]));
}
v_notes = { let mut __o: Vec<P> = Vec::new();
'l204: {
{ let mut it205 = mkiter(&slice(chk(&v_parts)?, &P::Int(1), &P::None)?)?; while let Some(x206) = it205.next() {
v_p__c31 = x206;
if truthy(&(m_rx(glr(270), 0, &getitem_s(chk(&v_p__c31)?, "text")?)?)) {
__o.push(rd(&v_p__c31)?);
}
} }
}
list(__o) };
v_parts = { let mut __o: Vec<P> = Vec::new();
'l207: {
{ let mut it208 = mkiter(&rd(&v_parts)?)?; while let Some(x209) = it208.next() {
v_p__c32 = x209;
if !contains(chk(&v_notes)?, chk(&v_p__c32)?)? {
__o.push(rd(&v_p__c32)?);
}
} }
}
list(__o) };
v_p0 = b_dict_copy(&(getitem(chk(&v_parts)?, &P::Int(0))?))?;
let a213 = meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l210: {
{ let mut it211 = mkiter(&rd(&v_parts)?)?; while let Some(x212) = it211.next() {
v_p__c33 = x212;
__o.push(m_strip(&(getitem_s(chk(&v_p__c33)?, "text")?), 3)?);
} }
}
list(__o) }], &[])?;
{ let __vv = a213.clone(); setitem_s(chk(&v_p0)?, "text", __vv)?; }
return Ok(add(&(list(vec![rd(&v_p0)?])), chk(&v_notes)?)?);
}
return Ok({ let mut __o: Vec<P> = Vec::new();
'l214: {
{ let mut it215 = mkiter(&v_cells.clone())?; while let Some(x216) = it215.next() {
v_c__c34 = x216;
{ let mut it217 = mkiter(&getitem_s(chk(&v_c__c34)?, "kids")?)?; while let Some(x218) = it217.next() {
v_k__c34 = x218;
__o.push(rd(&v_k__c34)?);
} }
} }
}
list(__o) });
Ok(P::None)
}

pub fn f__cell_text(mut v_c: P) -> R<P> {
let mut v_k__c35 = P::Unb;
return Ok(slice(&(meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l219: {
{ let mut it220 = mkiter(&m_get_s(&v_c, "kids", Some(list(vec![])))?)?; while let Some(x221) = it220.next() {
v_k__c35 = x221;
if eq(&(getitem_s(chk(&v_k__c35)?, "t")?), &(k(6)))? {
__o.push(m_get_s(chk(&v_k__c35)?, "text", Some(k(1)))?);
}
} }
}
list(__o) }], &[])?), &P::None, &P::Int(40))?);
Ok(P::None)
}

pub fn f__hwx_src(mut v_sub: P) -> R<P> {
return Ok({ let b222x0 = P::Bool(eq(&(getitem(glr(265), &P::Int(0))?), &(k(25)))?); if truthy(&b222x0) { { let b223x0 = P::Bool(hconv(&(P::None), as_s(&add(&(k(26)), &v_sub)?)?)?); if !truthy(&b223x0) { { let b224x0 = P::Bool(hconv(&(P::None), "hwpxsrcgrid")?); if truthy(&b224x0) { P::Bool(contains(glr(285), &v_sub)?) } else { b224x0 } } } else { b223x0 } } } else { b222x0 } });
Ok(P::None)
}

pub fn f_merge_invisible_columns(mut v_t: P) -> R<P> {
let mut v_L = P::Unb;
let mut v_R = P::Unb;
let mut v_a = P::Unb;
let mut v_b = P::Unb;
let mut v_big = P::Unb;
let mut v_c = P::Unb;
let mut v_c0 = P::Unb;
let mut v_c__c36 = P::Unb;
let mut v_c__c37 = P::Unb;
let mut v_c__c38 = P::Unb;
let mut v_c__c39 = P::Unb;
let mut v_c__c40 = P::Unb;
let mut v_c__c41 = P::Unb;
let mut v_c__c44 = P::Unb;
let mut v_cells = P::Unb;
let mut v_g__c42 = P::Unb;
let mut v_grp = P::Unb;
let mut v_i = P::Unb;
let mut v_j = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c42 = P::Unb;
let mut v_last = P::Unb;
let mut v_nc = P::Unb;
let mut v_newc = P::Unb;
let mut v_nr = P::Unb;
let mut v_occ = P::Unb;
let mut v_ok = P::Unb;
let mut v_out = P::Unb;
let mut v_r = P::Unb;
let mut v_remove = P::Unb;
let mut v_row = P::Unb;
let mut v_row__c36 = P::Unb;
let mut v_rows = P::Unb;
let mut v_seen = P::Unb;
let mut v_sts = P::Unb;
let mut v_x__c43 = P::Unb;
if (!(truthy(&(P::Bool(hconv(&(P::None), "invismerge")?)))) || truthy(&(f__hwx_src(k(27))?))) {
return Ok(v_t.clone());
}
v_cells = { let mut __o: Vec<P> = Vec::new();
'l225: {
{ let mut it226 = mkiter(&getitem_s(&v_t, "rows")?)?; while let Some(x227) = it226.next() {
v_row__c36 = x227;
{ let mut it228 = mkiter(&rd(&v_row__c36)?)?; while let Some(x229) = it228.next() {
v_c__c36 = x229;
__o.push(rd(&v_c__c36)?);
} }
} }
}
list(__o) };
if (!(truthy(chk(&v_cells)?)) || truthy(&({ let mut __r = false;
'l230: {
{ let mut it231 = mkiter(&rd(&v_cells)?)?; while let Some(x232) = it231.next() {
v_c__c37 = x232;
if is_none(&(m_get_s(chk(&v_c__c37)?, "bv", None)?)) { __r = true; break 'l230; }
} }
}
P::Bool(__r) }))) {
return Ok(v_t.clone());
}
v_nc = { let b233x0 = m_get_s(&v_t, "ncols", None)?; if !truthy(&b233x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l234: {
{ let mut it235 = mkiter(&rd(&v_cells)?)?; while let Some(x236) = it235.next() {
v_c__c38 = x236;
__o.push(add(&(getitem_s(chk(&v_c__c38)?, "c")?), &(getitem_s(chk(&v_c__c38)?, "cs")?))?);
} }
}
__o }, None, None, true)? } else { b233x0 } };
if (truthy(&(P::Bool(hconv(&(P::None), "robust86")?))) && truthy(&({ let mut __r = false;
'l237: {
{ let mut it238 = mkiter(&rd(&v_cells)?)?; while let Some(x239) = it238.next() {
v_c__c39 = x239;
if (lt(&(getitem_s(chk(&v_c__c39)?, "c")?), &(P::Int(0)))? || lt(&(getitem_s(chk(&v_c__c39)?, "cs")?), &(P::Int(1)))? || gt(&(add(&(getitem_s(chk(&v_c__c39)?, "c")?), &(getitem_s(chk(&v_c__c39)?, "cs")?))?), chk(&v_nc)?)?) { __r = true; break 'l237; }
} }
}
P::Bool(__r) }))) {
return Ok(v_t.clone());
}
v_nr = P::Int(len(&(getitem_s(&v_t, "rows")?))?);
if lt(chk(&v_nc)?, &(P::Int(2)))? {
return Ok(v_t.clone());
}
v_occ = dict_from(vec![])?;
{ let mut it240 = mkiter(&rd(&v_cells)?)?; while let Some(x241) = it240.next() {
v_c = x241;
{ let ra244 = as_i(&P::Int(0))?; let rb245 = as_i(&getitem_s(chk(&v_c)?, "rs")?)?; let rc246 = as_i(&P::Int(1))?; if rc246 == 0 { return err("range step"); } let mut it242 = ra244 - rc246;
loop { it242 += rc246; if (rc246 > 0 && it242 >= rb245) || (rc246 < 0 && it242 <= rb245) { break; }
v_a = P::Int(it242);
{ let ra249 = as_i(&P::Int(0))?; let rb250 = as_i(&getitem_s(chk(&v_c)?, "cs")?)?; let rc251 = as_i(&P::Int(1))?; if rc251 == 0 { return err("range step"); } let mut it247 = ra249 - rc251;
loop { it247 += rc251; if (rc251 > 0 && it247 >= rb250) || (rc251 < 0 && it247 <= rb250) { break; }
v_b = P::Int(it247);
let a252 = rd(&v_c)?;
{ let __vv = a252.clone(); setitem(chk(&v_occ)?, &tup(vec![add(&(getitem_s(chk(&v_c)?, "r")?), chk(&v_a)?)?, add(&(getitem_s(chk(&v_c)?, "c")?), chk(&v_b)?)?]), __vv)?; }
} }
} }
} }
if !(truthy(&({ let mut __r = false;
'l253: {
{ let mut it254 = mkiter(&rd(&v_cells)?)?; while let Some(x255) = it254.next() {
v_c__c40 = x255;
if truthy(&(P::Bool(b_any(&items(&(getitem_s(chk(&v_c__c40)?, "bv")?))?)))) { __r = true; break 'l253; }
} }
}
P::Bool(__r) }))) {
return Ok(v_t.clone());
}
if !(truthy(&({ let mut __r = false;
'l256: {
{ let mut it257 = mkiter(&rd(&v_cells)?)?; while let Some(x258) = it257.next() {
v_c__c41 = x258;
if (truthy(&(getitem(&(getitem_s(chk(&v_c__c41)?, "bv")?), &P::Int(0))?)) || truthy(&(getitem(&(getitem_s(chk(&v_c__c41)?, "bv")?), &P::Int(1))?))) { __r = true; break 'l256; }
} }
}
P::Bool(__r) }))) {
return Ok(v_t.clone());
}
v_remove = set_from(vec![])?;
{ let ra261 = as_i(&P::Int(1))?; let rb262 = as_i(&rd(&v_nc)?)?; let rc263 = as_i(&P::Int(1))?; if rc263 == 0 { return err("range step"); } let mut it259 = ra261 - rc263;
loop { it259 += rc263; if (rc263 > 0 && it259 >= rb262) || (rc263 < 0 && it259 <= rb262) { break; }
v_j = P::Int(it259);
let a264 = k(28);
let u265 = unpack(&a264.clone(), 2)?;
v_seen = u265[0].clone();
v_ok = u265[1].clone();
{ let ra268 = as_i(&P::Int(0))?; let rb269 = as_i(&rd(&v_nr)?)?; let rc270 = as_i(&P::Int(1))?; if rc270 == 0 { return err("range step"); } let mut it266 = ra268 - rc270;
loop { it266 += rc270; if (rc270 > 0 && it266 >= rb269) || (rc270 < 0 && it266 <= rb269) { break; }
v_r = P::Int(it266);
let a271 = tup(vec![m_get(chk(&v_occ)?, &tup(vec![rd(&v_r)?, sub(chk(&v_j)?, &(P::Int(1)))?]), None)?, m_get(chk(&v_occ)?, &tup(vec![rd(&v_r)?, rd(&v_j)?]), None)?]);
let u272 = unpack(&a271.clone(), 2)?;
v_L = u272[0].clone();
v_R = u272[1].clone();
if (is_none(chk(&v_L)?) || is_none(chk(&v_R)?) || is(chk(&v_L)?, chk(&v_R)?)) {
continue;
}
v_seen = P::Bool(true);
if (truthy(&(getitem(&(getitem_s(chk(&v_L)?, "bv")?), &P::Int(1))?)) || truthy(&(getitem(&(getitem_s(chk(&v_R)?, "bv")?), &P::Int(0))?)) || !eq(&(getitem_s(chk(&v_L)?, "r")?), &(getitem_s(chk(&v_R)?, "r")?))? || !eq(&(getitem_s(chk(&v_L)?, "rs")?), &(getitem_s(chk(&v_R)?, "rs")?))? || !eq(&(m_get_s(chk(&v_L)?, "fill", None)?), &(m_get_s(chk(&v_R)?, "fill", None)?))?) {
v_ok = P::Bool(false);
break;
}
} }
if (truthy(chk(&v_seen)?) && truthy(chk(&v_ok)?)) {
let _ = meth(chk(&v_remove)?, "add", &[rd(&v_j)?], &[])?;
}
} }
if !(truthy(chk(&v_remove)?)) {
return Ok(v_t.clone());
}
v_newc = dict_from(vec![])?;
v_k = P::Int(0);
{ let ra275 = as_i(&P::Int(0))?; let rb276 = as_i(&rd(&v_nc)?)?; let rc277 = as_i(&P::Int(1))?; if rc277 == 0 { return err("range step"); } let mut it273 = ra275 - rc277;
loop { it273 += rc277; if (rc277 > 0 && it273 >= rb276) || (rc277 < 0 && it273 <= rb276) { break; }
v_j = P::Int(it273);
if (gt(chk(&v_j)?, &(P::Int(0)))? && !contains(chk(&v_remove)?, chk(&v_j)?)?) {
v_k = iadd(&rd(&v_k)?, &P::Int(1))?;
}
let a278 = rd(&v_k)?;
{ let __vv = a278.clone(); setitem(chk(&v_newc)?, &rd(&v_j)?, __vv)?; }
} }
v_rows = list(vec![]);
{ let mut it279 = mkiter(&getitem_s(&v_t, "rows")?)?; while let Some(x280) = it279.next() {
v_row = x280;
let a281 = tup(vec![list(vec![]), P::Int(0)]);
let u282 = unpack(&a281.clone(), 2)?;
v_out = u282[0].clone();
v_i = u282[1].clone();
v_row = list(b_sorted(items(chk(&v_row)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?);
while lt(chk(&v_i)?, &(P::Int(len(chk(&v_row)?)?)))? {
v_grp = list(vec![getitem(chk(&v_row)?, &rd(&v_i)?)?]);
while (lt(&(add(chk(&v_i)?, &(P::Int(1)))?), &(P::Int(len(chk(&v_row)?)?)))? && eq(&(getitem(chk(&v_newc)?, &getitem_s(&(getitem(chk(&v_row)?, &add(chk(&v_i)?, &(P::Int(1)))?)?), "c")?)?), &(if (truthy(&(P::Bool(hconv(&(P::None), "invisspan")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) { getitem(chk(&v_newc)?, &sub(&(add(&(getitem_s(&(getitem(chk(&v_grp)?, &P::Int(-1))?), "c")?), &(getitem_s(&(getitem(chk(&v_grp)?, &P::Int(-1))?), "cs")?))?), &(P::Int(1)))?)? } else { getitem(chk(&v_newc)?, &getitem_s(&(getitem(chk(&v_grp)?, &P::Int(0))?), "c")?)? }))?) {
v_i = iadd(&rd(&v_i)?, &P::Int(1))?;
let _ = m_append(chk(&v_grp)?, getitem(chk(&v_row)?, &rd(&v_i)?)?)?;
}
v_i = iadd(&rd(&v_i)?, &P::Int(1))?;
v_c0 = b_dict_copy(&(getitem(chk(&v_grp)?, &P::Int(0))?))?;
v_last = getitem(chk(&v_grp)?, &P::Int(-1))?;
let a283 = getitem(chk(&v_newc)?, &getitem_s(&(getitem(chk(&v_grp)?, &P::Int(0))?), "c")?)?;
{ let __vv = a283.clone(); setitem_s(chk(&v_c0)?, "c", __vv)?; }
let a284 = add(&(sub(&(getitem(chk(&v_newc)?, &sub(&(add(&(getitem_s(chk(&v_last)?, "c")?), &(getitem_s(chk(&v_last)?, "cs")?))?), &(P::Int(1)))?)?), &(getitem_s(chk(&v_c0)?, "c")?))?), &(P::Int(1)))?;
{ let __vv = a284.clone(); setitem_s(chk(&v_c0)?, "cs", __vv)?; }
let a285 = if gt(&(P::Int(len(chk(&v_grp)?)?)), &(P::Int(1)))? { f__join_cells(rd(&v_grp)?)? } else { getitem_s(&(getitem(chk(&v_grp)?, &P::Int(0))?), "kids")? };
{ let __vv = a285.clone(); setitem_s(chk(&v_c0)?, "kids", __vv)?; }
if (gt(&(P::Int(len(chk(&v_grp)?)?)), &(P::Int(1)))? && eq(&(P::Int(len(&(getitem_s(chk(&v_c0)?, "kids")?))?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(&(getitem_s(chk(&v_c0)?, "kids")?), &P::Int(0))?), "t")?), &(k(6)))?) {
v_sts = { let mut __o: Vec<P> = Vec::new();
'l286: {
{ let mut it287 = mkiter(&rd(&v_grp)?)?; while let Some(x288) = it287.next() {
v_g__c42 = x288;
{ let mut it289 = mkiter(&getitem_s(chk(&v_g__c42)?, "kids")?)?; while let Some(x290) = it289.next() {
v_k__c42 = x290;
if eq(&(getitem_s(chk(&v_k__c42)?, "t")?), &(k(6)))? {
__o.push({ let b291x0 = m_get_s(chk(&v_k__c42)?, "style", None)?; if !truthy(&b291x0) { dict_from(vec![])? } else { b291x0 } });
}
} }
} }
}
list(__o) };
if truthy(chk(&v_sts)?) {
v_big = b_minmax(items(chk(&v_sts)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(tup(vec![m_get_s(&v_x, "size", Some(P::Int(0)))?, P::Bool(truthy(&(m_get_s(&v_x, "bold", None)?)))]))
})) }), None, true)?;
let a295 = { let __d = b_dict_copy(&(getitem(&(getitem_s(chk(&v_c0)?, "kids")?), &P::Int(0))?))?; setitem_s(&__d, "style", { let __d = b_dict_copy(chk(&v_big)?)?; setitem_s(&__d, "bold", { let mut __r = false;
'l292: {
{ let mut it293 = mkiter(&rd(&v_sts)?)?; while let Some(x294) = it293.next() {
v_x__c43 = x294;
if truthy(&(m_get_s(chk(&v_x__c43)?, "bold", None)?)) { __r = true; break 'l292; }
} }
}
P::Bool(__r) })?; __d })?; __d };
{ let __vv = a295.clone(); setitem(&(getitem_s(chk(&v_c0)?, "kids")?), &P::Int(0), __vv)?; }
}
}
let _ = m_append(chk(&v_out)?, rd(&v_c0)?)?;
}
let _ = m_append(chk(&v_rows)?, rd(&v_out)?)?;
} }
v_t = b_dict_copy(&v_t)?;
let a296 = rd(&v_rows)?;
{ let __vv = a296.clone(); setitem_s(&v_t, "rows", __vv)?; }
let a297 = add(&(getitem(chk(&v_newc)?, &sub(chk(&v_nc)?, &(P::Int(1)))?)?), &(P::Int(1)))?;
{ let __vv = a297.clone(); setitem_s(&v_t, "ncols", __vv)?; }
let a298 = P::Int(len(chk(&v_remove)?)?);
{ let __vv = a298.clone(); setitem_s(&v_t, "merged_invisible", __vv)?; }
let _ = k(30);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l299: {
{ let mut it300 = mkiter(&getitem(&(getitem_s(&v_t, "rows")?), &P::Int(0))?)?; while let Some(x301) = it300.next() {
v_c__c44 = x301;
__o.push(f__cell_text(rd(&v_c__c44)?)?);
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = P::Int(len(chk(&v_remove)?)?);
let _ = getitem_s(&v_t, "ncols")?;
return Ok(v_t.clone());
Ok(P::None)
}

pub fn f__cell_full(mut v_c: P) -> R<P> {
let mut v_k__c45 = P::Unb;
return Ok(slice(&(meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l302: {
{ let mut it303 = mkiter(&m_get_s(&v_c, "kids", Some(list(vec![])))?)?; while let Some(x304) = it303.next() {
v_k__c45 = x304;
if eq(&(getitem_s(chk(&v_k__c45)?, "t")?), &(k(6)))? {
__o.push(m_get_s(chk(&v_k__c45)?, "text", Some(k(1)))?);
}
} }
}
list(__o) }], &[])?), &P::None, &P::Int(300))?);
Ok(P::None)
}

pub fn f__fig_only(mut v_c: P) -> R<P> {
let mut v_k__c46 = P::Unb;
return Ok({ let b305x0 = P::Bool(!(truthy(&(m_get_s(&v_c, "kids", None)?)))); if !truthy(&b305x0) { { let mut __r = true;
'l306: {
{ let mut it307 = mkiter(&getitem_s(&v_c, "kids")?)?; while let Some(x308) = it307.next() {
v_k__c46 = x308;
if !(eq(&(getitem_s(chk(&v_k__c46)?, "t")?), &(k(32)))?) { __r = false; break 'l306; }
} }
}
P::Bool(__r) } } else { b305x0 } });
Ok(P::None)
}

pub fn f_merge_band_row(mut v_t: P) -> R<P> {
let mut v_a = P::Unb;
let mut v_b = P::Unb;
let mut v_c__c47 = P::Unb;
let mut v_c__c48 = P::Unb;
let mut v_c__c49 = P::Unb;
let mut v_c__c50 = P::Unb;
let mut v_c__c51 = P::Unb;
let mut v_c__c53 = P::Unb;
let mut v_n = P::Unb;
let mut v_r__c52 = P::Unb;
let mut v_row = P::Unb;
let mut v_rows = P::Unb;
if (!(truthy(&(P::Bool(hconv(&(P::None), "bandmerge")?)))) || !contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) {
return Ok(v_t.clone());
}
v_rows = { let b309x0 = m_get_s(&v_t, "rows", None)?; if !truthy(&b309x0) { list(vec![]) } else { b309x0 } };
if lt(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(2)))? {
return Ok(v_t.clone());
}
v_row = list(b_sorted(items(&(getitem(chk(&v_rows)?, &P::Int(0))?))?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?);
if (lt(&(P::Int(len(chk(&v_row)?)?)), &(P::Int(3)))? || truthy(&({ let mut __r = false;
'l310: {
{ let mut it311 = mkiter(&rd(&v_row)?)?; while let Some(x312) = it311.next() {
v_c__c47 = x312;
if is_none(&(m_get_s(chk(&v_c__c47)?, "bv", None)?)) { __r = true; break 'l310; }
} }
}
P::Bool(__r) }))) {
return Ok(v_t.clone());
}
if (!((truthy(&(f__fig_only(getitem(chk(&v_row)?, &P::Int(0))?)?)) && truthy(&(f__fig_only(getitem(chk(&v_row)?, &P::Int(-1))?)?)))) || truthy(&({ let mut __r = true;
'l313: {
{ let mut it314 = mkiter(&rd(&v_row)?)?; while let Some(x315) = it314.next() {
v_c__c48 = x315;
if !(truthy(&(f__fig_only(rd(&v_c__c48)?)?))) { __r = false; break 'l313; }
} }
}
P::Bool(__r) }))) {
return Ok(v_t.clone());
}
if truthy(&({ let mut __r = false;
'l316: {
{ let mut it317 = mkiter(&rd(&v_row)?)?; while let Some(x318) = it317.next() {
v_c__c49 = x318;
if (!eq(&(getitem_s(chk(&v_c__c49)?, "r")?), &(getitem_s(&(getitem(chk(&v_row)?, &P::Int(0))?), "r")?))? || !eq(&(getitem_s(chk(&v_c__c49)?, "rs")?), &(P::Int(1)))?) { __r = true; break 'l316; }
} }
}
P::Bool(__r) })) {
return Ok(v_t.clone());
}
{ let mut it319 = mkiter(&list(b_zip(vec![items(chk(&v_row)?)?, items(&(slice(chk(&v_row)?, &P::Int(1), &P::None)?))?])))?; while let Some(x320) = it319.next() {
let u321 = unpack(&x320, 2)?;
v_a = u321[0].clone();
v_b = u321[1].clone();
if (!eq(&(add(&(getitem_s(chk(&v_a)?, "c")?), &(getitem_s(chk(&v_a)?, "cs")?))?), &(getitem_s(chk(&v_b)?, "c")?))? || truthy(&(getitem(&(getitem_s(chk(&v_a)?, "bv")?), &P::Int(1))?)) || truthy(&(getitem(&(getitem_s(chk(&v_b)?, "bv")?), &P::Int(0))?))) {
return Ok(v_t.clone());
}
} }
v_n = b_dict_copy(&(getitem(chk(&v_row)?, &P::Int(0))?))?;
let a322 = sub(&(add(&(getitem_s(&(getitem(chk(&v_row)?, &P::Int(-1))?), "c")?), &(getitem_s(&(getitem(chk(&v_row)?, &P::Int(-1))?), "cs")?))?), &(getitem_s(&(getitem(chk(&v_row)?, &P::Int(0))?), "c")?))?;
{ let __vv = a322.clone(); setitem_s(chk(&v_n)?, "cs", __vv)?; }
let a323 = f__join_cells(rd(&v_row)?)?;
{ let __vv = a323.clone(); setitem_s(chk(&v_n)?, "kids", __vv)?; }
let a330 = tup(vec![getitem(&(getitem_s(&(getitem(chk(&v_row)?, &P::Int(0))?), "bv")?), &P::Int(0))?, getitem(&(getitem_s(&(getitem(chk(&v_row)?, &P::Int(-1))?), "bv")?), &P::Int(1))?, { let mut __r = true;
'l324: {
{ let mut it325 = mkiter(&rd(&v_row)?)?; while let Some(x326) = it325.next() {
v_c__c50 = x326;
if !(truthy(&(getitem(&(getitem_s(chk(&v_c__c50)?, "bv")?), &P::Int(2))?))) { __r = false; break 'l324; }
} }
}
P::Bool(__r) }, { let mut __r = true;
'l327: {
{ let mut it328 = mkiter(&rd(&v_row)?)?; while let Some(x329) = it328.next() {
v_c__c51 = x329;
if !(truthy(&(getitem(&(getitem_s(chk(&v_c__c51)?, "bv")?), &P::Int(3))?))) { __r = false; break 'l327; }
} }
}
P::Bool(__r) }]);
{ let __vv = a330.clone(); setitem_s(chk(&v_n)?, "bv", __vv)?; }
v_t = b_dict_copy(&v_t)?;
let a334 = add(&(list(vec![list(vec![rd(&v_n)?])])), &({ let mut __o: Vec<P> = Vec::new();
'l331: {
{ let mut it332 = mkiter(&slice(chk(&v_rows)?, &P::Int(1), &P::None)?)?; while let Some(x333) = it332.next() {
v_r__c52 = x333;
__o.push(list(items(chk(&v_r__c52)?)?));
} }
}
list(__o) }))?;
{ let __vv = a334.clone(); setitem_s(&v_t, "rows", __vv)?; }
let a335 = sub(&(add(&(m_get_s(&v_t, "merged_invisible", Some(P::Int(0)))?), &(P::Int(len(chk(&v_row)?)?)))?), &(P::Int(1)))?;
{ let __vv = a335.clone(); setitem_s(&v_t, "merged_invisible", __vv)?; }
let _ = k(33);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l336: {
{ let mut it337 = mkiter(&rd(&v_row)?)?; while let Some(x338) = it337.next() {
v_c__c53 = x338;
__o.push(f__cell_text(rd(&v_c__c53)?)?);
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = sub(&(P::Int(len(chk(&v_row)?)?)), &(P::Int(1)))?;
return Ok(v_t.clone());
Ok(P::None)
}

pub fn f_merge_invisible_cells(mut v_t: P) -> R<P> {
let mut v_L = P::Unb;
let mut v_c = P::Unb;
let mut v_c__c54 = P::Unb;
let mut v_c__c55 = P::Unb;
let mut v_c__c56 = P::Unb;
let mut v_c__c57 = P::Unb;
let mut v_cells = P::Unb;
let mut v_merged = P::Unb;
let mut v_n = P::Unb;
let mut v_out = P::Unb;
let mut v_pairs = P::Unb;
let mut v_row = P::Unb;
let mut v_row__c54 = P::Unb;
let mut v_rows = P::Unb;
if (!(truthy(&(P::Bool(hconv(&(P::None), "invismerge")?)))) || truthy(&(f__hwx_src(k(34))?))) {
return Ok(v_t.clone());
}
v_t = f_merge_band_row(v_t.clone())?;
if !(truthy(&(P::Bool(hconv(&(P::None), "viscell")?)))) {
return Ok(v_t.clone());
}
v_cells = { let mut __o: Vec<P> = Vec::new();
'l339: {
{ let mut it340 = mkiter(&getitem_s(&v_t, "rows")?)?; while let Some(x341) = it340.next() {
v_row__c54 = x341;
{ let mut it342 = mkiter(&rd(&v_row__c54)?)?; while let Some(x343) = it342.next() {
v_c__c54 = x343;
__o.push(rd(&v_c__c54)?);
} }
} }
}
list(__o) };
if (!(truthy(chk(&v_cells)?)) || truthy(&({ let mut __r = false;
'l344: {
{ let mut it345 = mkiter(&rd(&v_cells)?)?; while let Some(x346) = it345.next() {
v_c__c55 = x346;
if is_none(&(m_get_s(chk(&v_c__c55)?, "bv", None)?)) { __r = true; break 'l344; }
} }
}
P::Bool(__r) }))) {
return Ok(v_t.clone());
}
if !(truthy(&({ let mut __r = false;
'l347: {
{ let mut it348 = mkiter(&rd(&v_cells)?)?; while let Some(x349) = it348.next() {
v_c__c56 = x349;
if (truthy(&(getitem(&(getitem_s(chk(&v_c__c56)?, "bv")?), &P::Int(0))?)) || truthy(&(getitem(&(getitem_s(chk(&v_c__c56)?, "bv")?), &P::Int(1))?))) { __r = true; break 'l347; }
} }
}
P::Bool(__r) }))) {
return Ok(v_t.clone());
}
v_merged = P::Int(0);
v_pairs = list(vec![]);
v_rows = list(vec![]);
{ let mut it350 = mkiter(&getitem_s(&v_t, "rows")?)?; while let Some(x351) = it350.next() {
v_row = x351;
v_row = list(b_sorted(items(chk(&v_row)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?);
v_out = list(vec![]);
{ let mut it352 = mkiter(&rd(&v_row)?)?; while let Some(x353) = it352.next() {
v_c = x353;
v_L = if truthy(chk(&v_out)?) { getitem(chk(&v_out)?, &P::Int(-1))? } else { P::None };
if (!is_none(chk(&v_L)?) && eq(&(add(&(getitem_s(chk(&v_L)?, "c")?), &(getitem_s(chk(&v_L)?, "cs")?))?), &(getitem_s(chk(&v_c)?, "c")?))? && eq(&(getitem_s(chk(&v_L)?, "r")?), &(getitem_s(chk(&v_c)?, "r")?))? && eq(&(getitem_s(chk(&v_L)?, "rs")?), &(getitem_s(chk(&v_c)?, "rs")?))? && !(truthy(&(getitem(&(getitem_s(chk(&v_L)?, "bv")?), &P::Int(1))?))) && !(truthy(&(getitem(&(getitem_s(chk(&v_c)?, "bv")?), &P::Int(0))?))) && eq(&(m_get_s(chk(&v_L)?, "fill", None)?), &(m_get_s(chk(&v_c)?, "fill", None)?))?) {
v_n = b_dict_copy(chk(&v_L)?)?;
let a354 = add(&(getitem_s(chk(&v_L)?, "cs")?), &(getitem_s(chk(&v_c)?, "cs")?))?;
{ let __vv = a354.clone(); setitem_s(chk(&v_n)?, "cs", __vv)?; }
let _ = m_append(chk(&v_pairs)?, list(vec![f__cell_full(rd(&v_L)?)?, f__cell_full(rd(&v_c)?)?]))?;
let a355 = f__join_cells(list(vec![rd(&v_L)?, rd(&v_c)?]))?;
{ let __vv = a355.clone(); setitem_s(chk(&v_n)?, "kids", __vv)?; }
let a358 = tup(vec![getitem(&(getitem_s(chk(&v_L)?, "bv")?), &P::Int(0))?, getitem(&(getitem_s(chk(&v_c)?, "bv")?), &P::Int(1))?, { let b356x0 = getitem(&(getitem_s(chk(&v_L)?, "bv")?), &P::Int(2))?; if truthy(&b356x0) { getitem(&(getitem_s(chk(&v_c)?, "bv")?), &P::Int(2))? } else { b356x0 } }, { let b357x0 = getitem(&(getitem_s(chk(&v_L)?, "bv")?), &P::Int(3))?; if truthy(&b357x0) { getitem(&(getitem_s(chk(&v_c)?, "bv")?), &P::Int(3))? } else { b357x0 } }]);
{ let __vv = a358.clone(); setitem_s(chk(&v_n)?, "bv", __vv)?; }
let a359 = rd(&v_n)?;
{ let __vv = a359.clone(); setitem(chk(&v_out)?, &P::Int(-1), __vv)?; }
v_merged = iadd(&rd(&v_merged)?, &P::Int(1))?;
} else {
let _ = m_append(chk(&v_out)?, rd(&v_c)?)?;
}
} }
let _ = m_append(chk(&v_rows)?, rd(&v_out)?)?;
} }
if !(truthy(chk(&v_merged)?)) {
return Ok(v_t.clone());
}
v_t = b_dict_copy(&v_t)?;
let a360 = rd(&v_rows)?;
{ let __vv = a360.clone(); setitem_s(&v_t, "rows", __vv)?; }
let a361 = add(&(m_get_s(&v_t, "merged_invisible", Some(P::Int(0)))?), chk(&v_merged)?)?;
{ let __vv = a361.clone(); setitem_s(&v_t, "merged_invisible", __vv)?; }
let _ = k(35);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l362: {
{ let mut it363 = mkiter(&getitem(chk(&v_rows)?, &P::Int(0))?)?; while let Some(x364) = it363.next() {
v_c__c57 = x364;
__o.push(f__cell_text(rd(&v_c__c57)?)?);
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = rd(&v_merged)?;
let _ = rd(&v_pairs)?;
return Ok(v_t.clone());
Ok(P::None)
}

pub fn f__inv_row_loop(mut v_start: P) -> R<P> {
let mut v_a = P::Unb;
let mut v_b = P::Unb;
let mut v_c = P::Unb;
let mut v_changed = P::Unb;
let mut v_low = P::Unb;
let mut v_merged = P::Unb;
v_merged = P::Int(0);
v_changed = P::Bool(true);
while truthy(chk(&v_changed)?) {
v_changed = P::Bool(false);
{ let mut it365 = mkiter(&list(b_sorted(items(&(meth(&v_start, "values", &[], &[])?))?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(tup(vec![getitem_s(&v_x, "r")?, getitem_s(&v_x, "c")?]))
})) }), false)?))?; while let Some(x366) = it365.next() {
v_c = x366;
v_low = m_get(&v_start, &tup(vec![add(&(getitem_s(chk(&v_c)?, "r")?), &(getitem_s(chk(&v_c)?, "rs")?))?, getitem_s(chk(&v_c)?, "c")?]), None)?;
if (is_none(chk(&v_low)?) || is(chk(&v_low)?, chk(&v_c)?) || !eq(&(getitem_s(chk(&v_low)?, "cs")?), &(getitem_s(chk(&v_c)?, "cs")?))?) {
continue;
}
let a367 = tup(vec![getitem_s(chk(&v_c)?, "bv")?, getitem_s(chk(&v_low)?, "bv")?]);
let u368 = unpack(&a367.clone(), 2)?;
v_a = u368[0].clone();
v_b = u368[1].clone();
if (truthy(&(getitem(chk(&v_a)?, &P::Int(0))?)) && truthy(&(getitem(chk(&v_a)?, &P::Int(1))?)) && truthy(&(getitem(chk(&v_b)?, &P::Int(0))?)) && truthy(&(getitem(chk(&v_b)?, &P::Int(1))?)) && !(truthy(&(getitem(chk(&v_a)?, &P::Int(3))?))) && !(truthy(&(getitem(chk(&v_b)?, &P::Int(2))?)))) {
if (eq(&(getitem(glr(265), &P::Int(0))?), &(k(25)))? && truthy(&(P::Bool(hconv(&(P::None), "hwxrowtext")?))) && truthy(&(m_strip(&(f__cell_text(rd(&v_c)?)?), 3)?)) && truthy(&(m_strip(&(f__cell_text(rd(&v_low)?)?), 3)?))) {
continue;
}
let a369 = add(&(getitem_s(chk(&v_c)?, "kids")?), &(getitem_s(chk(&v_low)?, "kids")?))?;
{ let __vv = a369.clone(); setitem_s(chk(&v_c)?, "kids", __vv)?; }
{ let o370 = rd(&v_c)?; let k371 = k(36); let __cur = getitem(&o370, &k371)?; let __n = iadd(&__cur, &getitem_s(chk(&v_low)?, "rs")?)?; setitem(&o370, &k371, __n)?; }
let a372 = tup(vec![getitem(chk(&v_a)?, &P::Int(0))?, getitem(chk(&v_a)?, &P::Int(1))?, getitem(chk(&v_a)?, &P::Int(2))?, getitem(chk(&v_b)?, &P::Int(3))?]);
{ let __vv = a372.clone(); setitem_s(chk(&v_c)?, "bv", __vv)?; }
delitem(&v_start, &tup(vec![getitem_s(chk(&v_low)?, "r")?, getitem_s(chk(&v_low)?, "c")?]))?;
v_merged = iadd(&rd(&v_merged)?, &P::Int(1))?;
v_changed = P::Bool(true);
break;
}
} }
}
return Ok(rd(&v_merged)?);
Ok(P::None)
}

pub fn f_merge_invisible_rows(mut v_t: P) -> R<P> {
let mut v__m0 = P::Unb;
let mut v__st0 = P::Unb;
let mut v_c = P::Unb;
let mut v_c__c58 = P::Unb;
let mut v_c__c59 = P::Unb;
let mut v_c__c60 = P::Unb;
let mut v_c__c61 = P::Unb;
let mut v_c__c62 = P::Unb;
let mut v_c__c63 = P::Unb;
let mut v_c__c64 = P::Unb;
let mut v_c__c65 = P::Unb;
let mut v_c__c66 = P::Unb;
let mut v_c__c69 = P::Unb;
let mut v_cells = P::Unb;
let mut v_empty = P::Unb;
let mut v_merged = P::Unb;
let mut v_nr = P::Unb;
let mut v_r = P::Unb;
let mut v_r__c67 = P::Unb;
let mut v_r__c68 = P::Unb;
let mut v_row__c58 = P::Unb;
let mut v_row__c63 = P::Unb;
let mut v_rows = P::Unb;
let mut v_rows_used = P::Unb;
let mut v_start = P::Unb;
let mut v_t_src = P::Unb;
if (!(truthy(&(P::Bool(hconv(&(P::None), "invismerge")?)))) || truthy(&(f__hwx_src(k(37))?))) {
return Ok(v_t.clone());
}
v_cells = { let mut __o: Vec<P> = Vec::new();
'l373: {
{ let mut it374 = mkiter(&getitem_s(&v_t, "rows")?)?; while let Some(x375) = it374.next() {
v_row__c58 = x375;
{ let mut it376 = mkiter(&rd(&v_row__c58)?)?; while let Some(x377) = it376.next() {
v_c__c58 = x377;
__o.push(rd(&v_c__c58)?);
} }
} }
}
list(__o) };
if (!(truthy(chk(&v_cells)?)) || truthy(&({ let mut __r = false;
'l378: {
{ let mut it379 = mkiter(&rd(&v_cells)?)?; while let Some(x380) = it379.next() {
v_c__c59 = x380;
if is_none(&(m_get_s(chk(&v_c__c59)?, "bv", None)?)) { __r = true; break 'l378; }
} }
}
P::Bool(__r) }))) {
return Ok(v_t.clone());
}
if !(truthy(&({ let mut __r = false;
'l381: {
{ let mut it382 = mkiter(&rd(&v_cells)?)?; while let Some(x383) = it382.next() {
v_c__c60 = x383;
if truthy(&(P::Bool(b_any(&items(&(getitem_s(chk(&v_c__c60)?, "bv")?))?)))) { __r = true; break 'l381; }
} }
}
P::Bool(__r) }))) {
return Ok(v_t.clone());
}
v_t_src = P::None;
if (eq(&(getitem(glr(265), &P::Int(0))?), &(k(25)))? && truthy(&(P::Bool(hconv(&(P::None), "hwpxsrcrow")?)))) {
v_t_src = v_t.clone();
v__st0 = { let mut __o: Vec<(P, P)> = Vec::new();
'l384: {
{ let mut it385 = mkiter(&rd(&v_cells)?)?; while let Some(x386) = it385.next() {
v_c__c61 = x386;
{ let __k = tup(vec![getitem_s(chk(&v_c__c61)?, "r")?, getitem_s(chk(&v_c__c61)?, "c")?]); let __v = b_dict_copy(chk(&v_c__c61)?)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? };
v__m0 = f__inv_row_loop(rd(&v__st0)?)?;
if !(truthy(chk(&v__m0)?)) {
return Ok(rd(&v_t_src)?);
}
if ge(chk(&v__m0)?, glr(286))? {
let _ = k(38);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l387: {
{ let mut it388 = mkiter(&getitem(&(getitem_s(chk(&v_t_src)?, "rows")?), &P::Int(0))?)?; while let Some(x389) = it388.next() {
v_c__c62 = x389;
__o.push(f__cell_text(rd(&v_c__c62)?)?);
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = rd(&v__m0)?;
return Ok(rd(&v_t_src)?);
}
v_t = deepcopy(&v_t)?;
v_cells = { let mut __o: Vec<P> = Vec::new();
'l390: {
{ let mut it391 = mkiter(&getitem_s(&v_t, "rows")?)?; while let Some(x392) = it391.next() {
v_row__c63 = x392;
{ let mut it393 = mkiter(&rd(&v_row__c63)?)?; while let Some(x394) = it393.next() {
v_c__c63 = x394;
__o.push(rd(&v_c__c63)?);
} }
} }
}
list(__o) };
}
v_start = { let mut __o: Vec<(P, P)> = Vec::new();
'l395: {
{ let mut it396 = mkiter(&rd(&v_cells)?)?; while let Some(x397) = it396.next() {
v_c__c64 = x397;
{ let __k = tup(vec![getitem_s(chk(&v_c__c64)?, "r")?, getitem_s(chk(&v_c__c64)?, "c")?]); let __v = rd(&v_c__c64)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? };
v_merged = f__inv_row_loop(rd(&v_start)?)?;
if !(truthy(chk(&v_merged)?)) {
return Ok(if !is_none(chk(&v_t_src)?) { rd(&v_t_src)? } else { v_t.clone() });
}
if (!is_none(chk(&v_t_src)?) && ge(chk(&v_merged)?, glr(286))?) {
let _ = k(38);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l398: {
{ let mut it399 = mkiter(&getitem(&(getitem_s(chk(&v_t_src)?, "rows")?), &P::Int(0))?)?; while let Some(x400) = it399.next() {
v_c__c65 = x400;
__o.push(f__cell_text(rd(&v_c__c65)?)?);
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = rd(&v_merged)?;
return Ok(rd(&v_t_src)?);
}
v_rows_used = list(b_sorted(items(&({ let mut __o: Vec<P> = Vec::new();
'l401: {
{ let mut it402 = mkiter(&meth(chk(&v_start)?, "values", &[], &[])?)?; while let Some(x403) = it402.next() {
v_c__c66 = x403;
__o.push(getitem_s(chk(&v_c__c66)?, "r")?);
} }
}
set_from(__o)? }))?, None, false)?);
v_nr = P::Int(len(&(getitem_s(&v_t, "rows")?))?);
v_empty = { let mut __o: Vec<P> = Vec::new();
'l404: {
{ let ra407 = as_i(&P::Int(0))?; let rb408 = as_i(&rd(&v_nr)?)?; let rc409 = as_i(&P::Int(1))?; if rc409 == 0 { return err("range step"); } let mut it405 = ra407 - rc409;
loop { it405 += rc409; if (rc409 > 0 && it405 >= rb408) || (rc409 < 0 && it405 <= rb408) { break; }
v_r__c67 = P::Int(it405);
if !contains(chk(&v_rows_used)?, chk(&v_r__c67)?)? {
__o.push(rd(&v_r__c67)?);
}
} }
}
list(__o) };
{ let mut it410 = mkiter(&list(b_sorted(items(chk(&v_empty)?)?, None, true)?))?; while let Some(x411) = it410.next() {
v_r = x411;
{ let mut it412 = mkiter(&meth(chk(&v_start)?, "values", &[], &[])?)?; while let Some(x413) = it412.next() {
v_c = x413;
if { let c414 = getitem_s(chk(&v_c)?, "r")?; let c415 = rd(&v_r)?; if lt(&c414, &c415)? { let c416 = add(&(getitem_s(chk(&v_c)?, "r")?), &(getitem_s(chk(&v_c)?, "rs")?))?; lt(&c415, &c416)? } else { false } } {
{ let o417 = rd(&v_c)?; let k418 = k(36); let __cur = getitem(&o417, &k418)?; let __n = sub(&__cur, &P::Int(1))?; setitem(&o417, &k418, __n)?; }
}
if gt(&(getitem_s(chk(&v_c)?, "r")?), chk(&v_r)?)? {
{ let o419 = rd(&v_c)?; let k420 = k(39); let __cur = getitem(&o419, &k420)?; let __n = sub(&__cur, &P::Int(1))?; setitem(&o419, &k420, __n)?; }
}
} }
} }
v_rows = dict_from(vec![])?;
{ let mut it421 = mkiter(&meth(chk(&v_start)?, "values", &[], &[])?)?; while let Some(x422) = it421.next() {
v_c = x422;
let _ = m_append(&(meth(chk(&v_rows)?, "setdefault", &[getitem_s(chk(&v_c)?, "r")?, list(vec![])], &[])?), rd(&v_c)?)?;
} }
v_t = b_dict_copy(&v_t)?;
let a426 = { let mut __o: Vec<P> = Vec::new();
'l423: {
{ let mut it424 = mkiter(&list(b_sorted(items(chk(&v_rows)?)?, None, false)?))?; while let Some(x425) = it424.next() {
v_r__c68 = x425;
__o.push(list(b_sorted(items(&(getitem(chk(&v_rows)?, &rd(&v_r__c68)?)?))?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_x, "c")?)
})) }), false)?));
} }
}
list(__o) };
{ let __vv = a426.clone(); setitem_s(&v_t, "rows", __vv)?; }
let _ = k(40);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l427: {
{ let mut it428 = mkiter(&getitem(&(getitem_s(&v_t, "rows")?), &P::Int(0))?)?; while let Some(x429) = it428.next() {
v_c__c69 = x429;
__o.push(f__cell_text(rd(&v_c__c69)?)?);
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = rd(&v_merged)?;
let _ = P::Int(len(chk(&v_empty)?)?);
return Ok(v_t.clone());
Ok(P::None)
}

pub fn f_marker_column_list(mut v_t: P) -> R<P> {
let mut v_a = P::Unb;
let mut v_at = P::Unb;
let mut v_b = P::Unb;
let mut v_bt = P::Unb;
let mut v_glyphs = P::Unb;
let mut v_items = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c71 = P::Unb;
let mut v_k__c72 = P::Unb;
let mut v_k__c73 = P::Unb;
let mut v_k__c74 = P::Unb;
let mut v_k__c75 = P::Unb;
let mut v_k__c76 = P::Unb;
let mut v_kk__c77 = P::Unb;
let mut v_mk = P::Unb;
let mut v_r = P::Unb;
let mut v_r__c70 = P::Unb;
let mut v_rows = P::Unb;
let mut v_txt = P::Unb;
let mut v_vv__c77 = P::Unb;
v_rows = getitem_s(&v_t, "rows")?;
if (!(truthy(chk(&v_rows)?)) || truthy(&({ let mut __r = false;
'l430: {
{ let mut it431 = mkiter(&rd(&v_rows)?)?; while let Some(x432) = it431.next() {
v_r__c70 = x432;
if !eq(&(P::Int(len(chk(&v_r__c70)?)?)), &(P::Int(2)))? { __r = true; break 'l430; }
} }
}
P::Bool(__r) }))) {
return Ok(P::None);
}
if (lt(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(2)))? && !(truthy(&(m_strip(&(meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l433: {
{ let mut it434 = mkiter(&getitem_s(&(getitem(&(list(b_sorted(items(&(getitem(chk(&v_rows)?, &P::Int(0))?))?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?)), &P::Int(0))?), "kids")?)?; while let Some(x435) = it434.next() {
v_k__c71 = x435;
if eq(&(getitem_s(chk(&v_k__c71)?, "t")?), &(k(6)))? {
__o.push(m_get_s(chk(&v_k__c71)?, "text", Some(k(1)))?);
}
} }
}
list(__o) }], &[])?), 3)?)))) {
return Ok(P::None);
}
v_items = list(vec![]);
v_glyphs = P::Int(0);
{ let mut it436 = mkiter(&rd(&v_rows)?)?; while let Some(x437) = it436.next() {
v_r = x437;
let a438 = list(b_sorted(items(chk(&v_r)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?);
let u439 = unpack(&a438.clone(), 2)?;
v_a = u439[0].clone();
v_b = u439[1].clone();
v_at = meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l440: {
{ let mut it441 = mkiter(&getitem_s(chk(&v_a)?, "kids")?)?; while let Some(x442) = it441.next() {
v_k__c72 = x442;
if eq(&(getitem_s(chk(&v_k__c72)?, "t")?), &(k(6)))? {
__o.push(m_get_s(chk(&v_k__c72)?, "text", Some(k(1)))?);
}
} }
}
list(__o) }], &[])?;
v_bt = { let mut __o: Vec<P> = Vec::new();
'l443: {
{ let mut it444 = mkiter(&getitem_s(chk(&v_b)?, "kids")?)?; while let Some(x445) = it444.next() {
v_k__c73 = x445;
if (eq(&(getitem_s(chk(&v_k__c73)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_k__c73)?, "text", Some(k(1)))?), 3)?))) {
__o.push(rd(&v_k__c73)?);
}
} }
}
list(__o) };
if (!(truthy(&(m_rx(glr(288), 0, &rd(&v_at)?)?))) || truthy(&({ let mut __r = false;
'l446: {
{ let mut it447 = mkiter(&getitem_s(chk(&v_a)?, "kids")?)?; while let Some(x448) = it447.next() {
v_k__c74 = x448;
if !eq(&(getitem_s(chk(&v_k__c74)?, "t")?), &(k(6)))? { __r = true; break 'l446; }
} }
}
P::Bool(__r) })) || !(truthy(chk(&v_bt)?)) || truthy(&({ let mut __r = false;
'l449: {
{ let mut it450 = mkiter(&getitem_s(chk(&v_b)?, "kids")?)?; while let Some(x451) = it450.next() {
v_k__c75 = x451;
if !contains(&(k(41)), &(getitem_s(chk(&v_k__c75)?, "t")?))? { __r = true; break 'l449; }
} }
}
P::Bool(__r) }))) {
return Ok(P::None);
}
v_glyphs = iadd(&rd(&v_glyphs)?, &P::Bool(truthy(&(m_strip(chk(&v_at)?, 3)?))))?;
v_mk = { let b452x0 = m_strip(chk(&v_at)?, 3)?; if !truthy(&b452x0) { k(42) } else { b452x0 } };
{ let mut it453 = mkiter(&rd(&v_bt)?)?; while let Some(x454) = it453.next() {
v_k = x454;
v_txt = getitem_s(chk(&v_k)?, "text")?;
if contains(&(k(43)), chk(&v_mk)?)? {
v_txt = add(&(add(chk(&v_mk)?, &(k(0)))?), chk(&v_txt)?)?;
}
let _ = m_append(chk(&v_items)?, { let __d = b_dict_copy(chk(&v_k)?)?; setitem_s(&__d, "text", rd(&v_txt)?)?; setitem_s(&__d, "list", dict_from(vec![(k(44), P::Int(0)), (k(45), P::Bool(false)), (k(46), rd(&v_mk)?), (k(47), P::Bool(true))])?)?; __d })?;
} }
} }
if lt(chk(&v_glyphs)?, &(div(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(2)))?))? {
return Ok(P::None);
}
if truthy(&(P::Bool(hconv(&(P::None), "cbmark")?))) {
if ge(&(P::Int(len(chk(&v_items)?)?)), &(P::Int(2)))? {
v_items = { let mut __o: Vec<P> = Vec::new();
'l455: {
{ let mut it456 = mkiter(&rd(&v_items)?)?; while let Some(x457) = it456.next() {
v_k__c76 = x457;
__o.push(if (eq(&(getitem_s(&(getitem_s(chk(&v_k__c76)?, "list")?), "marker")?), &(k(48)))? && truthy(&(m_startswith(&(getitem_s(chk(&v_k__c76)?, "text")?), &k(49), true)?))) { { let __d = b_dict_copy(chk(&v_k__c76)?)?; setitem_s(&__d, "text", slice(&(getitem_s(chk(&v_k__c76)?, "text")?), &P::Int(2), &P::None)?)?; __d } } else { rd(&v_k__c76)? });
} }
}
list(__o) };
} else {
if (eq(&(P::Int(len(chk(&v_items)?)?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem_s(&(getitem(chk(&v_items)?, &P::Int(0))?), "list")?), "marker")?), &(k(48)))?) {
v_items = list(vec![{ let mut __o: Vec<(P, P)> = Vec::new();
'l458: {
{ let en461 = dict_entries(&(getitem(chk(&v_items)?, &P::Int(0))?))?; for (e462k, e462v) in en461.into_iter() {
v_kk__c77 = e462k;
v_vv__c77 = e462v;
if !eq(chk(&v_kk__c77)?, &(k(15)))? {
{ let __k = rd(&v_kk__c77)?; let __v = rd(&v_vv__c77)?; __o.push((__k, __v)); }
}
} }
}
dict_from(__o)? }]);
}
}
}
return Ok(rd(&v_items)?);
Ok(P::None)
}

pub fn f__tab_cell(mut v_c: P) -> R<P> {
v_c = m_strip(&v_c, 3)?;
if !(truthy(&v_c)) {
return Ok(k(50));
}
if truthy(&(m_rx(glr(63), 2, &v_c.clone())?)) {
return Ok(k(51));
}
if (le(&(P::Int(len(&v_c)?)), &(P::Int(2)))? && truthy(&(m_rx(glr(64), 2, &v_c.clone())?))) {
return Ok(k(52));
}
if truthy(&(m_rx(glr(65), 1, &v_c.clone())?)) {
return Ok(k(53));
}
if truthy(&(m_rx(glr(66), 2, &v_c.clone())?)) {
return Ok(k(54));
}
if ((truthy(&(m_rx(glr(258), 0, &add(&v_c, &(k(0)))?)?)) && le(&(P::Int(len(&v_c)?)), &(P::Int(5)))?) || truthy(&(m_rx(glr(67), 2, &v_c.clone())?))) {
return Ok(k(55));
}
return Ok(if ge(&(P::Int(len(&(meth(&v_c, "split", &[], &[])?))?)), &(P::Int(8)))? { k(56) } else { k(57) });
Ok(P::None)
}

pub fn f__tab_score(mut v_rows: P) -> R<P> {
let mut v_allc = P::Unb;
let mut v_c__c85 = P::Unb;
let mut v_c__c93 = P::Unb;
let mut v_c__c94 = P::Unb;
let mut v_col__c80 = P::Unb;
let mut v_col__c88 = P::Unb;
let mut v_col__c89 = P::Unb;
let mut v_col__c91 = P::Unb;
let mut v_col__c93 = P::Unb;
let mut v_col__c95 = P::Unb;
let mut v_cols = P::Unb;
let mut v_j__c78 = P::Unb;
let mut v_last = P::Unb;
let mut v_n = P::Unb;
let mut v_r__c79 = P::Unb;
let mut v_s = P::Unb;
let mut v_t__c84 = P::Unb;
let mut v_t__c85 = P::Unb;
let mut v_t__c86 = P::Unb;
let mut v_t__c87 = P::Unb;
let mut v_t__c88 = P::Unb;
let mut v_t__c90 = P::Unb;
let mut v_t__c92 = P::Unb;
let mut v_t__c95 = P::Unb;
let mut v_types = P::Unb;
let mut v_uni = P::Unb;
let mut v_why = P::Unb;
let mut v_x__c81 = P::Unb;
v_n = P::Int(len(&(getitem(&v_rows, &P::Int(0))?))?);
v_cols = { let mut __o: Vec<P> = Vec::new();
'l463: {
{ let ra466 = as_i(&P::Int(0))?; let rb467 = as_i(&rd(&v_n)?)?; let rc468 = as_i(&P::Int(1))?; if rc468 == 0 { return err("range step"); } let mut it464 = ra466 - rc468;
loop { it464 += rc468; if (rc468 > 0 && it464 >= rb467) || (rc468 < 0 && it464 <= rb467) { break; }
v_j__c78 = P::Int(it464);
__o.push({ let mut __o: Vec<P> = Vec::new();
'l469: {
{ let mut it470 = mkiter(&v_rows.clone())?; while let Some(x471) = it470.next() {
v_r__c79 = x471;
__o.push(if lt(chk(&v_j__c78)?, &(P::Int(len(chk(&v_r__c79)?)?)))? { getitem(chk(&v_r__c79)?, &rd(&v_j__c78)?)? } else { k(1) });
} }
}
list(__o) });
} }
}
list(__o) };
v_types = { let mut __o: Vec<P> = Vec::new();
'l472: {
{ let mut it473 = mkiter(&rd(&v_cols)?)?; while let Some(x474) = it473.next() {
v_col__c80 = x474;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l475: {
{ let mut it476 = mkiter(&rd(&v_col__c80)?)?; while let Some(x477) = it476.next() {
v_x__c81 = x477;
__o.push(f__tab_cell(rd(&v_x__c81)?)?);
} }
}
list(__o) });
} }
}
list(__o) };
v_uni = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_t = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_k__c83 = P::Unb;
let mut v_x__c82 = P::Unb;
v_t = { let mut __o: Vec<P> = Vec::new();
'l478: {
{ let mut it479 = mkiter(&v_t.clone())?; while let Some(x480) = it479.next() {
v_x__c82 = x480;
if !contains(&(k(58)), chk(&v_x__c82)?)? {
__o.push(rd(&v_x__c82)?);
}
} }
}
list(__o) };
return Ok(if truthy(&v_t) { div(&(b_minmax({ let mut __o: Vec<P> = Vec::new();
'l481: {
{ let mut it482 = mkiter(&set_from(items(&v_t)?)?)?; while let Some(x483) = it482.next() {
v_k__c83 = x483;
__o.push(meth(&v_t, "count", &[rd(&v_k__c83)?], &[])?);
} }
}
__o }, None, None, true)?), &(P::Int(len(&v_t)?)))? } else { P::Float(f64::from_bits(0x3ff0000000000000)) });
Ok(P::None)
})) };
v_why = dict_from(vec![])?;
v_s = div(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l484: {
{ let mut it485 = mkiter(&rd(&v_types)?)?; while let Some(x486) = it485.next() {
v_t__c84 = x486;
__o.push(call(&rd(&v_uni)?, &[rd(&v_t__c84)?])?);
} }
}
__o }, None)?), chk(&v_n)?)?;
v_s = iadd(&rd(&v_s)?, &if ge(&(P::Int(len(&v_rows)?)), &(P::Int(3)))? { P::Float(f64::from_bits(0x3fd999999999999a)) } else { P::Float(f64::from_bits(0xbfd999999999999a)) })?;
if truthy(&({ let mut __r = true;
'l487: {
{ let mut it488 = mkiter(&list(b_zip(vec![items(&(getitem(chk(&v_types)?, &P::Int(0))?))?, items(&(getitem(chk(&v_cols)?, &P::Int(0))?))?])))?; while let Some(x489) = it488.next() {
let u490 = unpack(&x489, 2)?;
v_t__c85 = u490[0].clone();
v_c__c85 = u490[1].clone();
if !((eq(chk(&v_t__c85)?, &(k(55)))? || (truthy(&(m_rx(glr(255), 0, &{ let b491x0 = rd(&v_c__c85)?; if !truthy(&b491x0) { k(59) } else { b491x0 } })?)) && le(&(P::Int(len(chk(&v_c__c85)?)?)), &(P::Int(2)))?) || truthy(&(m_rx(glr(288), 0, &rd(&v_c__c85)?)?)))) { __r = false; break 'l487; }
} }
}
P::Bool(__r) })) {
v_s = sub(&rd(&v_s)?, &P::Int(2))?;
let a492 = P::Int(1);
{ let __vv = a492.clone(); setitem_s(chk(&v_why)?, "list", __vv)?; }
}
v_last = getitem(chk(&v_types)?, &P::Int(-1))?;
if (truthy(&({ let mut __r = true;
'l493: {
{ let mut it494 = mkiter(&rd(&v_last)?)?; while let Some(x495) = it494.next() {
v_t__c86 = x495;
if !(contains(&(k(60)), chk(&v_t__c86)?)?) { __r = false; break 'l493; }
} }
}
P::Bool(__r) })) && truthy(&({ let mut __r = false;
'l496: {
{ let mut it497 = mkiter(&rd(&v_last)?)?; while let Some(x498) = it497.next() {
v_t__c87 = x498;
if eq(chk(&v_t__c87)?, &(k(54)))? { __r = true; break 'l496; }
} }
}
P::Bool(__r) })) && truthy(&({ let mut __r = false;
'l499: {
{ let mut it500 = mkiter(&slice(chk(&v_types)?, &P::None, &P::Int(-1))?)?; while let Some(x501) = it500.next() {
v_col__c88 = x501;
{ let mut it502 = mkiter(&rd(&v_col__c88)?)?; while let Some(x503) = it502.next() {
v_t__c88 = x503;
if contains(&(k(61)), chk(&v_t__c88)?)? { __r = true; break 'l499; }
} }
} }
}
P::Bool(__r) }))) {
v_s = sub(&rd(&v_s)?, &P::Int(2))?;
let a504 = P::Int(1);
{ let __vv = a504.clone(); setitem_s(chk(&v_why)?, "toc", __vv)?; }
}
if truthy(&({ let mut __r = false;
'l505: {
{ let mut it506 = mkiter(&rd(&v_types)?)?; while let Some(x507) = it506.next() {
v_col__c89 = x507;
if truthy(&({ let mut __r = true;
'l508: {
{ let mut it509 = mkiter(&rd(&v_col__c89)?)?; while let Some(x510) = it509.next() {
v_t__c90 = x510;
if !(eq(chk(&v_t__c90)?, &(k(50)))?) { __r = false; break 'l508; }
} }
}
P::Bool(__r) })) { __r = true; break 'l505; }
} }
}
P::Bool(__r) })) {
v_s = sub(&rd(&v_s)?, &P::Float(f64::from_bits(0x3ff8000000000000)))?;
let a511 = P::Int(1);
{ let __vv = a511.clone(); setitem_s(chk(&v_why)?, "empty_col", __vv)?; }
}
if truthy(&({ let mut __r = false;
'l512: {
{ let mut it513 = mkiter(&rd(&v_types)?)?; while let Some(x514) = it513.next() {
v_col__c91 = x514;
if ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l515: {
{ let mut it516 = mkiter(&rd(&v_col__c91)?)?; while let Some(x517) = it516.next() {
v_t__c92 = x517;
__o.push(P::Bool(eq(chk(&v_t__c92)?, &(k(56)))?));
} }
}
__o }, None)?), &(mul(&(P::Float(f64::from_bits(0x3fe0000000000000))), &(P::Int(len(chk(&v_col__c91)?)?)))?))? { __r = true; break 'l512; }
} }
}
P::Bool(__r) })) {
v_s = sub(&rd(&v_s)?, &P::Int(1))?;
let a518 = P::Int(1);
{ let __vv = a518.clone(); setitem_s(chk(&v_why)?, "prose", __vv)?; }
}
v_allc = { let mut __o: Vec<P> = Vec::new();
'l519: {
{ let mut it520 = mkiter(&rd(&v_cols)?)?; while let Some(x521) = it520.next() {
v_col__c93 = x521;
{ let mut it522 = mkiter(&rd(&v_col__c93)?)?; while let Some(x523) = it522.next() {
v_c__c93 = x523;
if truthy(&(m_strip(chk(&v_c__c93)?, 3)?)) {
__o.push(rd(&v_c__c93)?);
}
} }
} }
}
list(__o) };
if (truthy(chk(&v_allc)?) && ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l524: {
{ let mut it525 = mkiter(&rd(&v_allc)?)?; while let Some(x526) = it525.next() {
v_c__c94 = x526;
if truthy(&(m_rx(glr(68), 0, &rd(&v_c__c94)?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(mul(&(P::Float(f64::from_bits(0x3fe0000000000000))), &(P::Int(len(chk(&v_allc)?)?)))?))?) {
v_s = sub(&rd(&v_s)?, &P::Int(1))?;
let a527 = P::Int(1);
{ let __vv = a527.clone(); setitem_s(chk(&v_why)?, "keyvalue", __vv)?; }
}
if truthy(&({ let mut __r = false;
'l528: {
{ let mut it529 = mkiter(&rd(&v_types)?)?; while let Some(x530) = it529.next() {
v_col__c95 = x530;
{ let mut it531 = mkiter(&rd(&v_col__c95)?)?; while let Some(x532) = it531.next() {
v_t__c95 = x532;
if contains(&(k(62)), chk(&v_t__c95)?)? { __r = true; break 'l528; }
} }
} }
}
P::Bool(__r) })) {
v_s = iadd(&rd(&v_s)?, &P::Float(f64::from_bits(0x3fe0000000000000)))?;
let a533 = P::Int(1);
{ let __vv = a533.clone(); setitem_s(chk(&v_why)?, "special", __vv)?; }
}
return Ok(tup(vec![rd(&v_s)?, rd(&v_why)?]));
Ok(P::None)
}

pub fn f_tab_tables(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_c__c98 = P::Unb;
let mut v_cj = P::Unb;
let mut v_f__c99 = P::Unb;
let mut v_fills = P::Unb;
let mut v_fl = P::Unb;
let mut v_i = P::Unb;
let mut v_idx = P::Unb;
let mut v_j = P::Unb;
let mut v_k__c96 = P::Unb;
let mut v_k__c97 = P::Unb;
let mut v_n = P::Unb;
let mut v_out = P::Unb;
let mut v_r = P::Unb;
let mut v_r__c97 = P::Unb;
let mut v_rows = P::Unb;
let mut v_rows_ = P::Unb;
let mut v_sc = P::Unb;
let mut v_why = P::Unb;
let mut v_x__c98 = P::Unb;
let a534 = tup(vec![list(vec![]), P::Int(0)]);
let u535 = unpack(&a534.clone(), 2)?;
v_out = u535[0].clone();
v_i = u535[1].clone();
while lt(chk(&v_i)?, &(P::Int(len(&v_blocks)?)))? {
v_b = getitem(&v_blocks, &rd(&v_i)?)?;
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && truthy(&(m_get_s(chk(&v_b)?, "cols", None)?)) && ge(&(P::Int(len(&(getitem_s(chk(&v_b)?, "cols")?))?)), &(P::Int(2)))? && eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))?) {
v_j = rd(&v_i)?;
v_n = P::Int(len(&(getitem_s(chk(&v_b)?, "cols")?))?);
let a536 = tup(vec![list(vec![]), dict_from(vec![])?]);
let u537 = unpack(&a536.clone(), 2)?;
v_idx = u537[0].clone();
v_fills = u537[1].clone();
while (lt(chk(&v_j)?, &(P::Int(len(&v_blocks)?)))? && eq(&(getitem_s(&(getitem(&v_blocks, &rd(&v_j)?)?), "t")?), &(k(6)))?) {
v_cj = { let b538x0 = m_get_s(&(getitem(&v_blocks, &rd(&v_j)?)?), "cols", None)?; if !truthy(&b538x0) { list(vec![]) } else { b538x0 } };
if eq(&(P::Int(len(chk(&v_cj)?)?)), chk(&v_n)?)? {
let _ = m_append(chk(&v_idx)?, rd(&v_j)?)?;
} else {
if (truthy(chk(&v_idx)?) && !(truthy(chk(&v_cj)?)) && truthy(&(m_rx(glr(287), 0, &m_get_s(&(getitem(&v_blocks, &rd(&v_j)?)?), "text", Some(k(1)))?)?)) && eq(&(m_get_s(&(getitem(&v_blocks, &rd(&v_j)?)?), "role", Some(k(23)))?), &(k(23)))?) {
let _ = m_append(&(meth(chk(&v_fills)?, "setdefault", &[sub(&(P::Int(len(chk(&v_idx)?)?)), &(P::Int(1)))?, list(vec![])], &[])?), getitem(&v_blocks, &rd(&v_j)?)?)?;
} else {
break;
}
}
v_j = iadd(&rd(&v_j)?, &P::Int(1))?;
}
v_rows_ = { let mut __o: Vec<P> = Vec::new();
'l539: {
{ let mut it540 = mkiter(&rd(&v_idx)?)?; while let Some(x541) = it540.next() {
v_k__c96 = x541;
__o.push(add(&(list(vec![m_strip(&(getitem(&(meth(&(meth(&(getitem(&(getitem_s(&(getitem(&v_blocks, &rd(&v_k__c96)?)?), "cols")?), &P::Int(0))?), "rstrip", &[k(5)], &[])?), "split", &[k(5)], &[])?), &P::Int(-1))?), 3)?])), &(slice(&(getitem_s(&(getitem(&v_blocks, &rd(&v_k__c96)?)?), "cols")?), &P::Int(1), &P::None)?))?);
} }
}
list(__o) };
let a542 = if ge(&(P::Int(len(chk(&v_idx)?)?)), &(P::Int(2)))? { f__tab_score(rd(&v_rows_)?)? } else { tup(vec![P::Float(f64::from_bits(0x0)), dict_from(vec![])?]) };
let u543 = unpack(&a542.clone(), 2)?;
v_sc = u543[0].clone();
v_why = u543[1].clone();
if truthy(&(m_get_s(chk(&v_why)?, "toc", None)?)) {
v_sc = if ge(&(P::Int(len(chk(&v_idx)?)?)), &(P::Int(3)))? { P::Float(f64::from_bits(0x3ff0000000000000)) } else { rd(&v_sc)? };
}
if ge(chk(&v_sc)?, &(P::Float(f64::from_bits(0x3ff0000000000000))))? {
v_rows = { let mut __o: Vec<P> = Vec::new();
'l544: {
{ let mut it545 = mkiter(&rd(&v_idx)?)?; let mut cn547: i64 = 0; while let Some(x546) = it545.next() {
v_r__c97 = P::Int(cn547);
v_k__c97 = x546;
cn547 += 1;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l548: {
{ let mut it549 = mkiter(&getitem_s(&(getitem(&v_blocks, &rd(&v_k__c97)?)?), "cols")?)?; let mut cn551: i64 = 0; while let Some(x550) = it549.next() {
v_c__c98 = P::Int(cn551);
v_x__c98 = x550;
cn551 += 1;
__o.push(dict_from(vec![(k(39), rd(&v_r__c97)?), (k(63), rd(&v_c__c98)?), (k(36), P::Int(1)), (k(64), P::Int(1)), (k(65), P::Bool(false)), (k(66), if truthy(chk(&v_x__c98)?) { list(vec![dict_from(vec![(k(18), k(6)), (k(67), rd(&v_x__c98)?), (k(68), k(23)), (k(69), { let b552x0 = m_get_s(&(getitem(&v_blocks, &rd(&v_k__c97)?)?), "style", None)?; if !truthy(&b552x0) { dict_from(vec![])? } else { b552x0 } })])?]) } else { list(vec![]) })])?);
} }
}
list(__o) });
} }
}
list(__o) };
{ let en555 = dict_entries(chk(&v_fills)?)?; for (e556k, e556v) in en555.into_iter() {
v_r = e556k;
v_fl = e556v;
let _ = meth(&(getitem_s(&(getitem(&(getitem(chk(&v_rows)?, &rd(&v_r)?)?), &P::Int(-1))?), "kids")?), "extend", &[{ let mut __o: Vec<P> = Vec::new();
'l557: {
{ let mut it558 = mkiter(&rd(&v_fl)?)?; while let Some(x559) = it558.next() {
v_f__c99 = x559;
__o.push(dict_from(vec![(k(18), k(6)), (k(67), getitem_s(chk(&v_f__c99)?, "text")?), (k(68), k(23)), (k(69), { let b560x0 = m_get_s(chk(&v_f__c99)?, "style", None)?; if !truthy(&b560x0) { dict_from(vec![])? } else { b560x0 } })])?);
} }
}
list(__o) }], &[])?;
} }
let _ = m_append(chk(&v_out)?, dict_from(vec![(k(18), k(21)), (k(70), rd(&v_rows)?), (k(71), rd(&v_n)?), (k(72), k(73)), (k(74), m_get_s(chk(&v_b)?, "page", None)?)])?)?;
let _ = k(75);
let _ = slice(&(meth(&(k(31)), "join", &[getitem_s(chk(&v_b)?, "cols")?], &[])?), &P::None, &P::Int(160))?;
let _ = P::Int(len(chk(&v_idx)?)?);
let _ = rd(&v_n)?;
let _ = P::Int(len(chk(&v_fills)?)?);
let _ = b_round(chk(&v_sc)?, Some(&P::Int(2)))?;
let _ = rd(&v_why)?;
v_i = rd(&v_j)?;
continue;
}
}
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a561 = f_tab_tables(getitem_s(chk(&v_b)?, "kids")?)?;
{ let __vv = a561.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
v_i = iadd(&rd(&v_i)?, &P::Int(1))?;
}
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f_toc_table_lines(mut v_t: P) -> R<P> {
let mut v_a__c106 = P::Unb;
let mut v_b = P::Unb;
let mut v_b__c106 = P::Unb;
let mut v_c__c100 = P::Unb;
let mut v_c__c101 = P::Unb;
let mut v_c__c102 = P::Unb;
let mut v_c__c107 = P::Unb;
let mut v_items = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c101 = P::Unb;
let mut v_k__c103 = P::Unb;
let mut v_k__c107 = P::Unb;
let mut v_lab = P::Unb;
let mut v_line = P::Unb;
let mut v_out = P::Unb;
let mut v_pages = P::Unb;
let mut v_r = P::Unb;
let mut v_rows = P::Unb;
let mut v_tx = P::Unb;
let mut v_x__c104 = P::Unb;
let mut v_x__c105 = P::Unb;
let mut v_x__c108 = P::Unb;
v_rows = getitem_s(&v_t, "rows")?;
if (lt(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(3)))? || gt(&(m_get_s(&v_t, "ncols", Some(P::Int(0)))?), &(P::Int(3)))?) {
return Ok(P::None);
}
let a562 = tup(vec![list(vec![]), list(vec![])]);
let u563 = unpack(&a562.clone(), 2)?;
v_pages = u563[0].clone();
v_items = u563[1].clone();
{ let mut it564 = mkiter(&rd(&v_rows)?)?; while let Some(x565) = it564.next() {
v_r = x565;
v_r = list(b_sorted(items(chk(&v_r)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?);
if (lt(&(P::Int(len(chk(&v_r)?)?)), &(P::Int(2)))? || gt(&(P::Int(len(chk(&v_r)?)?)), &(P::Int(3)))? || truthy(&({ let mut __r = false;
'l566: {
{ let mut it567 = mkiter(&rd(&v_r)?)?; while let Some(x568) = it567.next() {
v_c__c100 = x568;
if (gt(&(m_get_s(chk(&v_c__c100)?, "rs", Some(P::Int(1)))?), &(P::Int(1)))? || gt(&(m_get_s(chk(&v_c__c100)?, "cs", Some(P::Int(1)))?), &(P::Int(1)))? || truthy(&(m_get_s(chk(&v_c__c100)?, "header", None)?))) { __r = true; break 'l566; }
} }
}
P::Bool(__r) }))) {
return Ok(P::None);
}
if truthy(&({ let mut __r = false;
'l569: {
{ let mut it570 = mkiter(&rd(&v_r)?)?; while let Some(x571) = it570.next() {
v_c__c101 = x571;
{ let mut it572 = mkiter(&getitem_s(chk(&v_c__c101)?, "kids")?)?; while let Some(x573) = it572.next() {
v_k__c101 = x573;
if !eq(&(getitem_s(chk(&v_k__c101)?, "t")?), &(k(6)))? { __r = true; break 'l569; }
} }
} }
}
P::Bool(__r) })) {
return Ok(P::None);
}
v_tx = { let mut __o: Vec<P> = Vec::new();
'l574: {
{ let mut it575 = mkiter(&rd(&v_r)?)?; while let Some(x576) = it575.next() {
v_c__c102 = x576;
__o.push(m_strip(&(meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l577: {
{ let mut it578 = mkiter(&getitem_s(chk(&v_c__c102)?, "kids")?)?; while let Some(x579) = it578.next() {
v_k__c103 = x579;
__o.push(m_get_s(chk(&v_k__c103)?, "text", Some(k(1)))?);
} }
}
list(__o) }], &[])?), 3)?);
} }
}
list(__o) };
if !(truthy(&(m_rx(glr(69), 2, &getitem(chk(&v_tx)?, &P::Int(-1))?)?))) {
return Ok(P::None);
}
v_lab = slice(chk(&v_tx)?, &P::None, &P::Int(-1))?;
if !(truthy(&({ let mut __r = false;
'l580: {
{ let mut it581 = mkiter(&rd(&v_lab)?)?; while let Some(x582) = it581.next() {
v_x__c104 = x582;
if ge(&(P::Int(len(&(meth(glr(70), "findall", &[rd(&v_x__c104)?], &[])?))?)), &(P::Int(2)))? { __r = true; break 'l580; }
} }
}
P::Bool(__r) }))) {
return Ok(P::None);
}
if (eq(&(P::Int(len(chk(&v_lab)?)?)), &(P::Int(2)))? && !((truthy(&(m_rx(glr(71), 2, &getitem(chk(&v_lab)?, &P::Int(0))?)?)) || !(truthy(&(getitem(chk(&v_lab)?, &P::Int(0))?)))))) {
return Ok(P::None);
}
if (eq(&(P::Int(len(chk(&v_lab)?)?)), &(P::Int(2)))? && truthy(&(m_rx(glr(72), 2, &getitem(chk(&v_lab)?, &P::Int(0))?)?)) && !((truthy(&(P::Bool(hconv(&(P::None), "r158Btoc")?))) && eq(&(m_get_s(&v_t, "kind", None)?), &(k(73)))? && contains(&(k(76)), &(getitem(glr(265), &P::Int(0))?))?))) {
return Ok(P::None);
}
let _ = m_append(chk(&v_pages)?, b_int(&(getitem(chk(&v_tx)?, &P::Int(-1))?))?)?;
let _ = m_append(chk(&v_items)?, tup(vec![rd(&v_lab)?, meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l583: {
{ let mut it584 = mkiter(&rd(&v_tx)?)?; while let Some(x585) = it584.next() {
v_x__c105 = x585;
if truthy(chk(&v_x__c105)?) {
__o.push(rd(&v_x__c105)?);
}
} }
}
list(__o) }], &[])?, rd(&v_r)?]))?;
} }
if truthy(&({ let mut __r = false;
'l586: {
{ let mut it587 = mkiter(&list(b_zip(vec![items(chk(&v_pages)?)?, items(&(slice(chk(&v_pages)?, &P::Int(1), &P::None)?))?])))?; while let Some(x588) = it587.next() {
let u589 = unpack(&x588, 2)?;
v_a__c106 = u589[0].clone();
v_b__c106 = u589[1].clone();
if lt(chk(&v_b__c106)?, chk(&v_a__c106)?)? { __r = true; break 'l586; }
} }
}
P::Bool(__r) })) {
return Ok(P::None);
}
v_out = list(vec![]);
{ let mut it590 = mkiter(&rd(&v_items)?)?; while let Some(x591) = it590.next() {
let u592 = unpack(&x591, 3)?;
v_lab = u592[0].clone();
v_line = u592[1].clone();
v_r = u592[2].clone();
v_k = { let mut __r: Option<P> = None;
'l593: {
{ let mut it594 = mkiter(&rd(&v_r)?)?; while let Some(x595) = it594.next() {
v_c__c107 = x595;
{ let mut it596 = mkiter(&getitem_s(chk(&v_c__c107)?, "kids")?)?; while let Some(x597) = it596.next() {
v_k__c107 = x597;
if (eq(&(getitem_s(chk(&v_k__c107)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_k__c107)?, "text", Some(k(1)))?), 3)?))) {
{ __r = Some(rd(&v_k__c107)?); break 'l593; }
}
} }
} }
}
match __r { Some(x) => x, None => return err("StopIteration") } };
v_b = { let __d = b_dict_copy(chk(&v_k)?)?; setitem_s(&__d, "text", rd(&v_line)?)?; __d };
let _ = meth(chk(&v_b)?, "pop", &[k(15), P::None], &[])?;
let a598 = P::Bool(true);
{ let __vv = a598.clone(); setitem_s(chk(&v_b)?, "toc_line", __vv)?; }
let a599 = P::Bool(true);
{ let __vv = a599.clone(); setitem_s(chk(&v_b)?, "_toctab", __vv)?; }
if !is_none(&(m_get_s(&v_t, "page", None)?)) {
let a600 = getitem_s(&v_t, "page")?;
{ let __vv = a600.clone(); setitem_s(chk(&v_b)?, "page", __vv)?; }
}
if (eq(&(P::Int(len(chk(&v_lab)?)?)), &(P::Int(2)))? && truthy(&(m_rx(glr(73), 2, &getitem(chk(&v_lab)?, &P::Int(0))?)?)) && !((truthy(&(P::Bool(hconv(&(P::None), "r158Btoc")?))) && eq(&(m_get_s(&v_t, "kind", None)?), &(k(73)))? && contains(&(k(76)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&({ let mut __r = false;
'l601: {
{ let mut it602 = mkiter(&rd(&v_items)?)?; while let Some(x603) = it602.next() {
v_x__c108 = x603;
if (eq(&(P::Int(len(&(getitem(chk(&v_x__c108)?, &P::Int(0))?))?)), &(P::Int(2)))? && truthy(&(m_rx(glr(72), 2, &getitem(&(getitem(chk(&v_x__c108)?, &P::Int(0))?), &P::Int(0))?)?))) { __r = true; break 'l601; }
} }
}
P::Bool(__r) }))))) {
let a604 = dict_from(vec![(k(44), P::Int(0)), (k(45), P::Bool(true)), (k(46), getitem(chk(&v_lab)?, &P::Int(0))?), (k(47), P::Bool(true))])?;
{ let __vv = a604.clone(); setitem_s(chk(&v_b)?, "list", __vv)?; }
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__merge_label_row(mut v_b: P, mut v_nxt: P, mut v_title: P) -> R<P> {
let mut v_a__c129 = P::Unb;
let mut v_b2__c129 = P::Unb;
let mut v_c = P::Unb;
let mut v_c__c109 = P::Unb;
let mut v_c__c110 = P::Unb;
let mut v_c__c111 = P::Unb;
let mut v_c__c112 = P::Unb;
let mut v_c__c114 = P::Unb;
let mut v_c__c116 = P::Unb;
let mut v_c__c117 = P::Unb;
let mut v_c__c118 = P::Unb;
let mut v_c__c119 = P::Unb;
let mut v_c__c120 = P::Unb;
let mut v_c__c121 = P::Unb;
let mut v_c__c123 = P::Unb;
let mut v_c__c124 = P::Unb;
let mut v_c__c125 = P::Unb;
let mut v_c__c127 = P::Unb;
let mut v_c__c128 = P::Unb;
let mut v_c__c130 = P::Unb;
let mut v_c__c131 = P::Unb;
let mut v_c__c132 = P::Unb;
let mut v_c__c134 = P::Unb;
let mut v_c__c135 = P::Unb;
let mut v_cells = P::Unb;
let mut v_col = P::Unb;
let mut v_copy = P::Unb;
let mut v_fs = P::Unb;
let c_full = Rc::new(RefCell::new(P::Unb));
let mut v_i = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c111 = P::Unb;
let mut v_k__c113 = P::Unb;
let mut v_k__c115 = P::Unb;
let mut v_k__c116 = P::Unb;
let mut v_n = P::Unb;
let mut v_nc = P::Unb;
let mut v_nc2 = P::Unb;
let mut v_nc2cells = P::Unb;
let mut v_nr = P::Unb;
let mut v_order = P::Unb;
let mut v_out = P::Unb;
let mut v_r = P::Unb;
let mut v_r__c133 = P::Unb;
let mut v_row = P::Unb;
let mut v_row__c109 = P::Unb;
let mut v_row__c119 = P::Unb;
let mut v_row__c120 = P::Unb;
let mut v_row__c121 = P::Unb;
let mut v_row__c122 = P::Unb;
let mut v_rows = P::Unb;
let mut v_spans = P::Unb;
let mut v_spare = P::Unb;
v_cells = { let mut __o: Vec<P> = Vec::new();
'l605: {
{ let mut it606 = mkiter(&getitem_s(&v_b, "rows")?)?; while let Some(x607) = it606.next() {
v_row__c109 = x607;
{ let mut it608 = mkiter(&rd(&v_row__c109)?)?; while let Some(x609) = it608.next() {
v_c__c109 = x609;
__o.push(rd(&v_c__c109)?);
} }
} }
}
list(__o) };
cset(&c_full, { let mut __o: Vec<P> = Vec::new();
'l610: {
{ let mut it611 = mkiter(&rd(&v_cells)?)?; while let Some(x612) = it611.next() {
v_c__c110 = x612;
if truthy(&(f__has_content(rd(&v_c__c110)?)?)) {
__o.push(rd(&v_c__c110)?);
}
} }
}
list(__o) });
v_nr = P::Int(len(&(getitem_s(&v_b, "rows")?))?);
if truthy(&v_title) {
if (!eq(chk(&v_nr)?, &(P::Int(1)))? || !({ let c613 = P::Int(2); let c614 = P::Int(len(chk(&v_cells)?)?); if le(&c613, &c614)? { let c615 = P::Int(5); le(&c614, &c615)? } else { false } }) || gt(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l616: {
{ let mut it617 = mkiter(&rd(&v_cells)?)?; while let Some(x618) = it617.next() {
v_c__c111 = x618;
{ let mut it619 = mkiter(&getitem_s(chk(&v_c__c111)?, "kids")?)?; while let Some(x620) = it619.next() {
v_k__c111 = x620;
if eq(&(getitem_s(chk(&v_k__c111)?, "t")?), &(k(6)))? {
__o.push(P::Int(len(&(m_get_s(chk(&v_k__c111)?, "text", Some(k(1)))?))?));
}
} }
} }
}
__o }, None)?), &(P::Int(30)))? || !(truthy(&({ let mut __r = true;
'l621: {
{ let mut it622 = mkiter(&rd(&v_cells)?)?; while let Some(x623) = it622.next() {
v_c__c112 = x623;
if !(truthy(&({ let mut __r = true;
'l624: {
{ let mut it625 = mkiter(&getitem_s(chk(&v_c__c112)?, "kids")?)?; while let Some(x626) = it625.next() {
v_k__c113 = x626;
if !((contains(&(k(77)), &(getitem_s(chk(&v_k__c113)?, "t")?))? || !eq(&(getitem_s(chk(&v_k__c113)?, "t")?), &(k(21)))?)) { __r = false; break 'l624; }
} }
}
P::Bool(__r) }))) { __r = false; break 'l621; }
} }
}
P::Bool(__r) })))) {
return Ok(P::None);
}
cset(&c_full, rd(&v_cells)?);
} else {
if (!eq(chk(&v_nr)?, &(P::Int(1)))? || lt(&(P::Int(len(&(cget(&c_full)?))?)), &(P::Int(3)))? || !eq(&(P::Int(len(&(cget(&c_full)?))?)), &(P::Int(len(chk(&v_cells)?)?)))?) {
return Ok(P::None);
}
}
if truthy(&v_title) {
} else {
if true {
if !(truthy(&({ let mut __r = true;
'l627: {
{ let mut it628 = mkiter(&cget(&c_full)?)?; while let Some(x629) = it628.next() {
v_c__c114 = x629;
if !((truthy(&({ let mut __r = true;
'l630: {
{ let mut it631 = mkiter(&getitem_s(chk(&v_c__c114)?, "kids")?)?; while let Some(x632) = it631.next() {
v_k__c115 = x632;
if !(eq(&(getitem_s(chk(&v_k__c115)?, "t")?), &(k(6)))?) { __r = false; break 'l630; }
} }
}
P::Bool(__r) })) && le(&(P::Int(len(&(getitem_s(chk(&v_c__c114)?, "kids")?))?)), &(P::Int(3)))?)) { __r = false; break 'l627; }
} }
}
P::Bool(__r) }))) {
return Ok(P::None);
}
if gt(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l633: {
{ let mut it634 = mkiter(&cget(&c_full)?)?; while let Some(x635) = it634.next() {
v_c__c116 = x635;
{ let mut it636 = mkiter(&getitem_s(chk(&v_c__c116)?, "kids")?)?; while let Some(x637) = it636.next() {
v_k__c116 = x637;
__o.push(P::Int(len(&(m_get_s(chk(&v_k__c116)?, "text", Some(k(1)))?))?));
} }
} }
}
__o }, None)?), &(P::Int(150)))? {
return Ok(P::None);
}
} else {
if !(truthy(&({ let mut __r = true;
'l638: {
{ let mut it639 = mkiter(&cget(&c_full)?)?; while let Some(x640) = it639.next() {
v_c__c117 = x640;
if !((eq(&(P::Int(len(&(getitem_s(chk(&v_c__c117)?, "kids")?))?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(&(getitem_s(chk(&v_c__c117)?, "kids")?), &P::Int(0))?), "t")?), &(k(6)))? && !contains(&(m_get_s(&(getitem(&(getitem_s(chk(&v_c__c117)?, "kids")?), &P::Int(0))?), "text", Some(k(1)))?), &(k(5)))?)) { __r = false; break 'l638; }
} }
}
P::Bool(__r) }))) {
return Ok(P::None);
}
if gt(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l641: {
{ let mut it642 = mkiter(&cget(&c_full)?)?; while let Some(x643) = it642.next() {
v_c__c118 = x643;
__o.push(P::Int(len(&(m_get_s(&(getitem(&(getitem_s(chk(&v_c__c118)?, "kids")?), &P::Int(0))?), "text", Some(k(1)))?))?));
} }
}
__o }, None)?), &(P::Int(120)))? {
return Ok(P::None);
}
}
}
v_nxt = deepcopy(&v_nxt)?;
{ let mut it644 = mkiter(&{ let mut __o: Vec<P> = Vec::new();
'l646: {
{ let mut it647 = mkiter(&getitem_s(&v_nxt, "rows")?)?; while let Some(x648) = it647.next() {
v_row__c119 = x648;
{ let mut it649 = mkiter(&rd(&v_row__c119)?)?; while let Some(x650) = it649.next() {
v_c__c119 = x650;
__o.push(rd(&v_c__c119)?);
} }
} }
}
list(__o) })?; while let Some(x645) = it644.next() {
v_c = x645;
let a651 = f_degen_tables(getitem_s(chk(&v_c)?, "kids")?, P::Bool(true))?;
{ let __vv = a651.clone(); setitem_s(chk(&v_c)?, "kids", __vv)?; }
} }
v_nxt = f_merge_invisible_rows(f_merge_invisible_cells(f_merge_invisible_columns(v_nxt.clone())?)?)?;
v_nc2cells = { let mut __o: Vec<P> = Vec::new();
'l652: {
{ let mut it653 = mkiter(&getitem_s(&v_nxt, "rows")?)?; while let Some(x654) = it653.next() {
v_row__c120 = x654;
{ let mut it655 = mkiter(&rd(&v_row__c120)?)?; while let Some(x656) = it655.next() {
v_c__c120 = x656;
__o.push(rd(&v_c__c120)?);
} }
} }
}
list(__o) };
if truthy(&v_title) {
v_nc2cells = { let b657x0 = { let mut __o: Vec<P> = Vec::new();
'l658: {
{ let mut it659 = mkiter(&slice(&(getitem_s(&v_nxt, "rows")?), &P::Int(1), &P::None)?)?; while let Some(x660) = it659.next() {
v_row__c121 = x660;
{ let mut it661 = mkiter(&rd(&v_row__c121)?)?; while let Some(x662) = it661.next() {
v_c__c121 = x662;
__o.push(rd(&v_c__c121)?);
} }
} }
}
list(__o) }; if !truthy(&b657x0) { rd(&v_nc2cells)? } else { b657x0 } };
}
if (lt(&(P::Int(len(&(getitem_s(&v_nxt, "rows")?))?)), &(P::Int(2)))? || !(truthy(chk(&v_nc2cells)?))) {
return Ok(P::None);
}
if (truthy(&({ let mut __r = false;
'l663: {
{ let mut it664 = mkiter(&getitem_s(&v_nxt, "rows")?)?; while let Some(x665) = it664.next() {
v_row__c122 = x665;
if lt(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l666: {
{ let mut it667 = mkiter(&rd(&v_row__c122)?)?; while let Some(x668) = it667.next() {
v_c__c123 = x668;
if truthy(&(f__has_content(rd(&v_c__c123)?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(2)))? { __r = true; break 'l663; }
} }
}
P::Bool(__r) })) && !(truthy(&({ let mut __r = false;
'l669: {
{ let mut it670 = mkiter(&rd(&v_nc2cells)?)?; while let Some(x671) = it670.next() {
v_c__c124 = x671;
if gt(&(m_get_s(chk(&v_c__c124)?, "rs", Some(P::Int(1)))?), &(P::Int(1)))? { __r = true; break 'l669; }
} }
}
P::Bool(__r) })))) {
return Ok(P::None);
}
v_nc2 = { let b672x0 = m_get_s(&v_nxt, "ncols", None)?; if !truthy(&b672x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l673: {
{ let mut it674 = mkiter(&rd(&v_nc2cells)?)?; while let Some(x675) = it674.next() {
v_c__c125 = x675;
__o.push(add(&(getitem_s(chk(&v_c__c125)?, "c")?), &(m_get_s(chk(&v_c__c125)?, "cs", Some(P::Int(1)))?))?);
} }
}
__o }, None, None, true)? } else { b672x0 } };
v_nc = P::Int(len(&(cget(&c_full)?))?);
if (lt(chk(&v_nc2)?, chk(&v_nc)?)? || lt(chk(&v_nc2)?, &(P::Int(4)))?) {
return Ok(P::None);
}
v_spans = mul(&(list(vec![P::Int(1)])), chk(&v_nc)?)?;
v_spare = sub(chk(&v_nc2)?, chk(&v_nc)?)?;
v_order = list(b_sorted(items(&(list(b_range(as_i(&P::Int(0))?, as_i(&rd(&v_nc)?)?, as_i(&P::Int(1))?)?)))?, Some(&{ let c_full = c_full.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_i = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_k__c126 = P::Unb;
Ok(neg(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l676: {
{ let mut it677 = mkiter(&getitem_s(&(getitem(&(cget(&c_full)?), &v_i.clone())?), "kids")?)?; while let Some(x678) = it677.next() {
v_k__c126 = x678;
__o.push(P::Int(len(&(m_get_s(chk(&v_k__c126)?, "text", Some(k(1)))?))?));
} }
}
__o }, None)?))?)
})) }), false)?);
v_k = P::Int(0);
while gt(chk(&v_spare)?, &(P::Int(0)))? {
{ let o679 = rd(&v_spans)?; let k680 = getitem(chk(&v_order)?, &modulo(chk(&v_k)?, chk(&v_nc)?)?)?; let __cur = getitem(&o679, &k680)?; let __n = iadd(&__cur, &P::Int(1))?; setitem(&o679, &k680, __n)?; }
v_spare = sub(&rd(&v_spare)?, &P::Int(1))?;
v_k = iadd(&rd(&v_k)?, &P::Int(1))?;
}
if (truthy(&v_title) && truthy(&(P::Bool(hconv(&(P::None), "bandmerge")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) {
v_fs = list(b_sorted(items(&(cget(&c_full)?))?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?);
if (ge(&(P::Int(len(chk(&v_fs)?)?)), &(P::Int(3)))? && truthy(&({ let mut __r = true;
'l681: {
{ let mut it682 = mkiter(&rd(&v_fs)?)?; while let Some(x683) = it682.next() {
v_c__c127 = x683;
if !(!is_none(&(m_get_s(chk(&v_c__c127)?, "bv", None)?))) { __r = false; break 'l681; }
} }
}
P::Bool(__r) })) && truthy(&(f__fig_only(getitem(chk(&v_fs)?, &P::Int(0))?)?)) && truthy(&(f__fig_only(getitem(chk(&v_fs)?, &P::Int(-1))?)?)) && !(truthy(&({ let mut __r = true;
'l684: {
{ let mut it685 = mkiter(&rd(&v_fs)?)?; while let Some(x686) = it685.next() {
v_c__c128 = x686;
if !(truthy(&(f__fig_only(rd(&v_c__c128)?)?))) { __r = false; break 'l684; }
} }
}
P::Bool(__r) }))) && truthy(&({ let mut __r = true;
'l687: {
{ let mut it688 = mkiter(&list(b_zip(vec![items(chk(&v_fs)?)?, items(&(slice(chk(&v_fs)?, &P::Int(1), &P::None)?))?])))?; while let Some(x689) = it688.next() {
let u690 = unpack(&x689, 2)?;
v_a__c129 = u690[0].clone();
v_b2__c129 = u690[1].clone();
if !((!(truthy(&(getitem(&(getitem_s(chk(&v_a__c129)?, "bv")?), &P::Int(1))?))) && !(truthy(&(getitem(&(getitem_s(chk(&v_b2__c129)?, "bv")?), &P::Int(0))?))))) { __r = false; break 'l687; }
} }
}
P::Bool(__r) }))) {
v_n = b_dict_copy(&(getitem(chk(&v_fs)?, &P::Int(0))?))?;
let a691 = tup(vec![P::Int(0), P::Int(0), rd(&v_nc2)?, P::Int(1)]);
let u692 = unpack(&a691.clone(), 4)?;
{ let __vv = u692[0].clone(); setitem_s(chk(&v_n)?, "r", __vv)?; }
{ let __vv = u692[1].clone(); setitem_s(chk(&v_n)?, "c", __vv)?; }
{ let __vv = u692[2].clone(); setitem_s(chk(&v_n)?, "cs", __vv)?; }
{ let __vv = u692[3].clone(); setitem_s(chk(&v_n)?, "rs", __vv)?; }
let a693 = f__join_cells(rd(&v_fs)?)?;
{ let __vv = a693.clone(); setitem_s(chk(&v_n)?, "kids", __vv)?; }
let a700 = tup(vec![getitem(&(getitem_s(&(getitem(chk(&v_fs)?, &P::Int(0))?), "bv")?), &P::Int(0))?, getitem(&(getitem_s(&(getitem(chk(&v_fs)?, &P::Int(-1))?), "bv")?), &P::Int(1))?, { let mut __r = true;
'l694: {
{ let mut it695 = mkiter(&rd(&v_fs)?)?; while let Some(x696) = it695.next() {
v_c__c130 = x696;
if !(truthy(&(getitem(&(getitem_s(chk(&v_c__c130)?, "bv")?), &P::Int(2))?))) { __r = false; break 'l694; }
} }
}
P::Bool(__r) }, { let mut __r = true;
'l697: {
{ let mut it698 = mkiter(&rd(&v_fs)?)?; while let Some(x699) = it698.next() {
v_c__c131 = x699;
if !(truthy(&(getitem(&(getitem_s(chk(&v_c__c131)?, "bv")?), &P::Int(3))?))) { __r = false; break 'l697; }
} }
}
P::Bool(__r) }]);
{ let __vv = a700.clone(); setitem_s(chk(&v_n)?, "bv", __vv)?; }
let _ = k(33);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l701: {
{ let mut it702 = mkiter(&rd(&v_fs)?)?; while let Some(x703) = it702.next() {
v_c__c132 = x703;
__o.push(f__cell_text(rd(&v_c__c132)?)?);
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = sub(&(P::Int(len(chk(&v_fs)?)?)), &(P::Int(1)))?;
v_rows = add(&(list(vec![list(vec![rd(&v_n)?])])), &({ let mut __o: Vec<P> = Vec::new();
'l704: {
{ let mut it705 = mkiter(&getitem_s(&v_nxt, "rows")?)?; while let Some(x706) = it705.next() {
v_r__c133 = x706;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l707: {
{ let mut it708 = mkiter(&rd(&v_r__c133)?)?; while let Some(x709) = it708.next() {
v_c__c134 = x709;
__o.push({ let __d = b_dict_copy(chk(&v_c__c134)?)?; setitem_s(&__d, "r", add(&(getitem_s(chk(&v_c__c134)?, "r")?), &(P::Int(1)))?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) }))?;
v_out = b_dict_copy(&v_nxt)?;
let a710 = rd(&v_rows)?;
{ let __vv = a710.clone(); setitem_s(chk(&v_out)?, "rows", __vv)?; }
let a711 = rd(&v_nc2)?;
{ let __vv = a711.clone(); setitem_s(chk(&v_out)?, "ncols", __vv)?; }
return Ok(rd(&v_out)?);
}
}
let a712 = tup(vec![list(vec![]), P::Int(0)]);
let u713 = unpack(&a712.clone(), 2)?;
v_row = u713[0].clone();
v_col = u713[1].clone();
{ let mut it714 = mkiter(&list(b_sorted(items(&(cget(&c_full)?))?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?))?; let mut cn716: i64 = 0; while let Some(x715) = it714.next() {
v_i = P::Int(cn716);
v_c = x715;
cn716 += 1;
v_n = b_dict_copy(chk(&v_c)?)?;
let a717 = tup(vec![P::Int(0), rd(&v_col)?, getitem(chk(&v_spans)?, &rd(&v_i)?)?, P::Int(1)]);
let u718 = unpack(&a717.clone(), 4)?;
{ let __vv = u718[0].clone(); setitem_s(chk(&v_n)?, "r", __vv)?; }
{ let __vv = u718[1].clone(); setitem_s(chk(&v_n)?, "c", __vv)?; }
{ let __vv = u718[2].clone(); setitem_s(chk(&v_n)?, "cs", __vv)?; }
{ let __vv = u718[3].clone(); setitem_s(chk(&v_n)?, "rs", __vv)?; }
v_col = iadd(&rd(&v_col)?, &getitem(chk(&v_spans)?, &rd(&v_i)?)?)?;
let _ = m_append(chk(&v_row)?, rd(&v_n)?)?;
} }
v_rows = list(vec![rd(&v_row)?]);
{ let mut it719 = mkiter(&getitem_s(&v_nxt, "rows")?)?; while let Some(x720) = it719.next() {
v_r = x720;
let _ = m_append(chk(&v_rows)?, { let mut __o: Vec<P> = Vec::new();
'l721: {
{ let mut it722 = mkiter(&rd(&v_r)?)?; while let Some(x723) = it722.next() {
v_c__c135 = x723;
__o.push({ let __d = b_dict_copy(chk(&v_c__c135)?)?; setitem_s(&__d, "r", add(&(getitem_s(chk(&v_c__c135)?, "r")?), &(P::Int(1)))?)?; __d });
} }
}
list(__o) })?;
} }
v_out = b_dict_copy(&v_nxt)?;
let a724 = rd(&v_rows)?;
{ let __vv = a724.clone(); setitem_s(chk(&v_out)?, "rows", __vv)?; }
let a725 = rd(&v_nc2)?;
{ let __vv = a725.clone(); setitem_s(chk(&v_out)?, "ncols", __vv)?; }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__title_row_ok(mut v_b: P) -> R<P> {
let mut v_c__c136 = P::Unb;
let mut v_c__c137 = P::Unb;
let mut v_c__c139 = P::Unb;
let mut v_cells = P::Unb;
let mut v_figs = P::Unb;
let mut v_k__c136 = P::Unb;
let mut v_k__c138 = P::Unb;
let mut v_k__c139 = P::Unb;
let mut v_txt = P::Unb;
if !eq(&(P::Int(len(&(getitem_s(&v_b, "rows")?))?)), &(P::Int(1)))? {
return Ok(P::Bool(false));
}
v_cells = getitem(&(getitem_s(&v_b, "rows")?), &P::Int(0))?;
if !({ let c726 = P::Int(1); let c727 = P::Int(len(chk(&v_cells)?)?); if le(&c726, &c727)? { let c728 = P::Int(5); le(&c727, &c728)? } else { false } }) {
return Ok(P::Bool(false));
}
v_figs = b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l729: {
{ let mut it730 = mkiter(&rd(&v_cells)?)?; while let Some(x731) = it730.next() {
v_c__c136 = x731;
{ let mut it732 = mkiter(&getitem_s(chk(&v_c__c136)?, "kids")?)?; while let Some(x733) = it732.next() {
v_k__c136 = x733;
if contains(&(k(78)), &(getitem_s(chk(&v_k__c136)?, "t")?))? {
__o.push(P::Int(1));
}
} }
} }
}
__o }, None)?;
v_txt = { let mut __o: Vec<P> = Vec::new();
'l734: {
{ let mut it735 = mkiter(&rd(&v_cells)?)?; while let Some(x736) = it735.next() {
v_c__c137 = x736;
if truthy(&({ let mut __r = false;
'l737: {
{ let mut it738 = mkiter(&getitem_s(chk(&v_c__c137)?, "kids")?)?; while let Some(x739) = it738.next() {
v_k__c138 = x739;
if (eq(&(getitem_s(chk(&v_k__c138)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_k__c138)?, "text", Some(k(1)))?), 3)?))) { __r = true; break 'l737; }
} }
}
P::Bool(__r) })) {
__o.push(rd(&v_c__c137)?);
}
} }
}
list(__o) };
if truthy(&({ let mut __r = false;
'l740: {
{ let mut it741 = mkiter(&rd(&v_cells)?)?; while let Some(x742) = it741.next() {
v_c__c139 = x742;
{ let mut it743 = mkiter(&getitem_s(chk(&v_c__c139)?, "kids")?)?; while let Some(x744) = it743.next() {
v_k__c139 = x744;
if eq(&(getitem_s(chk(&v_k__c139)?, "t")?), &(k(21)))? { __r = true; break 'l740; }
} }
} }
}
P::Bool(__r) })) {
return Ok(P::Bool(false));
}
return Ok({ let b745x0 = P::Bool(ge(chk(&v_figs)?, &(P::Int(1)))?); if truthy(&b745x0) { let b745x1 = P::Bool(eq(&(P::Int(len(chk(&v_txt)?)?)), &(P::Int(1)))?); if truthy(&b745x1) { P::Bool(le(&(P::Int(len(&(f__cell_text(getitem(chk(&v_txt)?, &P::Int(0))?)?))?)), &(P::Int(30)))?) } else { b745x1 } } else { b745x0 } });
Ok(P::None)
}

pub fn f__hwp_titlecell(mut v_blocks: P) -> R<P> {
let mut v__p0 = P::Unb;
let mut v__p1 = P::Unb;
let mut v__szf = P::Unb;
let mut v_b = P::Unb;
let mut v_bi = P::Unb;
let mut v_c = P::Unb;
let mut v_c__c141 = P::Unb;
let mut v_c__c143 = P::Unb;
let mut v_c__c148 = P::Unb;
let mut v_c__c154 = P::Unb;
let mut v_cov = P::Unb;
let mut v_cut = P::Unb;
let mut v_cuts = P::Unb;
let mut v_head = P::Unb;
let mut v_i = P::Unb;
let mut v_i__c142 = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c145 = P::Unb;
let mut v_k__c146 = P::Unb;
let mut v_k__c150 = P::Unb;
let mut v_k__c151 = P::Unb;
let mut v_k__c152 = P::Unb;
let mut v_kp = P::Unb;
let mut v_ncol = P::Unb;
let mut v_nt = P::Unb;
let mut v_ok = P::Unb;
let mut v_out = P::Unb;
let mut v_part = P::Unb;
let mut v_ps = P::Unb;
let mut v_r__c144 = P::Unb;
let mut v_r__c147 = P::Unb;
let mut v_r__c149 = P::Unb;
let mut v_r__c150 = P::Unb;
let mut v_r__c153 = P::Unb;
let mut v_ri__c147 = P::Unb;
let mut v_ri__c153 = P::Unb;
let mut v_row = P::Unb;
let mut v_row__c141 = P::Unb;
let mut v_row__c142 = P::Unb;
let mut v_rows = P::Unb;
let mut v_szf = P::Unb;
let mut v_tail = P::Unb;
let mut v_tx = P::Unb;
let mut v_x__c140 = P::Unb;
v_out = list(vec![]);
{ let mut it746 = mkiter(&v_blocks.clone())?; let mut cn748: i64 = 0; while let Some(x747) = it746.next() {
v_bi = P::Int(cn748);
v_b = x747;
cn748 += 1;
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? || gt(chk(&v_bi)?, &(P::Int(5)))? || truthy(&({ let mut __r = false;
'l749: {
{ let mut it750 = mkiter(&slice(&v_blocks, &P::None, &rd(&v_bi)?)?)?; while let Some(x751) = it750.next() {
v_x__c140 = x751;
if (eq(&(getitem_s(chk(&v_x__c140)?, "t")?), &(k(6)))? && gt(&(P::Int(len(&(m_strip(&(m_get_s(chk(&v_x__c140)?, "text", Some(k(1)))?), 3)?))?)), &(P::Int(60)))?) { __r = true; break 'l749; }
} }
}
P::Bool(__r) }))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_rows = { let b752x0 = m_get_s(chk(&v_b)?, "rows", None)?; if !truthy(&b752x0) { list(vec![]) } else { b752x0 } };
v_ncol = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l753: {
{ let mut it754 = mkiter(&rd(&v_rows)?)?; while let Some(x755) = it754.next() {
v_row__c141 = x755;
{ let mut it756 = mkiter(&rd(&v_row__c141)?)?; while let Some(x757) = it756.next() {
v_c__c141 = x757;
__o.push(add(&(getitem_s(chk(&v_c__c141)?, "c")?), &(m_get_s(chk(&v_c__c141)?, "cs", Some(P::Int(1)))?))?);
} }
} }
}
__o }, None, Some(&P::Int(1)), true)?;
v_cov = set_from(vec![])?;
{ let mut it758 = mkiter(&rd(&v_rows)?)?; let mut cn760: i64 = 0; while let Some(x759) = it758.next() {
v_i = P::Int(cn760);
v_row = x759;
cn760 += 1;
{ let mut it761 = mkiter(&rd(&v_row)?)?; while let Some(x762) = it761.next() {
v_c = x762;
{ let ra765 = as_i(&add(chk(&v_i)?, &(P::Int(1)))?)?; let rb766 = as_i(&add(chk(&v_i)?, &(m_get_s(chk(&v_c)?, "rs", Some(P::Int(1)))?))?)?; let rc767 = as_i(&P::Int(1))?; if rc767 == 0 { return err("range step"); } let mut it763 = ra765 - rc767;
loop { it763 += rc767; if (rc767 > 0 && it763 >= rb766) || (rc767 < 0 && it763 <= rb766) { break; }
v_k = P::Int(it763);
let _ = meth(chk(&v_cov)?, "add", &[rd(&v_k)?], &[])?;
} }
} }
} }
v_cuts = { let mut __o: Vec<P> = Vec::new();
'l768: {
{ let mut it769 = mkiter(&rd(&v_rows)?)?; let mut cn771: i64 = 0; while let Some(x770) = it769.next() {
v_i__c142 = P::Int(cn771);
v_row__c142 = x770;
cn771 += 1;
if ({ let c772 = P::Int(0); let c773 = rd(&v_i__c142)?; if lt(&c772, &c773)? { let c774 = sub(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(1)))?; lt(&c773, &c774)? } else { false } } && !contains(chk(&v_cov)?, chk(&v_i__c142)?)? && truthy(&({ let mut __r = true;
'l775: {
{ let mut it776 = mkiter(&rd(&v_row__c142)?)?; while let Some(x777) = it776.next() {
v_c__c143 = x777;
if !((eq(&(m_get_s(chk(&v_c__c143)?, "rs", Some(P::Int(1)))?), &(P::Int(1)))? && !(truthy(&(f__has_content(rd(&v_c__c143)?)?))))) { __r = false; break 'l775; }
} }
}
P::Bool(__r) }))) {
__o.push(rd(&v_i__c142)?);
}
} }
}
list(__o) };
if (lt(chk(&v_ncol)?, &(P::Int(2)))? || !(truthy(chk(&v_cuts)?)) || lt(&(getitem(chk(&v_cuts)?, &P::Int(-1))?), &(P::Int(2)))?) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_cut = getitem(chk(&v_cuts)?, &P::Int(-1))?;
let a778 = tup(vec![slice(chk(&v_rows)?, &P::None, &rd(&v_cut)?)?, slice(chk(&v_rows)?, &add(chk(&v_cut)?, &(P::Int(1)))?, &P::None)?]);
let u779 = unpack(&a778.clone(), 2)?;
v_head = u779[0].clone();
v_tail = u779[1].clone();
if (truthy(&(P::Bool(hconv(&(P::None), "tabnote")?))) && eq(&(P::Int(len(chk(&v_tail)?)?)), &(P::Int(3)))? && truthy(&({ let mut __r = true;
'l780: {
{ let mut it781 = mkiter(&rd(&v_tail)?)?; while let Some(x782) = it781.next() {
v_r__c144 = x782;
if !((eq(&(P::Int(len(chk(&v_r__c144)?)?)), &(P::Int(1)))? && ge(&(m_get_s(&(getitem(chk(&v_r__c144)?, &P::Int(0))?), "cs", Some(P::Int(1)))?), chk(&v_ncol)?)? && eq(&(m_get_s(&(getitem(chk(&v_r__c144)?, &P::Int(0))?), "rs", Some(P::Int(1)))?), &(P::Int(1)))?)) { __r = false; break 'l780; }
} }
}
P::Bool(__r) }))) {
v__p0 = { let mut __o: Vec<P> = Vec::new();
'l783: {
{ let mut it784 = mkiter(&getitem_s(&(getitem(&(getitem(chk(&v_tail)?, &P::Int(0))?), &P::Int(0))?), "kids")?)?; while let Some(x785) = it784.next() {
v_k__c145 = x785;
if (!eq(&(getitem_s(chk(&v_k__c145)?, "t")?), &(k(6)))? || truthy(&(m_strip(&(m_get_s(chk(&v_k__c145)?, "text", Some(k(1)))?), 3)?))) {
__o.push(rd(&v_k__c145)?);
}
} }
}
list(__o) };
v__p1 = { let mut __o: Vec<P> = Vec::new();
'l786: {
{ let mut it787 = mkiter(&getitem_s(&(getitem(&(getitem(chk(&v_tail)?, &P::Int(1))?), &P::Int(0))?), "kids")?)?; while let Some(x788) = it787.next() {
v_k__c146 = x788;
if (!eq(&(getitem_s(chk(&v_k__c146)?, "t")?), &(k(6)))? || truthy(&(m_strip(&(m_get_s(chk(&v_k__c146)?, "text", Some(k(1)))?), 3)?))) {
__o.push(rd(&v_k__c146)?);
}
} }
}
list(__o) };
v__szf = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok({ let b789x0 = m_get_s(&({ let b790x0 = m_get_s(&v_k, "style", None)?; if !truthy(&b790x0) { dict_from(vec![])? } else { b790x0 } }), "size", None)?; if !truthy(&b789x0) { P::Int(0) } else { b789x0 } })
})) };
if (eq(&(P::Int(len(chk(&v__p0)?)?)), &(P::Int(1)))? && eq(&(P::Int(len(chk(&v__p1)?)?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(chk(&v__p0)?, &P::Int(0))?), "t")?), &(k(6)))? && eq(&(getitem_s(&(getitem(chk(&v__p1)?, &P::Int(0))?), "t")?), &(k(6)))? && truthy(&(m_rx(glr(74), 2, &m_get_s(&(getitem(chk(&v__p0)?, &P::Int(0))?), "text", Some(k(1)))?)?)) && eq(&(m_get_s(&({ let b791x0 = m_get_s(&(getitem(chk(&v__p1)?, &P::Int(0))?), "pinfo", None)?; if !truthy(&b791x0) { dict_from(vec![])? } else { b791x0 } }), "align", None)?), &(k(79)))? && gt(&(call(&rd(&v__szf)?, &[getitem(chk(&v__p1)?, &P::Int(0))?])?), &(call(&rd(&v__szf)?, &[getitem(chk(&v__p0)?, &P::Int(0))?])?))? && ge(&(call(&rd(&v__szf)?, &[getitem(chk(&v__p1)?, &P::Int(0))?])?), &(P::Int(14)))?) {
let _ = k(80);
let _ = slice(&(m_get_s(&(getitem(chk(&v__p1)?, &P::Int(0))?), "text", Some(k(1)))?), &P::None, &P::Int(80))?;
let _ = P::Int(3);
let _ = P::Bool(true);
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", rd(&v_head)?)?; __d })?;
{ let mut it792 = mkiter(&tup(vec![slice(chk(&v_tail)?, &P::None, &P::Int(2))?, slice(chk(&v_tail)?, &P::Int(2), &P::None)?]))?; while let Some(x793) = it792.next() {
v_part = x793;
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", { let mut __o: Vec<P> = Vec::new();
'l794: {
{ let mut it795 = mkiter(&rd(&v_part)?)?; let mut cn797: i64 = 0; while let Some(x796) = it795.next() {
v_ri__c147 = P::Int(cn797);
v_r__c147 = x796;
cn797 += 1;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l798: {
{ let mut it799 = mkiter(&rd(&v_r__c147)?)?; while let Some(x800) = it799.next() {
v_c__c148 = x800;
__o.push({ let __d = b_dict_copy(chk(&v_c__c148)?)?; setitem_s(&__d, "r", rd(&v_ri__c147)?)?; setitem_s(&__d, "c", P::Int(0))?; setitem_s(&__d, "cs", P::Int(1))?; __d });
} }
}
list(__o) });
} }
}
list(__o) })?; setitem_s(&__d, "ncols", P::Int(1))?; __d })?;
} }
continue;
}
}
v_ok = { let b801x0 = P::Bool({ let c802 = P::Int(1); let c803 = P::Int(len(chk(&v_tail)?)?); if le(&c802, &c803)? { let c804 = P::Int(2); le(&c803, &c804)? } else { false } }); if truthy(&b801x0) { { let mut __r = true;
'l805: {
{ let mut it806 = mkiter(&rd(&v_tail)?)?; while let Some(x807) = it806.next() {
v_r__c149 = x807;
if !((eq(&(P::Int(len(chk(&v_r__c149)?)?)), &(P::Int(1)))? && ge(&(m_get_s(&(getitem(chk(&v_r__c149)?, &P::Int(0))?), "cs", Some(P::Int(1)))?), chk(&v_ncol)?)? && eq(&(m_get_s(&(getitem(chk(&v_r__c149)?, &P::Int(0))?), "rs", Some(P::Int(1)))?), &(P::Int(1)))?)) { __r = false; break 'l805; }
} }
}
P::Bool(__r) } } else { b801x0 } };
if truthy(chk(&v_ok)?) {
v_ps = { let mut __o: Vec<P> = Vec::new();
'l808: {
{ let mut it809 = mkiter(&rd(&v_tail)?)?; while let Some(x810) = it809.next() {
v_r__c150 = x810;
{ let mut it811 = mkiter(&getitem_s(&(getitem(chk(&v_r__c150)?, &P::Int(0))?), "kids")?)?; while let Some(x812) = it811.next() {
v_k__c150 = x812;
if (!eq(&(getitem_s(chk(&v_k__c150)?, "t")?), &(k(6)))? || truthy(&(m_strip(&(m_get_s(chk(&v_k__c150)?, "text", Some(k(1)))?), 3)?))) {
__o.push(rd(&v_k__c150)?);
}
} }
} }
}
list(__o) };
v_ok = { let b813x0 = P::Bool(truthy(chk(&v_ps)?)); if truthy(&b813x0) { { let mut __r = true;
'l814: {
{ let mut it815 = mkiter(&rd(&v_ps)?)?; while let Some(x816) = it815.next() {
v_k__c151 = x816;
if !((eq(&(getitem_s(chk(&v_k__c151)?, "t")?), &(k(6)))? && !(truthy(&(m_get_s(chk(&v_k__c151)?, "list", None)?))))) { __r = false; break 'l814; }
} }
}
P::Bool(__r) } } else { b813x0 } };
}
if truthy(chk(&v_ok)?) {
v_szf = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok({ let b817x0 = m_get_s(&({ let b818x0 = m_get_s(&v_k, "style", None)?; if !truthy(&b818x0) { dict_from(vec![])? } else { b818x0 } }), "size", None)?; if !truthy(&b817x0) { P::Int(0) } else { b817x0 } })
})) };
v_kp = b_minmax(items(chk(&v_ps)?)?, Some(&rd(&v_szf)?), None, true)?;
v_tx = m_strip(&({ let b819x0 = m_get_s(chk(&v_kp)?, "text", None)?; if !truthy(&b819x0) { k(1) } else { b819x0 } }), 3)?;
v_ok = { let b820x0 = P::Bool(eq(&(m_get_s(&({ let b821x0 = m_get_s(chk(&v_kp)?, "pinfo", None)?; if !truthy(&b821x0) { dict_from(vec![])? } else { b821x0 } }), "align", None)?), &(k(79)))?); if truthy(&b820x0) { let b820x1 = P::Bool({ let c822 = P::Int(8); let c823 = P::Int(len(chk(&v_tx)?)?); if le(&c822, &c823)? { let c824 = P::Int(200); le(&c823, &c824)? } else { false } }); if truthy(&b820x1) { let b820x2 = P::Bool(!(truthy(&(m_startswith(chk(&v_tx)?, &k(81), true)?)))); if truthy(&b820x2) { let b820x3 = P::Bool(!contains(chk(&v_tx)?, &(k(82)))?); if truthy(&b820x3) { { let mut __r = true;
'l825: {
{ let mut it826 = mkiter(&rd(&v_ps)?)?; while let Some(x827) = it826.next() {
v_k__c152 = x827;
if !is(chk(&v_k__c152)?, chk(&v_kp)?) {
if !(gt(&(call(&rd(&v_szf)?, &[rd(&v_kp)?])?), &(call(&rd(&v_szf)?, &[rd(&v_k__c152)?])?))?) { __r = false; break 'l825; }
}
} }
}
P::Bool(__r) } } else { b820x3 } } else { b820x2 } } else { b820x1 } } else { b820x0 } };
}
if !(truthy(chk(&v_ok)?)) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
let _ = k(80);
let _ = slice(chk(&v_tx)?, &P::None, &P::Int(80))?;
let _ = P::Int(len(chk(&v_tail)?)?);
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", rd(&v_head)?)?; __d })?;
v_nt = { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", { let mut __o: Vec<P> = Vec::new();
'l828: {
{ let mut it829 = mkiter(&rd(&v_tail)?)?; let mut cn831: i64 = 0; while let Some(x830) = it829.next() {
v_ri__c153 = P::Int(cn831);
v_r__c153 = x830;
cn831 += 1;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l832: {
{ let mut it833 = mkiter(&rd(&v_r__c153)?)?; while let Some(x834) = it833.next() {
v_c__c154 = x834;
__o.push({ let __d = b_dict_copy(chk(&v_c__c154)?)?; setitem_s(&__d, "r", rd(&v_ri__c153)?)?; setitem_s(&__d, "c", P::Int(0))?; setitem_s(&__d, "cs", P::Int(1))?; __d });
} }
}
list(__o) });
} }
}
list(__o) })?; setitem_s(&__d, "ncols", P::Int(1))?; __d };
let _ = m_append(chk(&v_out)?, rd(&v_nt)?)?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__hwp_titletab(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_bi = P::Unb;
let mut v_c__c156 = P::Unb;
let mut v_done = P::Unb;
let mut v_flat = P::Unb;
let mut v_k__c158 = P::Unb;
let mut v_k__c159 = P::Unb;
let mut v_k__c160 = P::Unb;
let mut v_k__c161 = P::Unb;
let mut v_kids = P::Unb;
let mut v_kp = P::Unb;
let mut v_ncol = P::Unb;
let mut v_ok = P::Unb;
let mut v_out = P::Unb;
let mut v_ps = P::Unb;
let mut v_r__c157 = P::Unb;
let mut v_r__c158 = P::Unb;
let mut v_rest = P::Unb;
let mut v_row__c156 = P::Unb;
let mut v_rows = P::Unb;
let mut v_szf = P::Unb;
let mut v_tx = P::Unb;
let mut v_x__c155 = P::Unb;
let mut v_x__c162 = P::Unb;
let mut v_x__c163 = P::Unb;
v_out = list(vec![]);
v_done = P::Bool(false);
{ let mut it835 = mkiter(&v_blocks.clone())?; let mut cn837: i64 = 0; while let Some(x836) = it835.next() {
v_bi = P::Int(cn837);
v_b = x836;
cn837 += 1;
if (truthy(chk(&v_done)?) || !eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? || gt(chk(&v_bi)?, &(P::Int(5)))? || truthy(&({ let mut __r = false;
'l838: {
{ let mut it839 = mkiter(&slice(&v_blocks, &P::None, &rd(&v_bi)?)?)?; while let Some(x840) = it839.next() {
v_x__c155 = x840;
if (eq(&(getitem_s(chk(&v_x__c155)?, "t")?), &(k(6)))? && gt(&(P::Int(len(&(m_strip(&(m_get_s(chk(&v_x__c155)?, "text", Some(k(1)))?), 3)?))?)), &(P::Int(60)))?) { __r = true; break 'l838; }
} }
}
P::Bool(__r) }))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_rows = { let b841x0 = m_get_s(chk(&v_b)?, "rows", None)?; if !truthy(&b841x0) { list(vec![]) } else { b841x0 } };
v_ncol = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l842: {
{ let mut it843 = mkiter(&rd(&v_rows)?)?; while let Some(x844) = it843.next() {
v_row__c156 = x844;
{ let mut it845 = mkiter(&rd(&v_row__c156)?)?; while let Some(x846) = it845.next() {
v_c__c156 = x846;
__o.push(add(&(getitem_s(chk(&v_c__c156)?, "c")?), &(m_get_s(chk(&v_c__c156)?, "cs", Some(P::Int(1)))?))?);
} }
} }
}
__o }, None, Some(&P::Int(1)), true)?;
if (!eq(chk(&v_ncol)?, &(P::Int(1)))? || !({ let c847 = P::Int(1); let c848 = P::Int(len(chk(&v_rows)?)?); if le(&c847, &c848)? { let c849 = P::Int(2); le(&c848, &c849)? } else { false } }) || truthy(&({ let mut __r = false;
'l850: {
{ let mut it851 = mkiter(&rd(&v_rows)?)?; while let Some(x852) = it851.next() {
v_r__c157 = x852;
if (!eq(&(P::Int(len(chk(&v_r__c157)?)?)), &(P::Int(1)))? || !eq(&(m_get_s(&(getitem(chk(&v_r__c157)?, &P::Int(0))?), "rs", Some(P::Int(1)))?), &(P::Int(1)))?) { __r = true; break 'l850; }
} }
}
P::Bool(__r) }))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_kids = { let mut __o: Vec<P> = Vec::new();
'l853: {
{ let mut it854 = mkiter(&rd(&v_rows)?)?; while let Some(x855) = it854.next() {
v_r__c158 = x855;
{ let mut it856 = mkiter(&getitem_s(&(getitem(chk(&v_r__c158)?, &P::Int(0))?), "kids")?)?; while let Some(x857) = it856.next() {
v_k__c158 = x857;
__o.push(rd(&v_k__c158)?);
} }
} }
}
list(__o) };
if truthy(&({ let mut __r = false;
'l858: {
{ let mut it859 = mkiter(&rd(&v_kids)?)?; while let Some(x860) = it859.next() {
v_k__c159 = x860;
if !contains(&(k(83)), &(getitem_s(chk(&v_k__c159)?, "t")?))? { __r = true; break 'l858; }
} }
}
P::Bool(__r) })) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_ps = { let mut __o: Vec<P> = Vec::new();
'l861: {
{ let mut it862 = mkiter(&rd(&v_kids)?)?; while let Some(x863) = it862.next() {
v_k__c160 = x863;
if (eq(&(getitem_s(chk(&v_k__c160)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_k__c160)?, "text", Some(k(1)))?), 3)?))) {
__o.push(rd(&v_k__c160)?);
}
} }
}
list(__o) };
if !(truthy(chk(&v_ps)?)) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_szf = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok({ let b864x0 = m_get_s(&({ let b865x0 = m_get_s(&v_k, "style", None)?; if !truthy(&b865x0) { dict_from(vec![])? } else { b865x0 } }), "size", None)?; if !truthy(&b864x0) { P::Int(0) } else { b864x0 } })
})) };
v_kp = getitem(chk(&v_ps)?, &P::Int(0))?;
if gt(&(P::Int(len(chk(&v_ps)?)?)), &(P::Int(2)))? {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
if (truthy(&(P::Bool(hconv(&(P::None), "tabnote")?))) && eq(&(P::Int(len(chk(&v_ps)?)?)), &(P::Int(2)))? && truthy(&(m_rx(glr(74), 2, &m_get_s(&(getitem(chk(&v_ps)?, &P::Int(0))?), "text", Some(k(1)))?)?))) {
v_kp = getitem(chk(&v_ps)?, &P::Int(1))?;
}
v_tx = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_kp)?, "text", Some(k(1)))?, None)?), 3)?;
v_flat = rx_sub(glr(29), &k(1), &rd(&v_tx)?, None)?;
v_ok = { let b866x0 = P::Bool(eq(&(m_get_s(&({ let b867x0 = m_get_s(chk(&v_kp)?, "pinfo", None)?; if !truthy(&b867x0) { dict_from(vec![])? } else { b867x0 } }), "align", None)?), &(k(79)))?); if truthy(&b866x0) { let b866x1 = P::Bool(ge(&(call(&rd(&v_szf)?, &[rd(&v_kp)?])?), &(P::Int(14)))?); if truthy(&b866x1) { let b866x2 = { let mut __r = true;
'l868: {
{ let mut it869 = mkiter(&rd(&v_ps)?)?; while let Some(x870) = it869.next() {
v_k__c161 = x870;
if !(ge(&(call(&rd(&v_szf)?, &[rd(&v_kp)?])?), &(call(&rd(&v_szf)?, &[rd(&v_k__c161)?])?))?) { __r = false; break 'l868; }
} }
}
P::Bool(__r) }; if truthy(&b866x2) { let b866x3 = P::Bool(le(&(P::Int(9)), &(P::Int(len(chk(&v_flat)?)?)))?); if truthy(&b866x3) { let b866x4 = P::Bool(le(&(P::Int(len(chk(&v_tx)?)?)), &(P::Int(200)))?); if truthy(&b866x4) { let b866x5 = P::Bool(!(truthy(&(m_startswith(chk(&v_tx)?, &k(84), true)?)))); if truthy(&b866x5) { let b866x6 = P::Bool(!contains(chk(&v_tx)?, &(k(82)))?); if truthy(&b866x6) { let b866x7 = P::Bool(!(truthy(&(m_get_s(chk(&v_kp)?, "list", None)?)))); if truthy(&b866x7) { P::Bool(!(truthy(&(m_rx(glr(290), 2, &rd(&v_tx)?)?)))) } else { b866x7 } } else { b866x6 } } else { b866x5 } } else { b866x4 } } else { b866x3 } } else { b866x2 } } else { b866x1 } } else { b866x0 } };
if truthy(chk(&v_ok)?) {
v_rest = { let mut __o: Vec<P> = Vec::new();
'l871: {
{ let mut it872 = mkiter(&slice(&v_blocks, &P::None, &rd(&v_bi)?)?)?; while let Some(x873) = it872.next() {
v_x__c162 = x873;
if (eq(&(getitem_s(chk(&v_x__c162)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_x__c162)?, "text", Some(k(1)))?), 3)?)) && !(truthy(&(m_get_s(chk(&v_x__c162)?, "_mast", None)?)))) {
__o.push(rd(&v_x__c162)?);
}
} }
}
list(__o) };
v_ok = { let mut __r = true;
'l874: {
{ let mut it875 = mkiter(&rd(&v_rest)?)?; while let Some(x876) = it875.next() {
v_x__c163 = x876;
if !(lt(&(call(&rd(&v_szf)?, &[rd(&v_x__c163)?])?), &(call(&rd(&v_szf)?, &[rd(&v_kp)?])?))?) { __r = false; break 'l874; }
} }
}
P::Bool(__r) };
}
if !(truthy(chk(&v_ok)?)) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
let _ = k(85);
let _ = slice(chk(&v_tx)?, &P::None, &P::Int(80))?;
let _ = P::Int(len(chk(&v_rows)?)?);
let _ = P::Int(len(chk(&v_ps)?)?);
let a877 = P::Bool(true);
{ let __vv = a877.clone(); setitem_s(chk(&v_kp)?, "_tabtitle", __vv)?; }
if !is(chk(&v_kp)?, &(getitem(chk(&v_ps)?, &P::Int(0))?)) {
let a878 = P::Bool(true);
{ let __vv = a878.clone(); setitem_s(chk(&v_kp)?, "_tsz", __vv)?; }
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
v_done = P::Bool(true);
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__hwp_artsplit(mut v_blocks: P, mut v_st: P) -> R<P> {
let mut v____c166 = P::Unb;
let mut v_acc = P::Unb;
let mut v_b = P::Unb;
let mut v_bd = P::Unb;
let mut v_bd__c164 = P::Unb;
let mut v_bd__c166 = P::Unb;
let mut v_hb = P::Unb;
let mut v_head_txt = P::Unb;
let mut v_hsz = P::Unb;
let mut v_k = P::Unb;
let mut v_kk__c167 = P::Unb;
let mut v_kk__c168 = P::Unb;
let mut v_m = P::Unb;
let mut v_n_head = P::Unb;
let mut v_ok = P::Unb;
let mut v_out = P::Unb;
let mut v_rest_segs = P::Unb;
let mut v_rs = P::Unb;
let mut v_sz = P::Unb;
let mut v_sz__c164 = P::Unb;
let mut v_t = P::Unb;
let mut v_t__c164 = P::Unb;
let mut v_tail_txt = P::Unb;
let mut v_top = P::Unb;
let mut v_txt = P::Unb;
let mut v_v__c167 = P::Unb;
let mut v_v__c168 = P::Unb;
let mut v_x__c165 = P::Unb;
v_top = P::Bool(is_none(&v_st));
if truthy(chk(&v_top)?) {
v_st = list(vec![]);
}
v_out = list(vec![]);
{ let mut it879 = mkiter(&v_blocks.clone())?; while let Some(x880) = it879.next() {
v_b = x880;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a881 = f__hwp_artsplit(getitem_s(chk(&v_b)?, "kids")?, v_st.clone())?;
{ let __vv = a881.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? || truthy(&(m_get_s(chk(&v_b)?, "list", None)?)) || truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?)) || !eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))?) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_m = m_rx(glr(289), 0, &m_get_s(chk(&v_b)?, "text", Some(k(1)))?)?;
v_rs = { let mut __o: Vec<P> = Vec::new();
'l882: {
{ let mut it883 = mkiter(&{ let b885x0 = m_get_s(&({ let b886x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b886x0) { dict_from(vec![])? } else { b886x0 } }), "rsegs", None)?; if !truthy(&b885x0) { list(vec![]) } else { b885x0 } })?; while let Some(x884) = it883.next() {
let u887 = unpack(&x884, 3)?;
v_t__c164 = u887[0].clone();
v_sz__c164 = u887[1].clone();
v_bd__c164 = u887[2].clone();
if truthy(chk(&v_t__c164)?) {
__o.push(tup(vec![rd(&v_t__c164)?, rd(&v_sz__c164)?, rd(&v_bd__c164)?]));
}
} }
}
list(__o) };
if (!(truthy(chk(&v_m)?)) || !(truthy(chk(&v_rs)?))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
let a888 = tup(vec![meth(chk(&v_m)?, "end", &[], &[])?, P::Int(0), P::Bool(true), P::Int(0)]);
let u889 = unpack(&a888.clone(), 4)?;
v_n_head = u889[0].clone();
v_acc = u889[1].clone();
v_ok = u889[2].clone();
v_hsz = u889[3].clone();
v_txt = getitem_s(chk(&v_b)?, "text")?;
v_head_txt = m_strip(&(slice(chk(&v_txt)?, &P::None, &rd(&v_n_head)?)?), 3)?;
v_k = P::Int(0);
{ let mut it890 = mkiter(&rd(&v_rs)?)?; while let Some(x891) = it890.next() {
let u892 = unpack(&x891, 3)?;
v_t = u892[0].clone();
v_sz = u892[1].clone();
v_bd = u892[2].clone();
if ge(chk(&v_acc)?, chk(&v_n_head)?)? {
break;
}
if (truthy(&(m_strip(chk(&v_t)?, 3)?)) && !(truthy(chk(&v_bd)?))) {
v_ok = P::Bool(false);
}
if truthy(&(m_strip(chk(&v_t)?, 3)?)) {
v_hsz = b_minmax(vec![rd(&v_hsz)?, { let b893x0 = rd(&v_sz)?; if !truthy(&b893x0) { P::Int(0) } else { b893x0 } }], None, None, true)?;
}
v_acc = iadd(&rd(&v_acc)?, &P::Int(len(chk(&v_t)?)?))?;
v_k = iadd(&rd(&v_k)?, &P::Int(1))?;
} }
v_rest_segs = { let mut __o: Vec<P> = Vec::new();
'l894: {
{ let mut it895 = mkiter(&slice(chk(&v_rs)?, &rd(&v_k)?, &P::None)?)?; while let Some(x896) = it895.next() {
v_x__c165 = x896;
if truthy(&(m_strip(&(getitem(chk(&v_x__c165)?, &P::Int(0))?), 3)?)) {
__o.push(rd(&v_x__c165)?);
}
} }
}
list(__o) };
v_tail_txt = m_strip(&(slice(chk(&v_txt)?, &rd(&v_n_head)?, &P::None)?), 3)?;
if (!(truthy(chk(&v_ok)?)) || !(truthy(chk(&v_rest_segs)?)) || !(truthy(chk(&v_tail_txt)?)) || truthy(&({ let mut __r = false;
'l897: {
{ let mut it898 = mkiter(&slice(chk(&v_rest_segs)?, &P::None, &P::Int(1))?)?; while let Some(x899) = it898.next() {
let u900 = unpack(&x899, 3)?;
v____c166 = u900[0].clone();
v____c166 = u900[1].clone();
v_bd__c166 = u900[2].clone();
if truthy(chk(&v_bd__c166)?) { __r = true; break 'l897; }
} }
}
P::Bool(__r) })) || (gt(chk(&v_acc)?, &(add(chk(&v_n_head)?, &(P::Int(1)))?))? && false)) {
if (truthy(chk(&v_ok)?) && !(truthy(chk(&v_tail_txt)?)) && truthy(chk(&v_k)?)) {
let _ = m_append(&v_st, rd(&v_b)?)?;
let a901 = P::Bool(true);
{ let __vv = a901.clone(); setitem_s(chk(&v_b)?, "_art", __vv)?; }
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
let _ = m_append(&v_st, rd(&v_b)?)?;
v_hb = { let __d = b_dict_copy(&({ let mut __o: Vec<(P, P)> = Vec::new();
'l902: {
{ let en905 = dict_entries(chk(&v_b)?)?; for (e906k, e906v) in en905.into_iter() {
v_kk__c167 = e906k;
v_v__c167 = e906v;
if !contains(&(k(86)), chk(&v_kk__c167)?)? {
{ let __k = rd(&v_kk__c167)?; let __v = rd(&v_v__c167)?; __o.push((__k, __v)); }
}
} }
}
dict_from(__o)? }))?; setitem_s(&__d, "text", rd(&v_head_txt)?)?; setitem_s(&__d, "_art", P::Bool(true))?; setitem_s(&__d, "style", { let __d = b_dict_copy(&({ let b907x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b907x0) { dict_from(vec![])? } else { b907x0 } }))?; setitem_s(&__d, "bold", P::Bool(true))?; dict_merge(&__d, &if truthy(chk(&v_hsz)?) { dict_from(vec![(k(87), rd(&v_hsz)?)])? } else { dict_from(vec![])? })?; __d })?; __d };
let _ = m_append(chk(&v_out)?, rd(&v_hb)?)?;
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(&({ let mut __o: Vec<(P, P)> = Vec::new();
'l908: {
{ let en911 = dict_entries(chk(&v_b)?)?; for (e912k, e912v) in en911.into_iter() {
v_kk__c168 = e912k;
v_v__c168 = e912v;
if !contains(&(k(86)), chk(&v_kk__c168)?)? {
{ let __k = rd(&v_kk__c168)?; let __v = rd(&v_v__c168)?; __o.push((__k, __v)); }
}
} }
}
dict_from(__o)? }))?; setitem_s(&__d, "text", rd(&v_tail_txt)?)?; setitem_s(&__d, "_nomerge", P::Bool(true))?; __d })?;
let a913 = P::Bool(true);
{ let __vv = a913.clone(); setitem_s(chk(&v_b)?, "_artsrc", __vv)?; }
let _ = k(88);
let _ = slice(chk(&v_head_txt)?, &P::None, &P::Int(60))?;
} }
if (truthy(chk(&v_top)?) && lt(&(P::Int(len(&v_st)?)), &(P::Int(12)))?) {
return Ok(f__hwp_artundo(rd(&v_out)?)?);
}
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__hwp_artundo(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_i = P::Unb;
let mut v_nb = P::Unb;
let mut v_out = P::Unb;
v_out = list(vec![]);
v_i = P::Int(0);
while lt(chk(&v_i)?, &(P::Int(len(&v_blocks)?)))? {
v_b = getitem(&v_blocks, &rd(&v_i)?)?;
if eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(20)))? {
let a914 = f__hwp_artundo(getitem_s(chk(&v_b)?, "kids")?)?;
{ let __vv = a914.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
if (eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(6)))? && truthy(&(m_get_s(chk(&v_b)?, "_art", None)?)) && lt(&(add(chk(&v_i)?, &(P::Int(1)))?), &(P::Int(len(&v_blocks)?)))? && eq(&(m_get_s(&(getitem(&v_blocks, &add(chk(&v_i)?, &(P::Int(1)))?)?), "t", None)?), &(k(6)))? && truthy(&(m_get_s(&(getitem(&v_blocks, &add(chk(&v_i)?, &(P::Int(1)))?)?), "_nomerge", None)?)) && truthy(&(m_get_s(&(getitem(&v_blocks, &add(chk(&v_i)?, &(P::Int(1)))?)?), "text", None)?))) {
v_nb = { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "text", add(&(add(&(getitem_s(chk(&v_b)?, "text")?), &(k(0)))?), &(getitem_s(&(getitem(&v_blocks, &add(chk(&v_i)?, &(P::Int(1)))?)?), "text")?))?)?; __d };
let _ = meth(chk(&v_nb)?, "pop", &[k(89), P::None], &[])?;
let _ = m_append(chk(&v_out)?, rd(&v_nb)?)?;
v_i = iadd(&rd(&v_i)?, &P::Int(2))?;
continue;
}
if eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(6)))? {
let _ = meth(chk(&v_b)?, "pop", &[k(89), P::None], &[])?;
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
v_i = iadd(&rd(&v_i)?, &P::Int(1))?;
}
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__hwp_titlesplit(mut v_blocks: P, mut v_body_sz: P, mut v_st: P, mut v_top: P) -> R<P> {
let mut v____c171 = P::Unb;
let mut v____c172 = P::Unb;
let mut v____c173 = P::Unb;
let mut v____c175 = P::Unb;
let mut v__tp__c174 = P::Unb;
let mut v_b = P::Unb;
let mut v_bd__c169 = P::Unb;
let mut v_bi = P::Unb;
let mut v_cnt = P::Unb;
let mut v_h = P::Unb;
let mut v_head_n = P::Unb;
let mut v_k = P::Unb;
let mut v_kk__c176 = P::Unb;
let mut v_nb = P::Unb;
let mut v_out = P::Unb;
let mut v_pos = P::Unb;
let mut v_rs = P::Unb;
let mut v_s1 = P::Unb;
let mut v_sz__c169 = P::Unb;
let mut v_sz__c173 = P::Unb;
let mut v_sz__c175 = P::Unb;
let mut v_t = P::Unb;
let mut v_t__c169 = P::Unb;
let mut v_t__c171 = P::Unb;
let mut v_t__c172 = P::Unb;
let mut v_tail = P::Unb;
let mut v_tail_n = P::Unb;
let mut v_txt = P::Unb;
let mut v_v__c176 = P::Unb;
let mut v_x__c170 = P::Unb;
let mut v_x__c174 = P::Unb;
v_out = list(vec![]);
v_st = if !is_none(&v_st) { v_st.clone() } else { list(vec![P::Bool(false)]) };
v_top = if !is_none(&v_top) { v_top.clone() } else { v_blocks.clone() };
{ let mut it915 = mkiter(&v_blocks.clone())?; let mut cn917: i64 = 0; while let Some(x916) = it915.next() {
v_bi = P::Int(cn917);
v_b = x916;
cn917 += 1;
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? && !(truthy(&(getitem(&v_st, &P::Int(0))?)))) {
let a918 = f__hwp_titlesplit(getitem_s(chk(&v_b)?, "kids")?, v_body_sz.clone(), v_st.clone(), v_top.clone())?;
{ let __vv = a918.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
if (truthy(&(getitem(&v_st, &P::Int(0))?)) || !eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? || !(truthy(&(m_strip(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), 3)?)))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
let a919 = P::Bool(true);
{ let __vv = a919.clone(); setitem(&v_st, &P::Int(0), __vv)?; }
v_rs = { let mut __o: Vec<P> = Vec::new();
'l920: {
{ let mut it921 = mkiter(&{ let b923x0 = m_get_s(&({ let b924x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b924x0) { dict_from(vec![])? } else { b924x0 } }), "rsegs", None)?; if !truthy(&b923x0) { list(vec![]) } else { b923x0 } })?; while let Some(x922) = it921.next() {
let u925 = unpack(&x922, 3)?;
v_t__c169 = u925[0].clone();
v_sz__c169 = u925[1].clone();
v_bd__c169 = u925[2].clone();
if (truthy(&(m_strip(chk(&v_t__c169)?, 3)?)) && truthy(chk(&v_sz__c169)?)) {
__o.push(tup(vec![rd(&v_t__c169)?, rd(&v_sz__c169)?, rd(&v_bd__c169)?]));
}
} }
}
list(__o) };
if (truthy(&(m_get_s(chk(&v_b)?, "list", None)?)) || !eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? || lt(&(P::Int(len(chk(&v_rs)?)?)), &(P::Int(2)))? || truthy(&({ let mut __r = false;
'l926: {
{ let mut it927 = mkiter(&slice(&v_top, &P::None, &if contains(&v_top, chk(&v_b)?)? { meth(&v_top, "index", &[rd(&v_b)?], &[])? } else { P::Int(0) })?)?; while let Some(x928) = it927.next() {
v_x__c170 = x928;
if (eq(&(getitem_s(chk(&v_x__c170)?, "t")?), &(k(6)))? && gt(&(P::Int(len(&(m_strip(&(m_get_s(chk(&v_x__c170)?, "text", Some(k(1)))?), 3)?))?)), &(P::Int(60)))?) { __r = true; break 'l926; }
} }
}
P::Bool(__r) }))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_s1 = getitem(&(getitem(chk(&v_rs)?, &P::Int(0))?), &P::Int(1))?;
v_k = P::Int(0);
while (lt(chk(&v_k)?, &(P::Int(len(chk(&v_rs)?)?)))? && lt(&(b_abs(&(sub(&(getitem(&(getitem(chk(&v_rs)?, &rd(&v_k)?)?), &P::Int(1))?), chk(&v_s1)?)?))?), &(P::Float(f64::from_bits(0x3fe0000000000000))))?) {
v_k = iadd(&rd(&v_k)?, &P::Int(1))?;
}
v_tail = slice(chk(&v_rs)?, &rd(&v_k)?, &P::None)?;
v_head_n = b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l929: {
{ let mut it930 = mkiter(&slice(chk(&v_rs)?, &P::None, &rd(&v_k)?)?)?; while let Some(x931) = it930.next() {
let u932 = unpack(&x931, 3)?;
v_t__c171 = u932[0].clone();
v____c171 = u932[1].clone();
v____c171 = u932[2].clone();
__o.push(P::Int(len(&(rx_sub(glr(31), &k(1), &rd(&v_t__c171)?, None)?))?));
} }
}
__o }, None)?;
v_tail_n = b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l933: {
{ let mut it934 = mkiter(&rd(&v_tail)?)?; while let Some(x935) = it934.next() {
let u936 = unpack(&x935, 3)?;
v_t__c172 = u936[0].clone();
v____c172 = u936[1].clone();
v____c172 = u936[2].clone();
__o.push(P::Int(len(&(rx_sub(glr(31), &k(1), &rd(&v_t__c172)?, None)?))?));
} }
}
__o }, None)?;
if (!(truthy(chk(&v_tail)?)) || lt(chk(&v_s1)?, &(mul(&(P::Float(f64::from_bits(0x3ff199999999999a))), &v_body_sz)?))? || lt(chk(&v_head_n)?, &(P::Int(6)))? || lt(chk(&v_tail_n)?, &(P::Int(4)))? || gt(&(b_minmax({ let mut __o: Vec<P> = Vec::new();
'l937: {
{ let mut it938 = mkiter(&rd(&v_tail)?)?; while let Some(x939) = it938.next() {
let u940 = unpack(&x939, 3)?;
v____c173 = u940[0].clone();
v_sz__c173 = u940[1].clone();
v____c173 = u940[2].clone();
__o.push(rd(&v_sz__c173)?);
} }
}
__o }, None, None, true)?), &(sub(chk(&v_s1)?, &(P::Float(f64::from_bits(0x4000000000000000))))?))?) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
if truthy(&({ let mut __r = false;
'l941: {
{ let mut it942 = mkiter(&f__iter_paras(v_top.clone(), P::Bool(true))?)?; while let Some(x943) = it942.next() {
let u944 = unpack(&x943, 2)?;
v_x__c174 = u944[0].clone();
v__tp__c174 = u944[1].clone();
if (truthy(chk(&v__tp__c174)?) && truthy(&(m_strip(&(m_get_s(chk(&v_x__c174)?, "text", Some(k(1)))?), 3)?))) {
if (!is(chk(&v_x__c174)?, chk(&v_b)?) && gt(&(m_get_s(&({ let b945x0 = m_get_s(chk(&v_x__c174)?, "style", None)?; if !truthy(&b945x0) { dict_from(vec![])? } else { b945x0 } }), "size", Some(P::Int(0)))?), &(sub(chk(&v_s1)?, &(P::Float(f64::from_bits(0x4000000000000000))))?))?) { __r = true; break 'l941; }
}
} }
}
P::Bool(__r) })) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_txt = getitem_s(chk(&v_b)?, "text")?;
let a946 = k(90);
let u947 = unpack(&a946.clone(), 2)?;
v_cnt = u947[0].clone();
v_pos = u947[1].clone();
while (lt(chk(&v_pos)?, &(P::Int(len(chk(&v_txt)?)?)))? && lt(chk(&v_cnt)?, chk(&v_head_n)?)?) {
if !(truthy(&(meth(&(getitem(chk(&v_txt)?, &rd(&v_pos)?)?), "isspace", &[], &[])?))) {
v_cnt = iadd(&rd(&v_cnt)?, &P::Int(1))?;
}
v_pos = iadd(&rd(&v_pos)?, &P::Int(1))?;
}
let a948 = tup(vec![m_strip(&(slice(chk(&v_txt)?, &P::None, &rd(&v_pos)?)?), 3)?, m_strip(&(slice(chk(&v_txt)?, &rd(&v_pos)?, &P::None)?), 3)?]);
let u949 = unpack(&a948.clone(), 2)?;
v_h = u949[0].clone();
v_t = u949[1].clone();
if (!(truthy(chk(&v_h)?)) || !(truthy(chk(&v_t)?)) || !eq(chk(&v_cnt)?, chk(&v_head_n)?)? || (truthy(&(m_rx(glr(76), 0, &rd(&v_t)?)?)) && truthy(&(m_rx(glr(77), 1, &rd(&v_t)?)?)))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
let _ = k(91);
let _ = slice(chk(&v_h)?, &P::None, &P::Int(50))?;
let _ = slice(chk(&v_t)?, &P::None, &P::Int(40))?;
let _ = rd(&v_s1)?;
let _ = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l950: {
{ let mut it951 = mkiter(&rd(&v_tail)?)?; while let Some(x952) = it951.next() {
let u953 = unpack(&x952, 3)?;
v____c175 = u953[0].clone();
v_sz__c175 = u953[1].clone();
v____c175 = u953[2].clone();
__o.push(rd(&v_sz__c175)?);
} }
}
__o }, None, None, true)?;
v_nb = { let mut __o: Vec<(P, P)> = Vec::new();
'l954: {
{ let en957 = dict_entries(chk(&v_b)?)?; for (e958k, e958v) in en957.into_iter() {
v_kk__c176 = e958k;
v_v__c176 = e958v;
if !contains(&(k(86)), chk(&v_kk__c176)?)? {
{ let __k = rd(&v_kk__c176)?; let __v = rd(&v_v__c176)?; __o.push((__k, __v)); }
}
} }
}
dict_from(__o)? };
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(chk(&v_nb)?)?; setitem_s(&__d, "text", rd(&v_h)?)?; setitem_s(&__d, "style", { let __d = b_dict_copy(&({ let b959x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b959x0) { dict_from(vec![])? } else { b959x0 } }))?; setitem_s(&__d, "size", rd(&v_s1)?)?; __d })?; __d })?;
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(chk(&v_nb)?)?; setitem_s(&__d, "text", rd(&v_t)?)?; setitem_s(&__d, "_mast", P::Bool(true))?; setitem_s(&__d, "_nomerge", P::Bool(true))?; __d })?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__hwp_mastlabel(mut v_blocks: P) -> R<P> {
let mut v__top = P::Unb;
let mut v_b = P::Unb;
let mut v_n = P::Unb;
let mut v_t = P::Unb;
v_n = P::Int(0);
{ let mut it960 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x961) = it960.next() {
let u962 = unpack(&x961, 2)?;
v_b = u962[0].clone();
v__top = u962[1].clone();
v_t = m_strip(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), 3)?;
if !(truthy(chk(&v_t)?)) {
continue;
}
v_n = iadd(&rd(&v_n)?, &P::Int(1))?;
if gt(chk(&v_n)?, &(P::Int(6)))? {
break;
}
if (le(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(12)))? && (truthy(&(m_rx(glr(290), 2, &rx_sub(glr(29), &k(0), &rd(&v_t)?, None)?)?)) || (truthy(&(P::Bool(hconv(&(P::None), "hwpmast2")?))) && truthy(&(m_rx(glr(291), 2, &rx_sub(glr(29), &k(0), &rd(&v_t)?, None)?)?)))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?)))) {
let a963 = P::Bool(true);
{ let __vv = a963.clone(); setitem_s(chk(&v_b)?, "_mast", __vv)?; }
let _ = k(92);
let _ = rd(&v_t)?;
}
} }
return Ok(v_blocks.clone());
Ok(P::None)
}

pub fn f__hwp_embargo(mut v_blocks: P) -> R<P> {
let mut v__top = P::Unb;
let mut v_b = P::Unb;
let mut v_n = P::Unb;
let mut v_t = P::Unb;
v_n = P::Int(0);
{ let mut it964 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x965) = it964.next() {
let u966 = unpack(&x965, 2)?;
v_b = u966[0].clone();
v__top = u966[1].clone();
v_t = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_b)?, "text", Some(k(1)))?, None)?), 3)?;
if !(truthy(chk(&v_t)?)) {
continue;
}
v_n = iadd(&rd(&v_n)?, &P::Int(1))?;
if gt(chk(&v_n)?, &(P::Int(8)))? {
break;
}
if (le(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(80)))? && truthy(&(m_rx(glr(292), 1, &rd(&v_t)?)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?)))) {
let a967 = P::Bool(true);
{ let __vv = a967.clone(); setitem_s(chk(&v_b)?, "_mast", __vv)?; }
let _ = k(93);
let _ = rd(&v_t)?;
}
} }
return Ok(v_blocks.clone());
Ok(P::None)
}

pub fn f__despace(mut v_t: P) -> R<P> {
let mut v_tk = P::Unb;
let mut v_x__c177 = P::Unb;
v_tk = meth(&v_t, "split", &[], &[])?;
if (ge(&(P::Int(len(chk(&v_tk)?)?)), &(P::Int(3)))? && ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l968: {
{ let mut it969 = mkiter(&rd(&v_tk)?)?; while let Some(x970) = it969.next() {
v_x__c177 = x970;
if eq(&(P::Int(len(chk(&v_x__c177)?)?)), &(P::Int(1)))? {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(mul(&(P::Float(f64::from_bits(0x3fe6666666666666))), &(P::Int(len(chk(&v_tk)?)?)))?))?) {
return Ok(meth(&(k(1)), "join", &[rd(&v_tk)?], &[])?);
}
return Ok(v_t.clone());
Ok(P::None)
}

pub fn f__hwp_closers(mut v_blocks: P, mut v_sig: P) -> R<P> {
let c__fl = Rc::new(RefCell::new(P::Unb));
let mut v__lbl = P::Unb;
let mut v__run = P::Unb;
let mut v__seqp = P::Unb;
let mut v__tail = P::Unb;
let mut v__top = P::Unb;
let mut v__txt = P::Unb;
let mut v_b = P::Unb;
let c_flat = Rc::new(RefCell::new(P::Unb));
let mut v_k = P::Unb;
let mut v_m__c181 = P::Unb;
let mut v_m__c182 = P::Unb;
let mut v_n = P::Unb;
let mut v_near_date = P::Unb;
let mut v_pend = P::Unb;
let mut v_t = P::Unb;
let mut v_tail = P::Unb;
let mut v_tp__c179 = P::Unb;
let mut v_tp__c180 = P::Unb;
let mut v_tp__c183 = P::Unb;
let mut v_x = P::Unb;
let mut v_x__c179 = P::Unb;
let mut v_x__c180 = P::Unb;
let mut v_x__c183 = P::Unb;
let mut v_y = P::Unb;
let mut v_y__c179 = P::Unb;
v__tail = { let mut __o: Vec<P> = Vec::new();
'l971: {
{ let mut it972 = mkiter(&slice(&({ let mut __o: Vec<P> = Vec::new();
'l974: {
{ let mut it975 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x976) = it975.next() {
let u977 = unpack(&x976, 2)?;
v_y__c179 = u977[0].clone();
v_tp__c179 = u977[1].clone();
if (truthy(chk(&v_tp__c179)?) && truthy(&(m_strip(&(m_get_s(chk(&v_y__c179)?, "text", Some(k(1)))?), 3)?))) {
__o.push(rd(&v_y__c179)?);
}
} }
}
list(__o) }), &P::Int(-8), &P::None)?)?; while let Some(x973) = it972.next() {
v_x__c179 = x973;
__o.push(id_of(chk(&v_x__c179)?)?);
} }
}
set_from(__o)? };
{ let mut it978 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x979) = it978.next() {
let u980 = unpack(&x979, 2)?;
v_b = u980[0].clone();
v__top = u980[1].clone();
if (!(truthy(chk(&v__top)?)) || truthy(&(m_get_s(chk(&v_b)?, "list", None)?)) || truthy(&(m_get_s(chk(&v_b)?, "_mast", None)?))) {
continue;
}
v_t = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_b)?, "text", Some(k(1)))?, None)?), 3)?;
if (!(truthy(chk(&v_t)?)) || gt(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(70)))? || contains(&(m_strip(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), 3)?), &(k(5)))?) {
continue;
}
v_k = P::None;
if (truthy(&(m_rx(glr(293), 0, &if truthy(&v_sig) { rx_sub(glr(90), &k(1), &rd(&v_t)?, None)? } else { rd(&v_t)? })?)) && truthy(&(m_rx(glr(91), 1, &rd(&v_t)?)?)) && !(truthy(&(m_rx(glr(294), 0, &rd(&v_t)?)?)))) {
v_k = k(13);
} else {
if (truthy(&(m_rx(glr(294), 0, &rd(&v_t)?)?)) && contains(chk(&v__tail)?, &(id_of(chk(&v_b)?)?))?) {
v_k = k(13);
} else {
if (truthy(&(m_rx(glr(295), 1, &rd(&v_t)?)?)) && le(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(50)))?) {
v_k = k(94);
} else {
if (truthy(&(m_rx(glr(296), 0, &rd(&v_t)?)?)) || (truthy(&v_sig) && truthy(&(m_rx(glr(296), 0, &f__despace(rd(&v_t)?)?)?)))) {
v_k = k(95);
} else {
if truthy(&(m_rx(glr(297), 0, &rd(&v_t)?)?)) {
v_k = k(96);
} else {
if truthy(&(m_rx(glr(299), 0, &rd(&v_t)?)?)) {
v_k = k(97);
} else {
if ((ge(&(P::Int(len(&(meth(glr(92), "findall", &[rd(&v_t)?], &[])?))?)), &(P::Int(2)))? || truthy(&(m_rx(glr(93), 1, &rd(&v_t)?)?))) && le(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(70)))?) {
v_k = k(98);
} else {
if (truthy(&(m_rx(glr(298), 0, &rd(&v_t)?)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && le(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(70)))?) {
v_k = k(99);
}
}
}
}
}
}
}
}
if truthy(chk(&v_k)?) {
let a981 = P::Bool(true);
{ let __vv = a981.clone(); setitem_s(chk(&v_b)?, "_mast", __vv)?; }
let a982 = rd(&v_k)?;
{ let __vv = a982.clone(); setitem_s(chk(&v_b)?, "_closer", __vv)?; }
let _ = add(&(k(100)), chk(&v_k)?)?;
let _ = rd(&v_t)?;
if eq(chk(&v_k)?, &(k(96)))? {
let a983 = P::Bool(true);
{ let __vv = a983.clone(); setitem_s(chk(&v_b)?, "_formtag", __vv)?; }
}
}
} }
if truthy(&v_sig) {
v__txt = { let mut __o: Vec<P> = Vec::new();
'l984: {
{ let mut it985 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x986) = it985.next() {
let u987 = unpack(&x986, 2)?;
v_x__c180 = u987[0].clone();
v_tp__c180 = u987[1].clone();
if (truthy(chk(&v_tp__c180)?) && truthy(&(m_strip(&(m_get_s(chk(&v_x__c180)?, "text", Some(k(1)))?), 3)?))) {
__o.push(rd(&v_x__c180)?);
}
} }
}
list(__o) };
{ let mut it988 = mkiter(&rd(&v__txt)?)?; let mut cn990: i64 = 0; while let Some(x989) = it988.next() {
v_n = P::Int(cn990);
v_x = x989;
cn990 += 1;
v_t = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_x)?, "text", Some(k(1)))?, None)?), 3)?;
if (truthy(&(m_get_s(chk(&v_x)?, "_mast", None)?)) || truthy(&(m_get_s(chk(&v_x)?, "list", None)?)) || truthy(&(m_get_s(chk(&v_x)?, "outline", None)?)) || gt(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(32)))? || contains(&(m_strip(&(m_get_s(chk(&v_x)?, "text", Some(k(1)))?), 3)?), &(k(5)))? || truthy(&(m_rx(glr(255), 0, &rd(&v_t)?)?)) || truthy(&(m_rx(glr(94), 0, &rd(&v_t)?)?))) {
continue;
}
v_near_date = { let b991x0 = { let mut __r = false;
'l992: {
{ let mut it993 = mkiter(&tup(vec![sub(chk(&v_n)?, &(P::Int(1)))?, add(chk(&v_n)?, &(P::Int(1)))?]))?; while let Some(x994) = it993.next() {
v_m__c181 = x994;
if ({ let c995 = P::Int(0); let c996 = rd(&v_m__c181)?; if le(&c995, &c996)? { let c997 = P::Int(len(chk(&v__txt)?)?); lt(&c996, &c997)? } else { false } } && eq(&(m_get_s(&(getitem(chk(&v__txt)?, &rd(&v_m__c181)?)?), "_closer", None)?), &(k(13)))?) { __r = true; break 'l992; }
} }
}
P::Bool(__r) }; if !truthy(&b991x0) { { let mut __r = false;
'l998: {
{ let mut it999 = mkiter(&tup(vec![sub(chk(&v_n)?, &(P::Int(1)))?]))?; while let Some(x1000) = it999.next() {
v_m__c182 = x1000;
if ({ let c1001 = P::Int(0); let c1002 = rd(&v_m__c182)?; if le(&c1001, &c1002)? { let c1003 = P::Int(len(chk(&v__txt)?)?); lt(&c1002, &c1003)? } else { false } } && eq(&(m_get_s(&(getitem(chk(&v__txt)?, &rd(&v_m__c182)?)?), "_closer", None)?), &(k(12)))? && lt(chk(&v_m__c182)?, chk(&v_n)?)?) { __r = true; break 'l998; }
} }
}
P::Bool(__r) } } else { b991x0 } };
v_tail = P::Bool(ge(chk(&v_n)?, &(sub(&(P::Int(len(chk(&v__txt)?)?)), &(P::Int(4)))?))?);
v_t = f__despace(rd(&v_t)?)?;
if (truthy(&(m_rx(glr(300), 0, &rd(&v_t)?)?)) && (truthy(chk(&v_near_date)?) || truthy(chk(&v_tail)?))) {
} else {
if (truthy(&(m_rx(glr(301), 0, &rd(&v_t)?)?)) && truthy(chk(&v_near_date)?) && gt(chk(&v_n)?, &(P::Int(0)))? && contains(&(k(101)), &(m_get_s(&(getitem(chk(&v__txt)?, &sub(chk(&v_n)?, &(P::Int(1)))?)?), "_closer", None)?))? && (truthy(chk(&v_tail)?) || le(chk(&v_n)?, &(P::Int(3)))?)) {
} else {
if (truthy(chk(&v_tail)?) && gt(chk(&v_n)?, &(P::Int(0)))? && contains(&(k(101)), &(m_get_s(&(getitem(chk(&v__txt)?, &sub(chk(&v_n)?, &(P::Int(1)))?)?), "_closer", None)?))? && truthy(&(m_rx(glr(95), 2, &rd(&v_t)?)?))) {
} else {
continue;
}
}
}
let a1004 = P::Bool(true);
{ let __vv = a1004.clone(); setitem_s(chk(&v_x)?, "_mast", __vv)?; }
let a1005 = k(12);
{ let __vv = a1005.clone(); setitem_s(chk(&v_x)?, "_closer", __vv)?; }
let _ = k(102);
let _ = rd(&v_t)?;
} }
}
v__lbl = gl(96);
v__run = list(vec![]);
v__seqp = { let mut __o: Vec<P> = Vec::new();
'l1006: {
{ let mut it1007 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x1008) = it1007.next() {
let u1009 = unpack(&x1008, 2)?;
v_x__c183 = u1009[0].clone();
v_tp__c183 = u1009[1].clone();
if truthy(chk(&v_tp__c183)?) {
__o.push(rd(&v_x__c183)?);
}
} }
}
list(__o) };
{ let mut it1010 = mkiter(&add(chk(&v__seqp)?, &(list(vec![P::None])))?)?; while let Some(x1011) = it1010.next() {
v_x = x1011;
v_t = if !is_none(chk(&v_x)?) { m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_x)?, "text", Some(k(1)))?, None)?), 3)? } else { k(1) };
if (!is_none(chk(&v_x)?) && (!(truthy(chk(&v_t)?)) || (truthy(&(m_get_s(chk(&v_x)?, "_mast", None)?)) && truthy(chk(&v__run)?)))) {
if !(truthy(chk(&v_t)?)) {
continue;
}
}
if (!is_none(chk(&v_x)?) && truthy(chk(&v_t)?) && truthy(&(m_rx(chk(&v__lbl)?, 0, &rd(&v_t)?)?)) && !(truthy(&(m_get_s(chk(&v_x)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_x)?, "outline", None)?))) && le(&(P::Int(len(&(rx_sub(glr(31), &k(1), &rd(&v_t)?, None)?))?)), &(P::Int(13)))?) {
let _ = m_append(chk(&v__run)?, rd(&v_x)?)?;
continue;
}
if ge(&(P::Int(len(chk(&v__run)?)?)), &(P::Int(2)))? {
{ let mut it1012 = mkiter(&rd(&v__run)?)?; while let Some(x1013) = it1012.next() {
v_y = x1013;
let a1014 = P::Bool(true);
{ let __vv = a1014.clone(); setitem_s(chk(&v_y)?, "_mast", __vv)?; }
let _ = k(103);
let _ = m_get_s(chk(&v_y)?, "text", Some(k(1)))?;
} }
}
v__run = list(vec![]);
} }
cset(&c_flat, list(vec![]));
cset(&c__fl, { let c__fl = c__fl.clone(); let c_flat = c_flat.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_bl = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_x = P::Unb;
{ let mut it1015 = mkiter(&v_bl.clone())?; while let Some(x1016) = it1015.next() {
v_x = x1016;
if eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(20)))? {
let _ = call(&cget(&c__fl)?, &[m_get_s(chk(&v_x)?, "kids", Some(list(vec![])))?])?;
} else {
let _ = m_append(&(cget(&c_flat)?), rd(&v_x)?)?;
}
} }
Ok(P::None)
})) });
let _ = call(&cget(&c__fl)?, &[v_blocks.clone()])?;
v_pend = P::Bool(false);
{ let mut it1017 = mkiter(&cget(&c_flat)?)?; while let Some(x1018) = it1017.next() {
v_x = x1018;
if !eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? {
v_pend = P::Bool(false);
continue;
}
v_t = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_x)?, "text", Some(k(1)))?, None)?), 3)?;
if truthy(&(m_get_s(chk(&v_x)?, "_formtag", None)?)) {
v_pend = P::Bool(true);
continue;
}
if !(truthy(chk(&v_t)?)) {
continue;
}
if (truthy(chk(&v_pend)?) && truthy(&(m_rx(glr(97), 0, &rd(&v_t)?)?))) {
continue;
}
if (truthy(chk(&v_pend)?) && { let c1019 = P::Int(2); let c1020 = P::Int(len(chk(&v_t)?)?); if le(&c1019, &c1020)? { let c1021 = P::Int(50); le(&c1020, &c1021)? } else { false } } && !(truthy(&(m_get_s(chk(&v_x)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_x)?, "_mast", None)?))) && !contains(&(m_strip(&(m_get_s(chk(&v_x)?, "text", Some(k(1)))?), 3)?), &(k(5)))? && !(truthy(&(m_rx(glr(98), 1, &rd(&v_t)?)?))) && !(truthy(&(m_rx(glr(255), 0, &rd(&v_t)?)?)))) {
let a1022 = P::Bool(true);
{ let __vv = a1022.clone(); setitem_s(chk(&v_x)?, "_formtitle", __vv)?; }
let _ = k(104);
let _ = rd(&v_t)?;
}
v_pend = P::Bool(false);
} }
return Ok(v_blocks.clone());
Ok(P::None)
}

pub fn f__hwp_brktab(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_bi = P::Unb;
let mut v_c__c185 = P::Unb;
let mut v_c__c186 = P::Unb;
let mut v_c__c187 = P::Unb;
let mut v_c__c188 = P::Unb;
let mut v_c__c189 = P::Unb;
let mut v_c__c192 = P::Unb;
let mut v_c__c193 = P::Unb;
let mut v_k__c184 = P::Unb;
let mut v_k__c185 = P::Unb;
let mut v_k__c190 = P::Unb;
let mut v_kp = P::Unb;
let mut v_ks = P::Unb;
let mut v_ks1 = P::Unb;
let mut v_nc2 = P::Unb;
let mut v_ne = P::Unb;
let mut v_nsp = P::Unb;
let mut v_out = P::Unb;
let mut v_pfig = P::Unb;
let mut v_pv = P::Unb;
let mut v_r0 = P::Unb;
let mut v_r__c185 = P::Unb;
let mut v_r__c186 = P::Unb;
let mut v_r__c189 = P::Unb;
let mut v_r__c191 = P::Unb;
let mut v_r__c193 = P::Unb;
let mut v_rest = P::Unb;
let mut v_rows = P::Unb;
let mut v_tx = P::Unb;
let mut v_tx1 = P::Unb;
v_out = list(vec![]);
{ let mut it1023 = mkiter(&v_blocks.clone())?; let mut cn1025: i64 = 0; while let Some(x1024) = it1023.next() {
v_bi = P::Int(cn1025);
v_b = x1024;
cn1025 += 1;
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? || !(truthy(&(m_get_s(chk(&v_b)?, "rows", None)?)))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_rows = getitem_s(chk(&v_b)?, "rows")?;
v_r0 = getitem(chk(&v_rows)?, &P::Int(0))?;
if (truthy(&(P::Bool(hconv(&(P::None), "brktab1")?))) && eq(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(1)))? && eq(&(P::Int(len(chk(&v_r0)?)?)), &(P::Int(1)))? && le(&(m_get_s(&(getitem(chk(&v_r0)?, &P::Int(0))?), "cs", Some(P::Int(1)))?), &(P::Int(1)))? && lt(&(add(chk(&v_bi)?, &(P::Int(1)))?), &(P::Int(len(&v_blocks)?)))? && contains(&(k(105)), &(getitem_s(&(getitem(&v_blocks, &add(chk(&v_bi)?, &(P::Int(1)))?)?), "t")?))?) {
v_ks1 = { let mut __o: Vec<P> = Vec::new();
'l1026: {
{ let mut it1027 = mkiter(&getitem_s(&(getitem(chk(&v_r0)?, &P::Int(0))?), "kids")?)?; while let Some(x1028) = it1027.next() {
v_k__c184 = x1028;
if (!eq(&(getitem_s(chk(&v_k__c184)?, "t")?), &(k(6)))? || truthy(&(m_strip(&(m_get_s(chk(&v_k__c184)?, "text", Some(k(1)))?), 3)?))) {
__o.push(rd(&v_k__c184)?);
}
} }
}
list(__o) };
v_pv = if truthy(chk(&v_out)?) { getitem(chk(&v_out)?, &P::Int(-1))? } else { P::None };
v_pfig = { let b1029x0 = P::Bool(!is_none(chk(&v_pv)?)); if truthy(&b1029x0) { { let b1030x0 = P::Bool(eq(&(getitem_s(chk(&v_pv)?, "t")?), &(k(32)))?); if !truthy(&b1030x0) { { let b1031x0 = P::Bool(eq(&(getitem_s(chk(&v_pv)?, "t")?), &(k(21)))?); if truthy(&b1031x0) { { let mut __r = false;
'l1032: {
{ let mut it1033 = mkiter(&getitem_s(chk(&v_pv)?, "rows")?)?; while let Some(x1034) = it1033.next() {
v_r__c185 = x1034;
{ let mut it1035 = mkiter(&rd(&v_r__c185)?)?; while let Some(x1036) = it1035.next() {
v_c__c185 = x1036;
{ let mut it1037 = mkiter(&getitem_s(chk(&v_c__c185)?, "kids")?)?; while let Some(x1038) = it1037.next() {
v_k__c185 = x1038;
if eq(&(getitem_s(chk(&v_k__c185)?, "t")?), &(k(32)))? { __r = true; break 'l1032; }
} }
} }
} }
}
P::Bool(__r) } } else { b1031x0 } } } else { b1030x0 } } } else { b1029x0 } };
v_tx1 = if (eq(&(P::Int(len(chk(&v_ks1)?)?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(chk(&v_ks1)?, &P::Int(0))?), "t")?), &(k(6)))? && !(truthy(&(m_get_s(&(getitem(chk(&v_ks1)?, &P::Int(0))?), "list", None)?)))) { m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(&(getitem(chk(&v_ks1)?, &P::Int(0))?), "text", Some(k(1)))?, None)?), 3)? } else { k(1) };
if (truthy(chk(&v_tx1)?) && !(truthy(chk(&v_pfig)?)) && truthy(&(m_rx(glr(302), 0, &rd(&v_tx1)?)?)) && !contains(chk(&v_tx1)?, &(k(82)))? && !(truthy(&(m_rx(glr(100), 1, &rd(&v_tx1)?)?))) && !(truthy(&(m_startswith(&(m_strip(&(meth(chk(&v_tx1)?, "rstrip", &[k(106)], &[])?), 2)?), &k(107), false)?)))) {
let _ = k(108);
let _ = slice(chk(&v_tx1)?, &P::None, &P::Int(80))?;
v_kp = b_dict_copy(&(getitem(chk(&v_ks1)?, &P::Int(0))?))?;
let _ = meth(chk(&v_kp)?, "pop", &[k(109), P::None], &[])?;
let _ = m_append(chk(&v_out)?, rd(&v_kp)?)?;
continue;
}
}
if lt(&(b_minmax({ let mut __o: Vec<P> = Vec::new();
'l1039: {
{ let mut it1040 = mkiter(&rd(&v_rows)?)?; while let Some(x1041) = it1040.next() {
v_r__c186 = x1041;
{ let mut it1042 = mkiter(&rd(&v_r__c186)?)?; while let Some(x1043) = it1042.next() {
v_c__c186 = x1043;
__o.push(add(&(getitem_s(chk(&v_c__c186)?, "c")?), &(m_get_s(chk(&v_c__c186)?, "cs", Some(P::Int(1)))?))?);
} }
} }
}
__o }, None, Some(&P::Int(1)), true)?), &(P::Int(2)))? {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_ne = { let mut __o: Vec<P> = Vec::new();
'l1044: {
{ let mut it1045 = mkiter(&rd(&v_r0)?)?; while let Some(x1046) = it1045.next() {
v_c__c187 = x1046;
if truthy(&(f__has_content(rd(&v_c__c187)?)?)) {
__o.push(rd(&v_c__c187)?);
}
} }
}
list(__o) };
v_nsp = if eq(&(P::Int(len(chk(&v_ne)?)?)), &(P::Int(1)))? { m_get_s(&(getitem(chk(&v_ne)?, &P::Int(0))?), "rs", Some(P::Int(1)))? } else { P::Int(1) };
if (!eq(&(P::Int(len(chk(&v_ne)?)?)), &(P::Int(1)))? || truthy(&({ let mut __r = false;
'l1047: {
{ let mut it1048 = mkiter(&rd(&v_r0)?)?; while let Some(x1049) = it1048.next() {
v_c__c188 = x1049;
if !is(chk(&v_c__c188)?, &(getitem(chk(&v_ne)?, &P::Int(0))?)) {
if !eq(&(m_get_s(chk(&v_c__c188)?, "rs", Some(P::Int(1)))?), &(P::Int(1)))? { __r = true; break 'l1047; }
}
} }
}
P::Bool(__r) })) || gt(chk(&v_nsp)?, &(P::Int(2)))? || gt(chk(&v_nsp)?, &(P::Int(len(chk(&v_rows)?)?)))? || truthy(&({ let mut __r = false;
'l1050: {
{ let mut it1051 = mkiter(&slice(chk(&v_rows)?, &P::Int(1), &rd(&v_nsp)?)?)?; while let Some(x1052) = it1051.next() {
v_r__c189 = x1052;
{ let mut it1053 = mkiter(&rd(&v_r__c189)?)?; while let Some(x1054) = it1053.next() {
v_c__c189 = x1054;
if (truthy(&(f__has_content(rd(&v_c__c189)?)?)) || !eq(&(m_get_s(chk(&v_c__c189)?, "rs", Some(P::Int(1)))?), &(P::Int(1)))?) { __r = true; break 'l1050; }
} }
} }
}
P::Bool(__r) }))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_ks = { let mut __o: Vec<P> = Vec::new();
'l1055: {
{ let mut it1056 = mkiter(&getitem_s(&(getitem(chk(&v_ne)?, &P::Int(0))?), "kids")?)?; while let Some(x1057) = it1056.next() {
v_k__c190 = x1057;
if (!eq(&(getitem_s(chk(&v_k__c190)?, "t")?), &(k(6)))? || truthy(&(m_strip(&(m_get_s(chk(&v_k__c190)?, "text", Some(k(1)))?), 3)?))) {
__o.push(rd(&v_k__c190)?);
}
} }
}
list(__o) };
if (!eq(&(P::Int(len(chk(&v_ks)?)?)), &(P::Int(1)))? || !eq(&(getitem_s(&(getitem(chk(&v_ks)?, &P::Int(0))?), "t")?), &(k(6)))? || truthy(&(m_get_s(&(getitem(chk(&v_ks)?, &P::Int(0))?), "list", None)?))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_tx = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(&(getitem(chk(&v_ks)?, &P::Int(0))?), "text", Some(k(1)))?, None)?), 3)?;
if (!(truthy(&(m_rx(glr(302), 0, &rd(&v_tx)?)?))) || contains(chk(&v_tx)?, &(k(82)))? || truthy(&(m_rx(glr(100), 1, &rd(&v_tx)?)?)) || truthy(&(m_startswith(&(m_strip(&(meth(chk(&v_tx)?, "rstrip", &[k(106)], &[])?), 2)?), &k(107), false)?))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_rest = { let mut __o: Vec<P> = Vec::new();
'l1058: {
{ let mut it1059 = mkiter(&slice(chk(&v_rows)?, &rd(&v_nsp)?, &P::None)?)?; while let Some(x1060) = it1059.next() {
v_r__c191 = x1060;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l1061: {
{ let mut it1062 = mkiter(&rd(&v_r__c191)?)?; while let Some(x1063) = it1062.next() {
v_c__c192 = x1063;
__o.push({ let __d = b_dict_copy(chk(&v_c__c192)?)?; setitem_s(&__d, "r", sub(&(getitem_s(chk(&v_c__c192)?, "r")?), chk(&v_nsp)?)?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) };
if (!(truthy(chk(&v_rest)?)) || !(truthy(&({ let mut __r = false;
'l1064: {
{ let mut it1065 = mkiter(&rd(&v_rest)?)?; while let Some(x1066) = it1065.next() {
v_r__c193 = x1066;
{ let mut it1067 = mkiter(&rd(&v_r__c193)?)?; while let Some(x1068) = it1067.next() {
v_c__c193 = x1068;
if truthy(&(f__has_content(rd(&v_c__c193)?)?)) { __r = true; break 'l1064; }
} }
} }
}
P::Bool(__r) })))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
let a1069 = f__compact_cols(rd(&v_rest)?, P::Bool(false))?;
let u1070 = unpack(&a1069.clone(), 2)?;
v_rest = u1070[0].clone();
v_nc2 = u1070[1].clone();
if lt(&({ let b1071x0 = rd(&v_nc2)?; if !truthy(&b1071x0) { P::Int(0) } else { b1071x0 } }), &(P::Int(2)))? {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
let _ = k(110);
let _ = slice(chk(&v_tx)?, &P::None, &P::Int(80))?;
let _ = P::Int(len(chk(&v_rows)?)?);
v_kp = b_dict_copy(&(getitem(chk(&v_ks)?, &P::Int(0))?))?;
let _ = meth(chk(&v_kp)?, "pop", &[k(109), P::None], &[])?;
let _ = m_append(chk(&v_out)?, rd(&v_kp)?)?;
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", rd(&v_rest)?)?; setitem_s(&__d, "ncols", rd(&v_nc2)?)?; __d })?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f_degen_tables(mut v_blocks: P, mut v_nested: P) -> R<P> {
let mut v__c0 = P::Unb;
let mut v__cp = P::Unb;
let mut v__k0 = P::Unb;
let mut v__k1 = P::Unb;
let mut v__mastline = P::Unb;
let mut v__mj = P::Unb;
let mut v__mj2 = P::Unb;
let mut v_b = P::Unb;
let mut v_bi = P::Unb;
let mut v_big = P::Unb;
let mut v_c = P::Unb;
let mut v_c__c194 = P::Unb;
let mut v_c__c195 = P::Unb;
let mut v_c__c196 = P::Unb;
let mut v_c__c199 = P::Unb;
let mut v_c__c200 = P::Unb;
let mut v_c__c201 = P::Unb;
let mut v_c__c202 = P::Unb;
let mut v_c__c203 = P::Unb;
let mut v_c__c204 = P::Unb;
let mut v_c__c205 = P::Unb;
let mut v_c__c206 = P::Unb;
let mut v_c__c208 = P::Unb;
let mut v_c__c209 = P::Unb;
let mut v_c__c210 = P::Unb;
let mut v_c__c211 = P::Unb;
let mut v_c__c212 = P::Unb;
let mut v_c__c213 = P::Unb;
let mut v_c__c214 = P::Unb;
let mut v_c__c215 = P::Unb;
let mut v_c__c218 = P::Unb;
let mut v_c__c219 = P::Unb;
let mut v_c__c220 = P::Unb;
let mut v_c__c223 = P::Unb;
let mut v_c__c224 = P::Unb;
let mut v_c__c225 = P::Unb;
let mut v_c__c226 = P::Unb;
let mut v_c__c227 = P::Unb;
let mut v_c__c228 = P::Unb;
let mut v_c__c229 = P::Unb;
let mut v_c__c230 = P::Unb;
let mut v_c__c231 = P::Unb;
let mut v_c__c233 = P::Unb;
let mut v_c__c234 = P::Unb;
let mut v_c__c239 = P::Unb;
let mut v_cells = P::Unb;
let mut v_drawn = P::Unb;
let mut v_frame = P::Unb;
let mut v_full = P::Unb;
let mut v_k__c205 = P::Unb;
let mut v_k__c207 = P::Unb;
let mut v_k__c209 = P::Unb;
let mut v_k__c210 = P::Unb;
let mut v_k__c216 = P::Unb;
let mut v_k__c217 = P::Unb;
let mut v_k__c221 = P::Unb;
let mut v_k__c222 = P::Unb;
let mut v_k__c223 = P::Unb;
let mut v_k__c224 = P::Unb;
let mut v_k__c225 = P::Unb;
let mut v_k__c230 = P::Unb;
let mut v_k__c232 = P::Unb;
let mut v_k__c237 = P::Unb;
let mut v_k__c238 = P::Unb;
let mut v_kids = P::Unb;
let mut v_kind = P::Unb;
let mut v_mg = P::Unb;
let mut v_mg0 = P::Unb;
let mut v_ml = P::Unb;
let mut v_nc = P::Unb;
let mut v_nr = P::Unb;
let mut v_out = P::Unb;
let mut v_p0 = P::Unb;
let mut v_per_row = P::Unb;
let mut v_pre = P::Unb;
let mut v_row__c194 = P::Unb;
let mut v_row__c195 = P::Unb;
let mut v_row__c196 = P::Unb;
let mut v_row__c199 = P::Unb;
let mut v_skip = P::Unb;
let mut v_small = P::Unb;
let mut v_sts = P::Unb;
let mut v_tgt = P::Unb;
let mut v_tl = P::Unb;
let mut v_used = P::Unb;
let mut v_x__c197 = P::Unb;
let mut v_x__c198 = P::Unb;
let mut v_x__c235 = P::Unb;
let mut v_x__c236 = P::Unb;
v_out = list(vec![]);
v_skip = set_from(vec![])?;
{ let mut it1072 = mkiter(&v_blocks.clone())?; let mut cn1074: i64 = 0; while let Some(x1073) = it1072.next() {
v_bi = P::Int(cn1074);
v_b = x1073;
cn1074 += 1;
if contains(chk(&v_skip)?, chk(&v_bi)?)? {
continue;
}
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? {
if (truthy(&(P::Bool(hconv(&(P::None), "masttitle")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && lt(&(add(chk(&v_bi)?, &(P::Int(1)))?), &(P::Int(len(&v_blocks)?)))? && eq(&(getitem_s(&(getitem(&v_blocks, &add(chk(&v_bi)?, &(P::Int(1)))?)?), "t")?), &(k(21)))? && truthy(&(f__title_row_ok(rd(&v_b)?)?))) {
let a1075 = tup(vec![getitem(&v_blocks, &add(chk(&v_bi)?, &(P::Int(1)))?)?, P::Int(1)]);
let u1076 = unpack(&a1075.clone(), 2)?;
v_tgt = u1076[0].clone();
v_used = u1076[1].clone();
if (lt(&(add(chk(&v_bi)?, &(P::Int(2)))?), &(P::Int(len(&v_blocks)?)))? && eq(&(getitem_s(&(getitem(&v_blocks, &add(chk(&v_bi)?, &(P::Int(2)))?)?), "t")?), &(k(21)))?) {
v_mg0 = f__merge_label_row(rd(&v_tgt)?, getitem(&v_blocks, &add(chk(&v_bi)?, &(P::Int(2)))?)?, P::Bool(false))?;
if (is_none(chk(&v_mg0)?) && gt(&(P::Int(len(&(getitem_s(chk(&v_tgt)?, "rows")?))?)), &(P::Int(1)))?) {
v_pre = f_merge_invisible_rows(f_merge_invisible_cells(f_merge_invisible_columns(deepcopy(chk(&v_tgt)?)?)?)?)?;
if eq(&(P::Int(len(&(getitem_s(chk(&v_pre)?, "rows")?))?)), &(P::Int(1)))? {
v_mg0 = f__merge_label_row(rd(&v_pre)?, getitem(&v_blocks, &add(chk(&v_bi)?, &(P::Int(2)))?)?, P::Bool(false))?;
}
}
if !is_none(chk(&v_mg0)?) {
let a1077 = tup(vec![rd(&v_mg0)?, P::Int(2)]);
let u1078 = unpack(&a1077.clone(), 2)?;
v_tgt = u1078[0].clone();
v_used = u1078[1].clone();
}
}
v_mg = f__merge_label_row(rd(&v_b)?, rd(&v_tgt)?, P::Bool(true))?;
if !is_none(chk(&v_mg)?) {
let _ = meth(chk(&v_skip)?, "update", &[list(b_range(as_i(&add(chk(&v_bi)?, &(P::Int(1)))?)?, as_i(&add(&(add(chk(&v_bi)?, &(P::Int(1)))?), chk(&v_used)?)?)?, as_i(&P::Int(1))?)?)], &[])?;
let _ = k(111);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1079: {
{ let mut it1080 = mkiter(&slice(&(getitem_s(chk(&v_mg)?, "rows")?), &P::None, &P::Int(2))?)?; while let Some(x1081) = it1080.next() {
v_row__c194 = x1081;
{ let mut it1082 = mkiter(&rd(&v_row__c194)?)?; while let Some(x1083) = it1082.next() {
v_c__c194 = x1083;
__o.push(f__cell_text(rd(&v_c__c194)?)?);
} }
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = m_append(chk(&v_out)?, rd(&v_mg)?)?;
continue;
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "mhmerge")?))) && lt(&(add(chk(&v_bi)?, &(P::Int(1)))?), &(P::Int(len(&v_blocks)?)))? && eq(&(getitem_s(&(getitem(&v_blocks, &add(chk(&v_bi)?, &(P::Int(1)))?)?), "t")?), &(k(21)))?) {
v_mg = f__merge_label_row(rd(&v_b)?, getitem(&v_blocks, &add(chk(&v_bi)?, &(P::Int(1)))?)?, P::Bool(false))?;
if (is_none(chk(&v_mg)?) && truthy(&(P::Bool(hconv(&(P::None), "mastpre")?))) && gt(&(P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?)), &(P::Int(1)))?) {
v_pre = f_merge_invisible_rows(f_merge_invisible_cells(f_merge_invisible_columns(deepcopy(chk(&v_b)?)?)?)?)?;
if eq(&(P::Int(len(&(getitem_s(chk(&v_pre)?, "rows")?))?)), &(P::Int(1)))? {
v_mg = f__merge_label_row(rd(&v_pre)?, getitem(&v_blocks, &add(chk(&v_bi)?, &(P::Int(1)))?)?, P::Bool(false))?;
}
}
if !is_none(chk(&v_mg)?) {
let _ = meth(chk(&v_skip)?, "add", &[add(chk(&v_bi)?, &(P::Int(1)))?], &[])?;
let _ = k(112);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1084: {
{ let mut it1085 = mkiter(&slice(&(getitem_s(chk(&v_mg)?, "rows")?), &P::None, &P::Int(1))?)?; while let Some(x1086) = it1085.next() {
v_row__c195 = x1086;
{ let mut it1087 = mkiter(&rd(&v_row__c195)?)?; while let Some(x1088) = it1087.next() {
v_c__c195 = x1088;
__o.push(f__cell_text(rd(&v_c__c195)?)?);
} }
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = m_append(chk(&v_out)?, rd(&v_mg)?)?;
continue;
}
}
{ let mut it1089 = mkiter(&{ let mut __o: Vec<P> = Vec::new();
'l1091: {
{ let mut it1092 = mkiter(&getitem_s(chk(&v_b)?, "rows")?)?; while let Some(x1093) = it1092.next() {
v_row__c196 = x1093;
{ let mut it1094 = mkiter(&rd(&v_row__c196)?)?; while let Some(x1095) = it1094.next() {
v_c__c196 = x1095;
__o.push(rd(&v_c__c196)?);
} }
} }
}
list(__o) })?; while let Some(x1090) = it1089.next() {
v_c = x1090;
let a1096 = f_degen_tables(getitem_s(chk(&v_c)?, "kids")?, P::Bool(true))?;
{ let __vv = a1096.clone(); setitem_s(chk(&v_c)?, "kids", __vv)?; }
} }
v_b = f_merge_invisible_rows(f_merge_invisible_cells(f_merge_invisible_columns(rd(&v_b)?)?)?)?;
v_ml = f_marker_column_list(rd(&v_b)?)?;
if truthy(chk(&v_ml)?) {
let _ = k(113);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1097: {
{ let mut it1098 = mkiter(&rd(&v_ml)?)?; while let Some(x1099) = it1098.next() {
v_x__c197 = x1099;
__o.push(getitem_s(chk(&v_x__c197)?, "text")?);
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = P::Int(len(chk(&v_ml)?)?);
let _ = meth(chk(&v_out)?, "extend", &[rd(&v_ml)?], &[])?;
continue;
}
if (truthy(&(P::Bool(hconv(&(P::None), "toctab")?))) && contains(&(k(114)), &(getitem(glr(265), &P::Int(0))?))?) {
v_tl = f_toc_table_lines(rd(&v_b)?)?;
if truthy(chk(&v_tl)?) {
let _ = k(115);
let _ = slice(&(meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1100: {
{ let mut it1101 = mkiter(&slice(chk(&v_tl)?, &P::None, &P::Int(3))?)?; while let Some(x1102) = it1101.next() {
v_x__c198 = x1102;
__o.push(getitem_s(chk(&v_x__c198)?, "text")?);
} }
}
list(__o) }], &[])?), &P::None, &P::Int(160))?;
let _ = P::Int(len(chk(&v_tl)?)?);
let _ = meth(chk(&v_out)?, "extend", &[rd(&v_tl)?], &[])?;
continue;
}
}
v_cells = { let mut __o: Vec<P> = Vec::new();
'l1103: {
{ let mut it1104 = mkiter(&getitem_s(chk(&v_b)?, "rows")?)?; while let Some(x1105) = it1104.next() {
v_row__c199 = x1105;
{ let mut it1106 = mkiter(&rd(&v_row__c199)?)?; while let Some(x1107) = it1106.next() {
v_c__c199 = x1107;
__o.push(rd(&v_c__c199)?);
} }
} }
}
list(__o) };
v_nr = P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?);
v_nc = { let b1108x0 = m_get_s(chk(&v_b)?, "ncols", None)?; if !truthy(&b1108x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l1109: {
{ let mut it1110 = mkiter(&rd(&v_cells)?)?; while let Some(x1111) = it1110.next() {
v_c__c200 = x1111;
__o.push(add(&(getitem_s(chk(&v_c__c200)?, "c")?), &(m_get_s(chk(&v_c__c200)?, "cs", Some(P::Int(1)))?))?);
} }
}
__o }, None, Some(&P::Int(1)), true)? } else { b1108x0 } };
v_full = { let mut __o: Vec<P> = Vec::new();
'l1112: {
{ let mut it1113 = mkiter(&rd(&v_cells)?)?; while let Some(x1114) = it1113.next() {
v_c__c201 = x1114;
if truthy(&(f__has_content(rd(&v_c__c201)?)?)) {
__o.push(rd(&v_c__c201)?);
}
} }
}
list(__o) };
v_per_row = counter({ let mut __o: Vec<P> = Vec::new();
'l1115: {
{ let mut it1116 = mkiter(&rd(&v_full)?)?; while let Some(x1117) = it1116.next() {
v_c__c202 = x1117;
__o.push(getitem_s(chk(&v_c__c202)?, "r")?);
} }
}
__o })?;
v_frame = { let b1118x0 = P::Bool(truthy(chk(&v_full)?)); if truthy(&b1118x0) { let b1118x1 = P::Bool(le(&(b_minmax(items(&(meth(chk(&v_per_row)?, "values", &[], &[])?))?, None, None, true)?), &(P::Int(1)))?); if truthy(&b1118x1) { P::Bool(!(truthy(&(f__form_like(rd(&v_b)?)?)))) } else { b1118x1 } } else { b1118x0 } };
if (!(truthy(chk(&v_full)?)) && ge(chk(&v_nr)?, &(P::Int(2)))? && ge(chk(&v_nc)?, &(P::Int(2)))?) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
let _ = k(116);
let _ = k(1);
let _ = modulo(&(k(117)), &(tup(vec![rd(&v_nr)?, rd(&v_nc)?])))?;
continue;
}
v_drawn = { let b1119x0 = P::Bool(eq(chk(&v_nr)?, &(P::Int(1)))?); if truthy(&b1119x0) { let b1119x1 = { let b1120x0 = P::Bool(ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(3)))?); if !truthy(&b1120x0) { { let b1121x0 = P::Bool(eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(2)))?); if truthy(&b1121x0) { { let mut __r = true;
'l1122: {
{ let mut it1123 = mkiter(&rd(&v_full)?)?; while let Some(x1124) = it1123.next() {
v_c__c203 = x1124;
if !(ge(&(P::Int(len(&(f__cell_text(rd(&v_c__c203)?)?))?)), &(P::Int(20)))?) { __r = false; break 'l1122; }
} }
}
P::Bool(__r) } } else { b1121x0 } } } else { b1120x0 } }; if truthy(&b1119x1) { let b1119x2 = { let mut __r = true;
'l1125: {
{ let mut it1126 = mkiter(&rd(&v_full)?)?; while let Some(x1127) = it1126.next() {
v_c__c204 = x1127;
if !((truthy(&(m_get_s(chk(&v_c__c204)?, "bv", None)?)) && truthy(&(P::Bool(b_any(&items(&(getitem_s(chk(&v_c__c204)?, "bv")?))?)))))) { __r = false; break 'l1125; }
} }
}
P::Bool(__r) }; if truthy(&b1119x2) { P::Bool(!(le(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1128: {
{ let mut it1129 = mkiter(&rd(&v_full)?)?; while let Some(x1130) = it1129.next() {
v_c__c205 = x1130;
{ let mut it1131 = mkiter(&getitem_s(chk(&v_c__c205)?, "kids")?)?; while let Some(x1132) = it1131.next() {
v_k__c205 = x1132;
if eq(&(getitem_s(chk(&v_k__c205)?, "t")?), &(k(6)))? {
__o.push(P::Int(len(&(m_get_s(chk(&v_k__c205)?, "text", Some(k(1)))?))?));
}
} }
} }
}
__o }, None)?), &(P::Int(120)))?)) } else { b1119x2 } } else { b1119x1 } } else { b1119x0 } };
v__mastline = { let b1133x0 = { let b1134x0 = P::Bool(hconv(&(P::None), "mastline")?); if !truthy(&b1134x0) { P::Bool(hconv(&(P::None), "mastjoin")?) } else { b1134x0 } }; if truthy(&b1133x0) { let b1133x1 = P::Bool(eq(chk(&v_nr)?, &(P::Int(1)))?); if truthy(&b1133x1) { let b1133x2 = P::Bool(ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(4)))?); if truthy(&b1133x2) { let b1133x3 = { let mut __r = true;
'l1135: {
{ let mut it1136 = mkiter(&rd(&v_full)?)?; while let Some(x1137) = it1136.next() {
v_c__c206 = x1137;
if !(truthy(&({ let mut __r = true;
'l1138: {
{ let mut it1139 = mkiter(&getitem_s(chk(&v_c__c206)?, "kids")?)?; while let Some(x1140) = it1139.next() {
v_k__c207 = x1140;
if !(eq(&(getitem_s(chk(&v_k__c207)?, "t")?), &(k(6)))?) { __r = false; break 'l1138; }
} }
}
P::Bool(__r) }))) { __r = false; break 'l1135; }
} }
}
P::Bool(__r) }; if truthy(&b1133x3) { let b1133x4 = { let b1141x0 = P::Bool(!(truthy(&(P::Bool(hconv(&(P::None), "mastjoin")?))))); if !truthy(&b1141x0) { let b1141x1 = P::Bool(hconv(&(P::None), "mastjoin2")?); if !truthy(&b1141x1) { let b1141x2 = P::Bool(hconv(&(P::None), "mastline")?); if !truthy(&b1141x2) { { let mut __r = true;
'l1142: {
{ let mut it1143 = mkiter(&rd(&v_full)?)?; while let Some(x1144) = it1143.next() {
v_c__c208 = x1144;
if !((eq(&(P::Int(len(&(getitem_s(chk(&v_c__c208)?, "kids")?))?)), &(P::Int(1)))? && !contains(&(m_get_s(&(getitem(&(getitem_s(chk(&v_c__c208)?, "kids")?), &P::Int(0))?), "text", Some(k(1)))?), &(k(5)))?)) { __r = false; break 'l1142; }
} }
}
P::Bool(__r) } } else { b1141x2 } } else { b1141x1 } } else { b1141x0 } }; if truthy(&b1133x4) { P::Bool(le(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1145: {
{ let mut it1146 = mkiter(&rd(&v_full)?)?; while let Some(x1147) = it1146.next() {
v_c__c209 = x1147;
{ let mut it1148 = mkiter(&getitem_s(chk(&v_c__c209)?, "kids")?)?; while let Some(x1149) = it1148.next() {
v_k__c209 = x1149;
__o.push(P::Int(len(&(m_get_s(chk(&v_k__c209)?, "text", Some(k(1)))?))?));
} }
} }
}
__o }, None)?), &(P::Int(160)))?) } else { b1133x4 } } else { b1133x3 } } else { b1133x2 } } else { b1133x1 } } else { b1133x0 } };
if (!(truthy(chk(&v_drawn)?)) && truthy(&(P::Bool(hconv(&(P::None), "rtffigrow")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(118)))? && eq(chk(&v_nr)?, &(P::Int(1)))? && ge(&(P::Int(len(chk(&v_cells)?)?)), &(P::Int(3)))? && truthy(chk(&v_full)?) && truthy(&({ let mut __r = false;
'l1150: {
{ let mut it1151 = mkiter(&rd(&v_cells)?)?; while let Some(x1152) = it1151.next() {
v_c__c210 = x1152;
{ let mut it1153 = mkiter(&getitem_s(chk(&v_c__c210)?, "kids")?)?; while let Some(x1154) = it1153.next() {
v_k__c210 = x1154;
if eq(&(getitem_s(chk(&v_k__c210)?, "t")?), &(k(32)))? { __r = true; break 'l1150; }
} }
} }
}
P::Bool(__r) })) && truthy(&({ let mut __r = true;
'l1155: {
{ let mut it1156 = mkiter(&rd(&v_cells)?)?; while let Some(x1157) = it1156.next() {
v_c__c211 = x1157;
if !((truthy(&(m_get_s(chk(&v_c__c211)?, "bv", None)?)) && truthy(&(P::Bool(b_all(&items(&(getitem_s(chk(&v_c__c211)?, "bv")?))?)))))) { __r = false; break 'l1155; }
} }
}
P::Bool(__r) }))) {
v_drawn = P::Bool(true);
}
if (!(truthy(chk(&v_drawn)?)) && truthy(&(P::Bool(hconv(&(P::None), "rowkeep4")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(119)))? && eq(chk(&v_nr)?, &(P::Int(1)))? && ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(4)))? && !(truthy(&(m_get_s(chk(&v_b)?, "merged_invisible", None)?))) && !(truthy(chk(&v__mastline)?))) {
v_drawn = P::Bool(true);
}
if (!(truthy(chk(&v_drawn)?)) && truthy(&(P::Bool(hconv(&(P::None), "row1keep3")?))) && contains(&(k(120)), &(getitem(glr(265), &P::Int(0))?))? && eq(chk(&v_nr)?, &(P::Int(1)))? && ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(3)))? && !(truthy(&(m_get_s(chk(&v_b)?, "merged_invisible", None)?))) && truthy(&({ let mut __r = true;
'l1158: {
{ let mut it1159 = mkiter(&rd(&v_full)?)?; while let Some(x1160) = it1159.next() {
v_c__c212 = x1160;
if !((eq(&(P::Int(len(&(getitem_s(chk(&v_c__c212)?, "kids")?))?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(&(getitem_s(chk(&v_c__c212)?, "kids")?), &P::Int(0))?), "t")?), &(k(6)))?)) { __r = false; break 'l1158; }
} }
}
P::Bool(__r) }))) {
v_drawn = P::Bool(true);
}
if (!(truthy(chk(&v_drawn)?)) && eq(chk(&v_nr)?, &(P::Int(1)))? && ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(2)))? && eq(&(getitem(glr(265), &P::Int(0))?), &(k(25)))? && truthy(&(P::Bool(hconv(&(P::None), "hwxrow1keep")?))) && !(truthy(chk(&v__mastline)?)) && (ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(3)))? || ge(&(P::Int(len(chk(&v_cells)?)?)), &(P::Int(4)))?) && !((eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(2)))? && truthy(&(m_rx(glr(101), 2, &f__cell_text(getitem(chk(&v_full)?, &P::Int(0))?)?)?))))) {
v_drawn = P::Bool(true);
}
if (!(truthy(chk(&v_drawn)?)) && eq(chk(&v_nr)?, &(P::Int(1)))? && ((eq(&(getitem(glr(265), &P::Int(0))?), &(k(121)))? && truthy(&(P::Bool(hconv(&(P::None), "htmlth1row")?)))) || (eq(&(getitem(glr(265), &P::Int(0))?), &(k(122)))? && truthy(&(P::Bool(hconv(&(P::None), "epubth1row")?))))) && ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(2)))? && truthy(&({ let mut __r = false;
'l1161: {
{ let mut it1162 = mkiter(&rd(&v_full)?)?; while let Some(x1163) = it1162.next() {
v_c__c213 = x1163;
if truthy(&(m_get_s(chk(&v_c__c213)?, "header", None)?)) { __r = true; break 'l1161; }
} }
}
P::Bool(__r) })) && !(truthy(&({ let mut __r = false;
'l1164: {
{ let mut it1165 = mkiter(&rd(&v_full)?)?; while let Some(x1166) = it1165.next() {
v_c__c214 = x1166;
if truthy(&(m_get_s(chk(&v_c__c214)?, "hrow", None)?)) { __r = true; break 'l1164; }
} }
}
P::Bool(__r) })))) {
v_drawn = P::Bool(true);
}
if (!(truthy(chk(&v_drawn)?)) && eq(chk(&v_nr)?, &(P::Int(1)))? && eq(&(getitem(glr(265), &P::Int(0))?), &(k(122)))? && truthy(&(P::Bool(hconv(&(P::None), "epubrow2prose")?))) && ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(2)))? && truthy(&({ let mut __r = true;
'l1167: {
{ let mut it1168 = mkiter(&rd(&v_full)?)?; while let Some(x1169) = it1168.next() {
v_c__c215 = x1169;
if !((ge(&(P::Int(len(&(rx_sub(glr(29), &k(1), &meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1170: {
{ let mut it1171 = mkiter(&getitem_s(chk(&v_c__c215)?, "kids")?)?; while let Some(x1172) = it1171.next() {
v_k__c216 = x1172;
if eq(&(getitem_s(chk(&v_k__c216)?, "t")?), &(k(6)))? {
__o.push(m_get_s(chk(&v_k__c216)?, "text", Some(k(1)))?);
}
} }
}
list(__o) }], &[])?, None)?))?)), &(P::Int(150)))? && truthy(&({ let mut __r = true;
'l1173: {
{ let mut it1174 = mkiter(&getitem_s(chk(&v_c__c215)?, "kids")?)?; while let Some(x1175) = it1174.next() {
v_k__c217 = x1175;
if !((eq(&(getitem_s(chk(&v_k__c217)?, "t")?), &(k(6)))? && !(truthy(&(m_get_s(chk(&v_k__c217)?, "heading", None)?))))) { __r = false; break 'l1173; }
} }
}
P::Bool(__r) })))) { __r = false; break 'l1167; }
} }
}
P::Bool(__r) }))) {
v_drawn = P::Bool(true);
}
if (!(truthy(chk(&v_drawn)?)) && eq(chk(&v_nc)?, &(P::Int(1)))? && ge(chk(&v_nr)?, &(P::Int(2)))? && eq(&(getitem(glr(265), &P::Int(0))?), &(k(122)))? && truthy(&(P::Bool(hconv(&(P::None), "epub1colth")?))) && truthy(&({ let mut __r = false;
'l1176: {
{ let mut it1177 = mkiter(&rd(&v_cells)?)?; while let Some(x1178) = it1177.next() {
v_c__c218 = x1178;
if truthy(&(m_get_s(chk(&v_c__c218)?, "header", None)?)) { __r = true; break 'l1176; }
} }
}
P::Bool(__r) })) && ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(2)))?) {
v_drawn = P::Bool(true);
}
if truthy(chk(&v_drawn)?) {
let _ = k(123);
let _ = meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1179: {
{ let mut it1180 = mkiter(&slice(chk(&v_full)?, &P::None, &P::Int(6))?)?; while let Some(x1181) = it1180.next() {
v_c__c219 = x1181;
__o.push(f__cell_text(rd(&v_c__c219)?)?);
} }
}
list(__o) }], &[])?;
let _ = modulo(&(k(117)), &(tup(vec![rd(&v_nr)?, rd(&v_nc)?])))?;
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
if (truthy(&(m_get_s(chk(&v_b)?, "slide_grid", None)?)) && truthy(&(P::Bool(hconv(&(P::None), "slidegrid")?))) && gt(&(P::Int(len(chk(&v_cells)?)?)), &(P::Int(1)))? && truthy(chk(&v_full)?) && (ge(chk(&v_nr)?, &(P::Int(3)))? || ge(&(b_minmax(items(&(meth(chk(&v_per_row)?, "values", &[], &[])?))?, None, None, true)?), &(P::Int(2)))?)) {
let _ = k(124);
let _ = meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1182: {
{ let mut it1183 = mkiter(&slice(chk(&v_full)?, &P::None, &P::Int(6))?)?; while let Some(x1184) = it1183.next() {
v_c__c220 = x1184;
__o.push(f__cell_text(rd(&v_c__c220)?)?);
} }
}
list(__o) }], &[])?;
let _ = modulo(&(k(117)), &(tup(vec![rd(&v_nr)?, rd(&v_nc)?])))?;
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
if (truthy(&(P::Bool(hconv(&(P::None), "captab")?))) && eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))? && contains(&(k(76)), &(getitem(glr(265), &P::Int(0))?))? && eq(&(P::Int(len(&({ let mut __o: Vec<P> = Vec::new();
'l1185: {
{ let mut it1186 = mkiter(&getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "kids")?)?; while let Some(x1187) = it1186.next() {
v_k__c221 = x1187;
if !((eq(&(getitem_s(chk(&v_k__c221)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c221)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_k__c221)?);
}
} }
}
list(__o) }))?)), &(P::Int(1)))? && truthy(&(m_rx(glr(102), 0, &f__cell_text(getitem(chk(&v_full)?, &P::Int(0))?)?)?)) && le(&(P::Int(len(&(f__cell_text(getitem(chk(&v_full)?, &P::Int(0))?)?))?)), &(P::Int(150)))?) {
v__k1 = getitem(&({ let mut __o: Vec<P> = Vec::new();
'l1188: {
{ let mut it1189 = mkiter(&getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "kids")?)?; while let Some(x1190) = it1189.next() {
v_k__c222 = x1190;
if !((eq(&(getitem_s(chk(&v_k__c222)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c222)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_k__c222)?);
}
} }
}
list(__o) }), &P::Int(0))?;
if (truthy(&(P::Bool(hconv(&(P::None), "tabpart")?))) && eq(chk(&v_nr)?, &(P::Int(1)))? && eq(chk(&v_nc)?, &(P::Int(1)))? && eq(&(getitem_s(chk(&v__k1)?, "t")?), &(k(6)))? && truthy(&(m_get_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "shade", None)?)) && truthy(&(f__band_visible(getitem(chk(&v_full)?, &P::Int(0))?, rd(&v__k1)?)?)) && truthy(&(f__banner_bold(getitem(chk(&v_full)?, &P::Int(0))?, rd(&v__k1)?)?)) && !(truthy(&(m_get_s(chk(&v__k1)?, "list", None)?)))) {
v__k1 = { let __d = b_dict_copy(chk(&v__k1)?)?; setitem_s(&__d, "_banner", P::Bool(true))?; setitem_s(&__d, "text", f__cell_text(getitem(chk(&v_full)?, &P::Int(0))?)?)?; __d };
let _ = k(125);
let _ = slice(&(getitem_s(chk(&v__k1)?, "text")?), &P::None, &P::Int(80))?;
let _ = m_append(chk(&v_out)?, rd(&v__k1)?)?;
continue;
}
let _ = k(126);
let _ = slice(&(f__cell_text(getitem(chk(&v_full)?, &P::Int(0))?)?), &P::None, &P::Int(80))?;
let _ = modulo(&(k(117)), &(tup(vec![rd(&v_nr)?, rd(&v_nc)?])))?;
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
if (eq(&(P::Int(len(chk(&v_cells)?)?)), &(P::Int(1)))? || eq(chk(&v_nr)?, &(P::Int(1)))? || eq(chk(&v_nc)?, &(P::Int(1)))? || truthy(chk(&v_frame)?) || !(truthy(chk(&v_full)?))) {
v_kids = { let mut __o: Vec<P> = Vec::new();
'l1191: {
{ let mut it1192 = mkiter(&list(b_sorted(items(chk(&v_full)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(tup(vec![getitem_s(&v_c, "r")?, getitem_s(&v_c, "c")?]))
})) }), false)?))?; while let Some(x1193) = it1192.next() {
v_c__c223 = x1193;
{ let mut it1194 = mkiter(&getitem_s(chk(&v_c__c223)?, "kids")?)?; while let Some(x1195) = it1194.next() {
v_k__c223 = x1195;
__o.push(rd(&v_k__c223)?);
} }
} }
}
list(__o) };
v_kind = if (truthy(chk(&v_frame)?) && gt(chk(&v_nr)?, &(P::Int(1)))? && gt(chk(&v_nc)?, &(P::Int(1)))?) { k(127) } else { modulo(&(k(128)), &(tup(vec![rd(&v_nr)?, rd(&v_nc)?])))? };
v__mj = { let b1196x0 = P::Bool(hconv(&(P::None), "mastjoin")?); if truthy(&b1196x0) { let b1196x1 = P::Bool(contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?); if truthy(&b1196x1) { let b1196x2 = P::Bool(eq(chk(&v_nr)?, &(P::Int(1)))?); if truthy(&b1196x2) { let b1196x3 = P::Bool(ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(4)))?); if truthy(&b1196x3) { let b1196x4 = { let mut __r = true;
'l1197: {
{ let mut it1198 = mkiter(&rd(&v_full)?)?; while let Some(x1199) = it1198.next() {
v_c__c224 = x1199;
{ let mut it1200 = mkiter(&getitem_s(chk(&v_c__c224)?, "kids")?)?; while let Some(x1201) = it1200.next() {
v_k__c224 = x1201;
if !(eq(&(getitem_s(chk(&v_k__c224)?, "t")?), &(k(6)))?) { __r = false; break 'l1197; }
} }
} }
}
P::Bool(__r) }; if truthy(&b1196x4) { let b1196x5 = P::Bool(le(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1202: {
{ let mut it1203 = mkiter(&rd(&v_full)?)?; while let Some(x1204) = it1203.next() {
v_c__c225 = x1204;
{ let mut it1205 = mkiter(&getitem_s(chk(&v_c__c225)?, "kids")?)?; while let Some(x1206) = it1205.next() {
v_k__c225 = x1206;
__o.push(P::Int(len(&(m_get_s(chk(&v_k__c225)?, "text", Some(k(1)))?))?));
} }
} }
}
__o }, None)?), &(P::Int(160)))?); if truthy(&b1196x5) { { let b1207x0 = P::Bool(hconv(&(P::None), "mastjoin2")?); if !truthy(&b1207x0) { { let mut __r = true;
'l1208: {
{ let mut it1209 = mkiter(&rd(&v_full)?)?; while let Some(x1210) = it1209.next() {
v_c__c226 = x1210;
if !((eq(&(P::Int(len(&(getitem_s(chk(&v_c__c226)?, "kids")?))?)), &(P::Int(1)))? && !contains(&(m_get_s(&(getitem(&(getitem_s(chk(&v_c__c226)?, "kids")?), &P::Int(0))?), "text", Some(k(1)))?), &(k(5)))?)) { __r = false; break 'l1208; }
} }
}
P::Bool(__r) } } else { b1207x0 } } } else { b1196x5 } } else { b1196x4 } } else { b1196x3 } } else { b1196x2 } } else { b1196x1 } } else { b1196x0 } };
if (truthy(chk(&v__mj)?) || (eq(chk(&v_nr)?, &(P::Int(1)))? && gt(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))? && truthy(&({ let mut __r = true;
'l1211: {
{ let mut it1212 = mkiter(&rd(&v_full)?)?; while let Some(x1213) = it1212.next() {
v_c__c227 = x1213;
if !((eq(&(P::Int(len(&(getitem_s(chk(&v_c__c227)?, "kids")?))?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(&(getitem_s(chk(&v_c__c227)?, "kids")?), &P::Int(0))?), "t")?), &(k(6)))? && !contains(&(m_get_s(&(getitem(&(getitem_s(chk(&v_c__c227)?, "kids")?), &P::Int(0))?), "text", Some(k(1)))?), &(k(5)))?)) { __r = false; break 'l1211; }
} }
}
P::Bool(__r) })) && le(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1214: {
{ let mut it1215 = mkiter(&rd(&v_full)?)?; while let Some(x1216) = it1215.next() {
v_c__c228 = x1216;
__o.push(P::Int(len(&(m_get_s(&(getitem(&(getitem_s(chk(&v_c__c228)?, "kids")?), &P::Int(0))?), "text", Some(k(1)))?))?));
} }
}
__o }, None)?), &(P::Int(120)))?)) {
v_p0 = b_dict_copy(&(getitem(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "kids")?), &P::Int(0))?))?;
v__mj2 = { let b1217x0 = rd(&v__mj)?; if truthy(&b1217x0) { P::Bool(!(truthy(&({ let mut __r = true;
'l1218: {
{ let mut it1219 = mkiter(&rd(&v_full)?)?; while let Some(x1220) = it1219.next() {
v_c__c229 = x1220;
if !((eq(&(P::Int(len(&(getitem_s(chk(&v_c__c229)?, "kids")?))?)), &(P::Int(1)))? && !contains(&(m_get_s(&(getitem(&(getitem_s(chk(&v_c__c229)?, "kids")?), &P::Int(0))?), "text", Some(k(1)))?), &(k(5)))?)) { __r = false; break 'l1218; }
} }
}
P::Bool(__r) })))) } else { b1217x0 } };
if truthy(chk(&v__mj)?) {
let a1226 = meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1221: {
{ let mut it1222 = mkiter(&rd(&v_full)?)?; while let Some(x1223) = it1222.next() {
v_c__c230 = x1223;
{ let mut it1224 = mkiter(&getitem_s(chk(&v_c__c230)?, "kids")?)?; while let Some(x1225) = it1224.next() {
v_k__c230 = x1225;
if truthy(&(m_strip(&(m_get_s(chk(&v_k__c230)?, "text", Some(k(1)))?), 3)?)) {
__o.push(m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_k__c230)?, "text", Some(k(1)))?, None)?), 3)?);
}
} }
} }
}
list(__o) }], &[])?;
{ let __vv = a1226.clone(); setitem_s(chk(&v_p0)?, "text", __vv)?; }
v_full = { let mut __o: Vec<P> = Vec::new();
'l1227: {
{ let mut it1228 = mkiter(&rd(&v_full)?)?; while let Some(x1229) = it1228.next() {
v_c__c231 = x1229;
__o.push({ let __d = b_dict_copy(chk(&v_c__c231)?)?; setitem_s(&__d, "kids", list(vec![{ let __d = b_dict_copy(&(getitem(&(getitem_s(chk(&v_c__c231)?, "kids")?), &P::Int(0))?))?; setitem_s(&__d, "text", meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1230: {
{ let mut it1231 = mkiter(&getitem_s(chk(&v_c__c231)?, "kids")?)?; while let Some(x1232) = it1231.next() {
v_k__c232 = x1232;
__o.push(m_get_s(chk(&v_k__c232)?, "text", Some(k(1)))?);
} }
}
list(__o) }], &[])?)?; __d }]))?; __d });
} }
}
list(__o) };
} else {
let a1236 = meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1233: {
{ let mut it1234 = mkiter(&rd(&v_full)?)?; while let Some(x1235) = it1234.next() {
v_c__c233 = x1235;
__o.push(m_strip(&(getitem_s(&(getitem(&(getitem_s(chk(&v_c__c233)?, "kids")?), &P::Int(0))?), "text")?), 3)?);
} }
}
list(__o) }], &[])?;
{ let __vv = a1236.clone(); setitem_s(chk(&v_p0)?, "text", __vv)?; }
}
let _ = meth(chk(&v_p0)?, "pop", &[k(15), P::None], &[])?;
v_sts = { let mut __o: Vec<P> = Vec::new();
'l1237: {
{ let mut it1238 = mkiter(&rd(&v_full)?)?; while let Some(x1239) = it1238.next() {
v_c__c234 = x1239;
__o.push({ let b1240x0 = m_get_s(&(getitem(&(getitem_s(chk(&v_c__c234)?, "kids")?), &P::Int(0))?), "style", None)?; if !truthy(&b1240x0) { dict_from(vec![])? } else { b1240x0 } });
} }
}
list(__o) };
v_big = b_minmax(items(chk(&v_sts)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(tup(vec![m_get_s(&v_x, "size", Some(P::Int(0)))?, P::Bool(truthy(&(m_get_s(&v_x, "bold", None)?)))]))
})) }), None, true)?;
let a1247 = { let __d = b_dict_copy(chk(&v_big)?)?; setitem_s(&__d, "bold", if (truthy(&(P::Bool(hconv(&(P::None), "row1bold")?))) && contains(&(k(76)), &(getitem(glr(265), &P::Int(0))?))?) { { let mut __r = true;
'l1241: {
{ let mut it1242 = mkiter(&rd(&v_sts)?)?; while let Some(x1243) = it1242.next() {
v_x__c235 = x1243;
if !(truthy(&(m_get_s(chk(&v_x__c235)?, "bold", None)?))) { __r = false; break 'l1241; }
} }
}
P::Bool(__r) } } else { { let mut __r = false;
'l1244: {
{ let mut it1245 = mkiter(&rd(&v_sts)?)?; while let Some(x1246) = it1245.next() {
v_x__c236 = x1246;
if truthy(&(m_get_s(chk(&v_x__c236)?, "bold", None)?)) { __r = true; break 'l1244; }
} }
}
P::Bool(__r) } })?; __d };
{ let __vv = a1247.clone(); setitem_s(chk(&v_p0)?, "style", __vv)?; }
let a1248 = P::Bool(true);
{ let __vv = a1248.clone(); setitem_s(chk(&v_p0)?, "banner", __vv)?; }
if (truthy(chk(&v__mj)?) && (eq(&(getitem(glr(265), &P::Int(0))?), &(k(119)))? || truthy(chk(&v__mj2)?))) {
v_small = b_minmax(items(chk(&v_sts)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(tup(vec![m_get_s(&v_x, "size", Some(P::Int(0)))?, P::Bool(truthy(&(m_get_s(&v_x, "bold", None)?)))]))
})) }), None, false)?;
let a1249 = { let __d = b_dict_copy(chk(&v_small)?)?; setitem_s(&__d, "bold", P::Bool(false))?; __d };
{ let __vv = a1249.clone(); setitem_s(chk(&v_p0)?, "style", __vv)?; }
let _ = meth(chk(&v_p0)?, "pop", &[k(129), P::None], &[])?;
}
if truthy(chk(&v__mj)?) {
let a1250 = P::Bool(true);
{ let __vv = a1250.clone(); setitem_s(chk(&v_p0)?, "masthead", __vv)?; }
}
v_kids = list(vec![rd(&v_p0)?]);
v_kind = k(130);
} else {
if (eq(chk(&v_nr)?, &(P::Int(1)))? && eq(&(P::Int(len(chk(&v_kids)?)?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(chk(&v_kids)?, &P::Int(0))?), "t")?), &(k(6)))? && truthy(&(m_get_s(chk(&v_b)?, "merged_invisible", None)?))) {
v_kids = list(vec![{ let __d = b_dict_copy(&(getitem(chk(&v_kids)?, &P::Int(0))?))?; setitem_s(&__d, "banner", P::Bool(true))?; __d }]);
v_kind = k(130);
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "degband")?))) && !(truthy(&v_nested)) && eq(chk(&v_nc)?, &(P::Int(1)))? && ge(chk(&v_nr)?, &(P::Int(2)))? && contains(&(k(131)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(m_startswith(chk(&v_kind)?, &k(21), true)?)) && truthy(chk(&v_full)?) && eq(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "r")?), &(P::Int(0)))?) {
v__c0 = getitem(chk(&v_full)?, &P::Int(0))?;
v__k0 = { let mut __o: Vec<P> = Vec::new();
'l1251: {
{ let mut it1252 = mkiter(&getitem_s(chk(&v__c0)?, "kids")?)?; while let Some(x1253) = it1252.next() {
v_k__c237 = x1253;
if !((eq(&(getitem_s(chk(&v_k__c237)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c237)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_k__c237)?);
}
} }
}
list(__o) };
if (eq(&(P::Int(len(chk(&v__k0)?)?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(chk(&v__k0)?, &P::Int(0))?), "t")?), &(k(6)))? && truthy(&(m_get_s(chk(&v__c0)?, "shade", None)?)) && truthy(&(f__band_visible(rd(&v__c0)?, getitem(chk(&v__k0)?, &P::Int(0))?)?)) && truthy(&(f__banner_bold(rd(&v__c0)?, getitem(chk(&v__k0)?, &P::Int(0))?)?)) && !(truthy(&(m_get_s(&(getitem(chk(&v__k0)?, &P::Int(0))?), "list", None)?))) && le(&(P::Int(len(&(m_strip(&({ let b1254x0 = m_get_s(&(getitem(chk(&v__k0)?, &P::Int(0))?), "text", None)?; if !truthy(&b1254x0) { k(1) } else { b1254x0 } }), 3)?))?)), &(P::Int(100)))? && !contains(&(m_strip(&({ let b1255x0 = m_get_s(&(getitem(chk(&v__k0)?, &P::Int(0))?), "text", None)?; if !truthy(&b1255x0) { k(1) } else { b1255x0 } }), 3)?), &(k(5)))?) {
v_kids = { let mut __o: Vec<P> = Vec::new();
'l1256: {
{ let mut it1257 = mkiter(&rd(&v_kids)?)?; while let Some(x1258) = it1257.next() {
v_k__c238 = x1258;
__o.push(if is(chk(&v_k__c238)?, &(getitem(chk(&v__k0)?, &P::Int(0))?)) { { let __d = b_dict_copy(chk(&v_k__c238)?)?; setitem_s(&__d, "_banner", P::Bool(true))?; setitem_s(&__d, "_degband", P::Bool(true))?; setitem_s(&__d, "style", { let __d = b_dict_copy(&({ let b1259x0 = m_get_s(chk(&v_k__c238)?, "style", None)?; if !truthy(&b1259x0) { dict_from(vec![])? } else { b1259x0 } }))?; setitem_s(&__d, "bold", P::Bool(true))?; __d })?; __d } } else { rd(&v_k__c238)? });
} }
}
list(__o) };
let _ = k(132);
let _ = slice(&({ let b1260x0 = m_get_s(&(getitem(chk(&v__k0)?, &P::Int(0))?), "text", None)?; if !truthy(&b1260x0) { k(1) } else { b1260x0 } }), &P::None, &P::Int(80))?;
}
}
let _ = if !contains(&(k(133)), chk(&v_kind)?)? { k(134) } else { if eq(chk(&v_kind)?, &(k(127)))? { k(135) } else { k(136) } };
let _ = meth(&(k(31)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1261: {
{ let mut it1262 = mkiter(&slice(chk(&v_full)?, &P::None, &P::Int(6))?)?; while let Some(x1263) = it1262.next() {
v_c__c239 = x1263;
__o.push(f__cell_text(rd(&v_c__c239)?)?);
} }
}
list(__o) }], &[])?;
let _ = rd(&v_kind)?;
let _ = modulo(&(k(117)), &(tup(vec![rd(&v_nr)?, rd(&v_nc)?])))?;
let _ = m_append(chk(&v_out)?, dict_from(vec![(k(18), k(20)), (k(66), rd(&v_kids)?), (k(74), m_get_s(chk(&v_b)?, "page", None)?), (k(137), rd(&v_kind)?), (k(138), m_get_s(chk(&v_b)?, "caption", None)?)])?)?;
continue;
}
} else {
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a1264 = f_degen_tables(getitem_s(chk(&v_b)?, "kids")?, P::Bool(false))?;
{ let __vv = a1264.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__form_like(mut v_t: P) -> R<P> {
let mut v_c__c240 = P::Unb;
let mut v_form = P::Unb;
let mut v_i = P::Unb;
let mut v_i__c240 = P::Unb;
let mut v_idx = P::Unb;
let mut v_row = P::Unb;
let mut v_rows_with = P::Unb;
let mut v_single = P::Unb;
let a1265 = P::Int(0);
v_rows_with = a1265.clone();
v_form = a1265.clone();
v_single = a1265.clone();
{ let mut it1266 = mkiter(&getitem_s(&v_t, "rows")?)?; while let Some(x1267) = it1266.next() {
v_row = x1267;
v_row = list(b_sorted(items(chk(&v_row)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?);
v_idx = { let mut __o: Vec<P> = Vec::new();
'l1268: {
{ let mut it1269 = mkiter(&rd(&v_row)?)?; let mut cn1271: i64 = 0; while let Some(x1270) = it1269.next() {
v_i__c240 = P::Int(cn1271);
v_c__c240 = x1270;
cn1271 += 1;
if truthy(&(f__has_content(rd(&v_c__c240)?)?)) {
__o.push(rd(&v_i__c240)?);
}
} }
}
list(__o) };
if !eq(&(P::Int(len(chk(&v_idx)?)?)), &(P::Int(1)))? {
continue;
}
v_rows_with = iadd(&rd(&v_rows_with)?, &P::Int(1))?;
if eq(&(P::Int(len(chk(&v_row)?)?)), &(P::Int(1)))? {
v_single = iadd(&rd(&v_single)?, &P::Int(1))?;
}
v_i = getitem(chk(&v_idx)?, &P::Int(0))?;
if (eq(chk(&v_i)?, &(P::Int(0)))? && gt(&(P::Int(len(chk(&v_row)?)?)), &(P::Int(1)))?) {
v_form = iadd(&rd(&v_form)?, &P::Int(1))?;
}
} }
if (gt(chk(&v_rows_with)?, &(P::Int(0)))? && ge(chk(&v_form)?, &(b_minmax(vec![P::Int(1), div(chk(&v_rows_with)?, &(P::Int(2)))?], None, None, true)?))?) {
return Ok(P::Bool(true));
}
return Ok({ let b1272x0 = P::Bool(hconv(&(P::None), "formbanner")?); if truthy(&b1272x0) { let b1272x1 = P::Bool(ge(chk(&v_form)?, &(P::Int(3)))?); if truthy(&b1272x1) { P::Bool(ge(chk(&v_form)?, &(b_minmax(vec![P::Int(1), div(&(sub(chk(&v_rows_with)?, chk(&v_single)?)?), &(P::Int(2)))?], None, None, true)?))?) } else { b1272x1 } } else { b1272x0 } });
Ok(P::None)
}

pub fn f__has_content(mut v_cell: P) -> R<P> {
let mut v_k = P::Unb;
{ let mut it1273 = mkiter(&m_get_s(&v_cell, "kids", Some(list(vec![])))?)?; while let Some(x1274) = it1273.next() {
v_k = x1274;
if (eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_k)?, "text", Some(k(1)))?), 3)?)) && !contains(&(k(139)), &(m_get_s(chk(&v_k)?, "role", None)?))?) {
return Ok(P::Bool(true));
}
if contains(&(k(140)), &(getitem_s(chk(&v_k)?, "t")?))? {
return Ok(P::Bool(true));
}
if (eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(20)))? && truthy(&(f__has_content(rd(&v_k)?)?))) {
return Ok(P::Bool(true));
}
} }
return Ok(P::Bool(false));
Ok(P::None)
}

pub fn f__tph_ok(mut v_b: P, mut v_text: P) -> R<P> {
let mut v_t = P::Unb;
if (!eq(&(getitem(glr(265), &P::Int(0))?), &(k(141)))? || !(truthy(&(m_get_s(&v_b, "slide_title", None)?))) || truthy(&(m_get_s(&v_b, "implicit_title", None)?))) {
return Ok(P::Bool(false));
}
v_t = m_strip(&v_text, 3)?;
if (!(truthy(chk(&v_t)?)) || gt(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(400)))? || contains(chk(&v_t)?, &(k(5)))? || truthy(&(m_rx(glr(103), 1, &rd(&v_t)?)?)) || truthy(&(m_rx(glr(104), 0, &rd(&v_t)?)?))) {
return Ok(P::Bool(false));
}
if (truthy(&(m_rx(glr(105), 1, &rd(&v_t)?)?)) || !(truthy(&(m_rx(glr(70), 1, &rd(&v_t)?)?)))) {
return Ok(P::Bool(false));
}
return Ok(P::Bool(true));
Ok(P::None)
}

pub fn f__ulsub_ok(mut v_b: P, mut v_text: P) -> R<P> {
let mut v_t = P::Unb;
v_t = meth(&(k(0)), "join", &[meth(&({ let b1276x0 = v_text.clone(); if !truthy(&b1276x0) { k(1) } else { b1276x0 } }), "split", &[], &[])?], &[])?;
return Ok({ let b1277x0 = P::Bool(truthy(&(m_get_s(&({ let b1278x0 = m_get_s(&v_b, "style", None)?; if !truthy(&b1278x0) { dict_from(vec![])? } else { b1278x0 } }), "underline", None)?))); if truthy(&b1277x0) { let b1277x1 = P::Bool(!(truthy(&(m_get_s(&v_b, "list", None)?)))); if truthy(&b1277x1) { let b1277x2 = P::Bool(!(truthy(&(m_get_s(&v_b, "links", None)?)))); if truthy(&b1277x2) { let b1277x3 = P::Bool(!(truthy(&(m_startswith(chk(&v_t)?, &k(9), false)?)))); if truthy(&b1277x3) { P::Bool(!(truthy(&(m_rx(glr(106), 1, &rd(&v_t)?)?)))) } else { b1277x3 } } else { b1277x2 } } else { b1277x1 } } else { b1277x0 } });
Ok(P::None)
}

pub fn f__secdot(mut v_t: P) -> R<P> {
let mut v_m = P::Unb;
let mut v_w = P::Unb;
let mut v_x__c241 = P::Unb;
let mut v_x__c242 = P::Unb;
if !(truthy(&(P::Bool(hconv(&(P::None), "rtfsecdot")?)))) {
return Ok(P::Bool(false));
}
v_m = m_rx(glr(303), 2, &v_t.clone())?;
if !(truthy(chk(&v_m)?)) {
return Ok(P::Bool(false));
}
v_w = { let mut __o: Vec<P> = Vec::new();
'l1279: {
{ let mut it1280 = mkiter(&meth(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?), "split", &[], &[])?)?; while let Some(x1281) = it1280.next() {
v_x__c241 = x1281;
if gt(&(P::Int(len(chk(&v_x__c241)?)?)), &(P::Int(3)))? {
__o.push(rd(&v_x__c241)?);
}
} }
}
list(__o) };
return Ok({ let b1282x0 = P::Bool(le(&(P::Int(len(&(meth(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?), "split", &[], &[])?))?)), &(P::Int(9)))?); if truthy(&b1282x0) { let b1282x1 = P::Bool(truthy(chk(&v_w)?)); if truthy(&b1282x1) { P::Bool(ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1283: {
{ let mut it1284 = mkiter(&rd(&v_w)?)?; while let Some(x1285) = it1284.next() {
v_x__c242 = x1285;
if truthy(&(meth(&(getitem(chk(&v_x__c242)?, &P::Int(0))?), "isupper", &[], &[])?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(mul(&(P::Float(f64::from_bits(0x3fe3333333333333))), &(P::Int(len(chk(&v_w)?)?)))?))?) } else { b1282x1 } } else { b1282x0 } });
Ok(P::None)
}

pub fn f__is_heading_text(mut v_text: P, mut v_maxlen: P, mut v_sent_ok: P) -> R<P> {
let mut v_t = P::Unb;
v_t = m_strip(&v_text, 3)?;
if (!(truthy(chk(&v_t)?)) || gt(&(P::Int(len(chk(&v_t)?)?)), &v_maxlen)? || contains(&(m_strip(chk(&v_t)?, 3)?), &(k(5)))?) {
return Ok(P::Bool(false));
}
if truthy(&(m_rx(glr(108), 1, &rd(&v_t)?)?)) {
return Ok(P::Bool(false));
}
if (gt(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(30)))? && (truthy(&(m_rx(glr(249), 1, &rd(&v_t)?)?)) || truthy(&(m_rx(glr(251), 1, &rd(&v_t)?)?))) && !(truthy(&v_sent_ok)) && !((eq(&(getitem(glr(265), &P::Int(0))?), &(k(118)))? && truthy(&(f__secdot(rd(&v_t)?)?))))) {
return Ok(P::Bool(false));
}
if truthy(&(m_rx(glr(109), 2, &rd(&v_t)?)?)) {
return Ok(P::Bool(false));
}
if (truthy(&(m_rx(glr(308), 0, &rd(&v_t)?)?)) && !(truthy(&(m_rx(glr(305), 0, &rd(&v_t)?)?)))) {
return Ok(P::Bool(false));
}
if truthy(&(m_rx(glr(309), 1, &rd(&v_t)?)?)) {
return Ok(P::Bool(false));
}
if !(truthy(&(m_rx(glr(110), 1, &rd(&v_t)?)?))) {
return Ok(P::Bool(false));
}
return Ok(P::Bool(true));
Ok(P::None)
}

pub fn f__auth_ok(mut v_t: P) -> R<P> {
v_t = m_strip(&(rx_sub(glr(29), &k(0), &{ let b1286x0 = v_t.clone(); if !truthy(&b1286x0) { k(1) } else { b1286x0 } }, None)?), 3)?;
return Ok({ let b1287x0 = P::Bool({ let c1288 = P::Int(0); let c1289 = P::Int(len(&v_t)?); if lt(&c1288, &c1289)? { let c1290 = P::Int(300); le(&c1289, &c1290)? } else { false } }); if truthy(&b1287x0) { P::Bool(!is_none(&(m_rx(glr(110), 1, &v_t.clone())?))) } else { b1287x0 } });
Ok(P::None)
}

pub fn f__outkv2_ok(mut v_t: P) -> R<P> {
let mut v_m = P::Unb;
v_t = m_strip(&v_t, 3)?;
v_m = m_rx(glr(111), 0, &v_t.clone())?;
if (!(truthy(chk(&v_m)?)) || gt(&(P::Int(len(&v_t)?)), &(P::Int(100)))? || lt(&(P::Int(len(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?)), &(P::Int(12)))? || lt(&(P::Int(len(&(meth(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?), "split", &[], &[])?))?)), &(P::Int(2)))?) {
return Ok(P::Bool(false));
}
return Ok(f__is_heading_text(meth(&(meth(&v_t, "replace", &[k(142), k(143), P::Int(1)], &[])?), "replace", &[k(144), k(143), P::Int(1)], &[])?, P::Int(100), P::Bool(true))?);
Ok(P::None)
}

pub fn f__next_is_table(mut v_seq: P, mut v_i: P) -> R<P> {
let mut v_j = P::Unb;
v_j = add(&v_i, &(P::Int(1)))?;
while (lt(chk(&v_j)?, &(P::Int(len(&v_seq)?)))? && eq(&(getitem_s(&(getitem(&v_seq, &rd(&v_j)?)?), "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(&(getitem(&v_seq, &rd(&v_j)?)?), "text", Some(k(1)))?), 3)?)))) {
v_j = iadd(&rd(&v_j)?, &P::Int(1))?;
}
return Ok({ let b1291x0 = P::Bool(lt(chk(&v_j)?, &(P::Int(len(&v_seq)?)))?); if truthy(&b1291x0) { P::Bool(contains(&(k(145)), &(getitem_s(&(getitem(&v_seq, &rd(&v_j)?)?), "t")?))?) } else { b1291x0 } });
Ok(P::None)
}

pub fn f__arrow_led(mut v_t: P) -> R<P> {
let mut v_c = P::Unb;
let mut v_unicodedata = P::Unb;
v_c = slice(&(m_strip(&v_t, 1)?), &P::None, &P::Int(1))?;
return Ok({ let b1292x0 = P::Bool(truthy(chk(&v_c)?)); if truthy(&b1292x0) { P::Bool(contains(&(uname_arrow(chk(&v_c)?)?), &(k(146)))?) } else { b1292x0 } });
Ok(P::None)
}

pub fn f__bhead_kv(mut v_rest: P, mut v_cfg: P) -> R<P> {
if !(truthy(&(m_rx(glr(316), 1, &v_rest.clone())?))) {
return Ok(P::Bool(false));
}
if (!(truthy(&(P::Bool(hconv(&v_cfg, "kvparen")?)))) || truthy(&(m_rx(glr(119), 0, &v_rest.clone())?))) {
return Ok(P::Bool(true));
}
if truthy(&(m_rx(glr(316), 1, &rx_sub(glr(312), &k(0), &v_rest.clone(), None)?)?)) {
return Ok(P::Bool(true));
}
return Ok(P::Bool(truthy(&(m_rx(glr(120), 1, &v_rest.clone())?))));
Ok(P::None)
}

pub fn f__label_colon(mut v_rest: P) -> R<P> {
let mut v_r = P::Unb;
v_r = m_strip(&(rx_sub(glr(124), &k(1), &v_rest.clone(), None)?), 3)?;
return Ok(P::Bool(truthy(&(m_rx(glr(125), 0, &rd(&v_r)?)?))));
Ok(P::None)
}

pub fn f__kv_nested(mut v_rest: P, mut v_cfg: P) -> R<P> {
return Ok(P::Bool((truthy(&(P::Bool(hconv(&v_cfg, "kvparen")?))) && truthy(&(m_rx(glr(316), 1, &v_rest.clone())?)) && !(truthy(&(f__bhead_kv(v_rest.clone(), v_cfg.clone())?))))));
Ok(P::None)
}

pub fn f__seq(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut __out: Vec<P> = Vec::new();
{ let mut it1293 = mkiter(&v_blocks.clone())?; while let Some(x1294) = it1293.next() {
v_b = x1294;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
__out.extend(items(&f__seq(getitem_s(chk(&v_b)?, "kids")?)?)?);
} else {
__out.push(rd(&v_b)?);
}
} }
return Ok(list(__out));
}

pub fn f__letter_spaced(mut v_t: P) -> R<P> {
let mut v_tk = P::Unb;
let mut v_x__c243 = P::Unb;
v_tk = meth(&v_t, "split", &[], &[])?;
return Ok({ let b1295x0 = P::Bool(ge(&(P::Int(len(chk(&v_tk)?)?)), &(P::Int(4)))?); if truthy(&b1295x0) { { let mut __r = true;
'l1296: {
{ let mut it1297 = mkiter(&rd(&v_tk)?)?; while let Some(x1298) = it1297.next() {
v_x__c243 = x1298;
if !((eq(&(P::Int(len(chk(&v_x__c243)?)?)), &(P::Int(1)))? && truthy(&(meth(chk(&v_x__c243)?, "isalpha", &[], &[])?)))) { __r = false; break 'l1296; }
} }
}
P::Bool(__r) } } else { b1295x0 } });
Ok(P::None)
}

pub fn f__opening_pair(mut v_out: P, mut v_a: P, mut v_b: P) -> R<P> {
let mut v_pa = P::Unb;
let mut v_pb = P::Unb;
let mut v_x__c244 = P::Unb;
if truthy(&({ let mut __r = false;
'l1299: {
{ let mut it1300 = mkiter(&slice(&v_out, &P::None, &P::Int(-1))?)?; while let Some(x1301) = it1300.next() {
v_x__c244 = x1301;
if (eq(&(getitem_s(chk(&v_x__c244)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_x__c244)?, "text", Some(k(1)))?), 3)?))) { __r = true; break 'l1299; }
} }
}
P::Bool(__r) })) {
return Ok(P::Bool(false));
}
let a1304 = tup(vec![{ let b1302x0 = m_get_s(&v_a, "pinfo", None)?; if !truthy(&b1302x0) { dict_from(vec![])? } else { b1302x0 } }, { let b1303x0 = m_get_s(&v_b, "pinfo", None)?; if !truthy(&b1303x0) { dict_from(vec![])? } else { b1303x0 } }]);
let u1305 = unpack(&a1304.clone(), 2)?;
v_pa = u1305[0].clone();
v_pb = u1305[1].clone();
return Ok({ let b1306x0 = P::Bool(le(&(P::Int(len(&(getitem_s(&v_b, "text")?))?)), &(P::Int(60)))?); if truthy(&b1306x0) { let b1306x1 = P::Bool(eq(&(m_get_s(chk(&v_pa)?, "align", None)?), &(m_get_s(chk(&v_pb)?, "align", None)?))?); if truthy(&b1306x1) { let b1306x2 = P::Bool(eq(&(m_get_s(chk(&v_pa)?, "style_name", None)?), &(m_get_s(chk(&v_pb)?, "style_name", None)?))?); if truthy(&b1306x2) { let b1306x3 = P::Bool(!((truthy(&(m_get_s(&v_a, "hinfo", None)?)) || truthy(&(m_get_s(&v_b, "hinfo", None)?))))); if truthy(&b1306x3) { P::Bool(!is_none(&(m_get_s(&v_a, "pinfo", None)?))) } else { b1306x3 } } else { b1306x2 } } else { b1306x1 } } else { b1306x0 } });
Ok(P::None)
}

pub fn f__lax_pair_ok(mut v_ta: P, mut v_tb: P) -> R<P> {
let mut v_a = P::Unb;
let mut v_b = P::Unb;
let mut v_c__c245 = P::Unb;
let mut v_ch = P::Unb;
let a1307 = tup(vec![m_strip(&v_ta, 3)?, m_strip(&v_tb, 3)?]);
let u1308 = unpack(&a1307.clone(), 2)?;
v_a = u1308[0].clone();
v_b = u1308[1].clone();
if (truthy(&(f_num_family(rd(&v_a)?)?)) || truthy(&(f_num_family(rd(&v_b)?)?)) || truthy(&(m_rx(glr(270), 0, &rd(&v_a)?)?)) || truthy(&(m_rx(glr(270), 0, &rd(&v_b)?)?)) || truthy(&(m_rx(glr(127), 0, &rd(&v_b)?)?))) {
return Ok(P::Bool(false));
}
if (truthy(&(m_rx(glr(128), 1, &rd(&v_a)?)?)) || truthy(&(m_rx(glr(128), 1, &rd(&v_b)?)?))) {
return Ok(P::Bool(false));
}
v_ch = rx_sub(glr(31), &k(1), &rd(&v_a)?, None)?;
return Ok({ let b1309x0 = P::Bool(!(truthy(chk(&v_ch)?))); if !truthy(&b1309x0) { P::Bool(lt(&(div(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1310: {
{ let mut it1311 = mkiter(&rd(&v_ch)?)?; while let Some(x1312) = it1311.next() {
v_c__c245 = x1312;
__o.push(meth(chk(&v_c__c245)?, "isdigit", &[], &[])?);
} }
}
__o }, None)?), &(P::Int(len(chk(&v_ch)?)?)))?), &(P::Float(f64::from_bits(0x3fd999999999999a))))?) } else { b1309x0 } });
Ok(P::None)
}

pub fn f__merge_title_lines(mut v_bl: P, mut v_body_sz: P, mut v_in_box: P) -> R<P> {
let mut v_a = P::Unb;
let mut v_b = P::Unb;
let mut v_lax = P::Unb;
let mut v_out = P::Unb;
let mut v_sa = P::Unb;
let mut v_sb = P::Unb;
let mut v_x__c246 = P::Unb;
v_out = list(vec![]);
{ let mut it1313 = mkiter(&v_bl.clone())?; while let Some(x1314) = it1313.next() {
v_b = x1314;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a1315 = f__merge_title_lines(getitem_s(chk(&v_b)?, "kids")?, v_body_sz.clone(), P::Bool(le(&(P::Int(len(&(getitem_s(chk(&v_b)?, "kids")?))?)), &(P::Int(4)))?))?;
{ let __vv = a1315.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
if (truthy(chk(&v_out)?) && eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && eq(&(getitem_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "t")?), &(k(6)))? && eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? && eq(&(m_get_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "role", Some(k(23)))?), &(k(23)))?) {
v_a = getitem(chk(&v_out)?, &P::Int(-1))?;
if (truthy(&(getitem(glr(319), &P::Int(0))?)) && truthy(&(f__letter_spaced(m_strip(&(getitem_s(chk(&v_a)?, "text")?), 3)?)?)) && truthy(&(f__letter_spaced(m_strip(&(getitem_s(chk(&v_b)?, "text")?), 3)?)?)) && !contains(&(m_strip(&(getitem_s(chk(&v_a)?, "text")?), 3)?), &(k(5)))? && !contains(&(m_strip(&(getitem_s(chk(&v_b)?, "text")?), 3)?), &(k(5)))?) {
let a1316 = P::Bool(true);
{ let __vv = a1316.clone(); setitem_s(chk(&v_a)?, "_cover", __vv)?; }
{ let __vv = a1316.clone(); setitem_s(chk(&v_b)?, "_cover", __vv)?; }
let _ = k(147);
let _ = getitem_s(chk(&v_a)?, "text")?;
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
let a1319 = tup(vec![{ let b1317x0 = m_get_s(chk(&v_a)?, "style", None)?; if !truthy(&b1317x0) { dict_from(vec![])? } else { b1317x0 } }, { let b1318x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b1318x0) { dict_from(vec![])? } else { b1318x0 } }]);
let u1320 = unpack(&a1319.clone(), 2)?;
v_sa = u1320[0].clone();
v_sb = u1320[1].clone();
if (eq(&(getitem(glr(265), &P::Int(0))?), &(k(19)))? && truthy(&(P::Bool(hconv(&(P::None), "title2p")?))) && !(truthy(&({ let mut __r = false;
'l1321: {
{ let mut it1322 = mkiter(&slice(chk(&v_out)?, &P::None, &P::Int(-1))?)?; while let Some(x1323) = it1322.next() {
v_x__c246 = x1323;
if (eq(&(getitem_s(chk(&v_x__c246)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_x__c246)?, "text", Some(k(1)))?), 3)?)) && ge(&(m_get_s(&({ let b1324x0 = m_get_s(chk(&v_x__c246)?, "style", None)?; if !truthy(&b1324x0) { dict_from(vec![])? } else { b1324x0 } }), "size", Some(P::Int(0)))?), &(sub(&(m_get_s(chk(&v_sa)?, "size", Some(P::Int(0)))?), &(P::Int(1)))?))?) { __r = true; break 'l1321; }
} }
}
P::Bool(__r) }))) && lt(&(P::Int(len(chk(&v_out)?)?)), &(P::Int(40)))? && ge(&(m_get_s(chk(&v_sa)?, "size", Some(P::Int(0)))?), &(mul(&(P::Float(f64::from_bits(0x3ff4cccccccccccd))), &v_body_sz)?))? && truthy(&(f_t2p_ok(getitem_s(chk(&v_a)?, "text")?, getitem_s(chk(&v_b)?, "text")?)?)) && is_none(&(m_get_s(chk(&v_a)?, "outline", None)?)) && is_none(&(m_get_s(chk(&v_b)?, "outline", None)?)) && is_none(&(m_get_s(chk(&v_a)?, "inh_outline", None)?)) && is_none(&(m_get_s(chk(&v_b)?, "inh_outline", None)?))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_lax = { let b1325x0 = getitem(glr(318), &P::Int(0))?; if truthy(&b1325x0) { let b1325x1 = { let b1326x0 = { let b1327x0 = v_in_box.clone(); if truthy(&b1327x0) { P::Bool(contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) } else { b1327x0 } }; if !truthy(&b1326x0) { { let b1328x0 = getitem(glr(317), &P::Int(0))?; if truthy(&b1328x0) { f__opening_pair(rd(&v_out)?, rd(&v_a)?, rd(&v_b)?)? } else { b1328x0 } } } else { b1326x0 } }; if truthy(&b1325x1) { let b1325x2 = P::Bool(ge(&(m_get_s(chk(&v_sa)?, "size", Some(P::Int(0)))?), &(add(&v_body_sz, &(P::Float(f64::from_bits(0x3ff8000000000000))))?))?); if truthy(&b1325x2) { f__lax_pair_ok(getitem_s(chk(&v_a)?, "text")?, getitem_s(chk(&v_b)?, "text")?)? } else { b1325x2 } } else { b1325x1 } } else { b1325x0 } };
if (ge(&(m_get_s(chk(&v_sa)?, "size", Some(P::Int(0)))?), &(mul(&(if truthy(chk(&v_lax)?) { P::Float(f64::from_bits(0x3ff199999999999a)) } else { P::Float(f64::from_bits(0x3ff4cccccccccccd)) }), &v_body_sz)?))? && lt(&(b_abs(&(sub(&(m_get_s(chk(&v_sa)?, "size", Some(P::Int(0)))?), &(m_get_s(chk(&v_sb)?, "size", Some(P::Int(0)))?))?))?), &(P::Float(f64::from_bits(0x3fd3333333333333))))? && eq(&(P::Bool(truthy(&(m_get_s(chk(&v_sa)?, "bold", None)?)))), &(P::Bool(truthy(&(m_get_s(chk(&v_sb)?, "bold", None)?)))))? && !(truthy(&(m_get_s(chk(&v_a)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && (!(truthy(&(m_rx(glr(249), 1, &meth(&(getitem_s(chk(&v_a)?, "text")?), "rstrip", &[k(148)], &[])?)?))) || (truthy(&v_in_box) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(P::Bool(hconv(&(P::None), "titlesent")?))) && ge(&(m_get_s(chk(&v_sa)?, "size", Some(P::Int(0)))?), &(mul(&(P::Float(f64::from_bits(0x3ff4cccccccccccd))), &v_body_sz)?))?)) && le(&(add(&(P::Int(len(&(getitem_s(chk(&v_a)?, "text")?))?)), &(P::Int(len(&(getitem_s(chk(&v_b)?, "text")?))?)))?), &(P::Int(100)))? && !(truthy(&(m_rx(glr(255), 0, &getitem_s(chk(&v_b)?, "text")?)?))) && !(truthy(&(m_rx(glr(305), 0, &getitem_s(chk(&v_b)?, "text")?)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "_nomerge", None)?))) && !((truthy(&(P::Bool(hconv(&(P::None), "hmergeenum")?))) && truthy(&(m_rx(glr(258), 0, &getitem_s(chk(&v_b)?, "text")?)?)))) && !((truthy(&(P::Bool(hconv(&(P::None), "hmergecirc")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(m_rx(glr(331), 0, &getitem_s(chk(&v_b)?, "text")?)?)))) && !((truthy(&(P::Bool(hconv(&(P::None), "hwpmast2")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(m_rx(glr(129), 0, &getitem_s(chk(&v_b)?, "text")?)?)))) && (truthy(&v_in_box) || (eq(&(m_get_s(&({ let b1329x0 = m_get_s(chk(&v_a)?, "pinfo", None)?; if !truthy(&b1329x0) { dict_from(vec![])? } else { b1329x0 } }), "align", None)?), &(k(79)))? && eq(&(m_get_s(&({ let b1330x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b1330x0) { dict_from(vec![])? } else { b1330x0 } }), "align", None)?), &(k(79)))?) || (truthy(&(getitem(glr(317), &P::Int(0))?)) && truthy(&(f__opening_pair(rd(&v_out)?, rd(&v_a)?, rd(&v_b)?)?))))) {
let a1331 = add(&(add(&(m_strip(&(getitem_s(chk(&v_a)?, "text")?), 2)?), &(k(0)))?), &(m_strip(&(getitem_s(chk(&v_b)?, "text")?), 1)?))?;
{ let __vv = a1331.clone(); setitem_s(chk(&v_a)?, "text", __vv)?; }
let a1332 = add(&(m_get_s(chk(&v_a)?, "merged_lines", Some(P::Int(1)))?), &(P::Int(1)))?;
{ let __vv = a1332.clone(); setitem_s(chk(&v_a)?, "merged_lines", __vv)?; }
let _ = k(149);
let _ = getitem_s(chk(&v_a)?, "text")?;
continue;
}
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__bullet_ranks(mut v_seq: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_i = P::Unb;
let c_info = Rc::new(RefCell::new(P::Unb));
let mut v_k__c247 = P::Unb;
let mut v_left = P::Unb;
let mut v_m = P::Unb;
let mut v_mk = P::Unb;
let mut v_order = P::Unb;
let mut v_r__c247 = P::Unb;
cset(&c_info, dict_from(vec![])?);
{ let mut it1333 = mkiter(&v_seq.clone())?; let mut cn1335: i64 = 0; while let Some(x1334) = it1333.next() {
v_i = P::Int(cn1335);
v_b = x1334;
cn1335 += 1;
if !eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? {
continue;
}
v_m = m_rx(glr(255), 0, &m_get_s(chk(&v_b)?, "text", Some(k(1)))?)?;
if truthy(chk(&v_m)?) {
v_mk = m_group1(chk(&v_m)?, Some(&P::Int(1)))?;
v_left = m_get_s(&({ let b1336x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b1336x0) { dict_from(vec![])? } else { b1336x0 } }), "left", Some(P::Int(0)))?;
if !contains(&(cget(&c_info)?), chk(&v_mk)?)? {
let a1337 = list(vec![rd(&v_left)?, rd(&v_i)?]);
{ let __vv = a1337.clone(); setitem(&(cget(&c_info)?), &rd(&v_mk)?, __vv)?; }
} else {
let a1338 = b_minmax(vec![getitem(&(getitem(&(cget(&c_info)?), &rd(&v_mk)?)?), &P::Int(0))?, rd(&v_left)?], None, None, false)?;
{ let __vv = a1338.clone(); setitem(&(getitem(&(cget(&c_info)?), &rd(&v_mk)?)?), &P::Int(0), __vv)?; }
}
}
} }
v_order = list(b_sorted(items(&(cget(&c_info)?))?, Some(&{ let c_info = c_info.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(tup(vec![getitem(&(getitem(&(cget(&c_info)?), &v_k.clone())?), &P::Int(0))?, getitem(&(getitem(&(cget(&c_info)?), &v_k.clone())?), &P::Int(1))?]))
})) }), false)?);
return Ok({ let mut __o: Vec<(P, P)> = Vec::new();
'l1339: {
{ let mut it1340 = mkiter(&rd(&v_order)?)?; let mut cn1342: i64 = 0; while let Some(x1341) = it1340.next() {
v_r__c247 = P::Int(cn1342);
v_k__c247 = x1341;
cn1342 += 1;
{ let __k = rd(&v_k__c247)?; let __v = rd(&v_r__c247)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? });
Ok(P::None)
}

pub fn f__count_norm(mut v_paras: P, mut v_key: P, mut v_cap: P) -> R<P> {
let mut v_cnt = P::Unb;
let mut v_f = P::Unb;
let mut v_flags = P::Unb;
let mut v_s = P::Unb;
let mut v_t = P::Unb;
let mut v_texts = P::Unb;
let mut v_v = P::Unb;
if ge(&v_cap, &(P::Int(1)))? {
v_texts = list(items(&(list(map_dictget(items(&v_paras)?, &k(67), Some(k(1)))?)))?);
v_flags = list(items(&(list(map_dictget(items(&v_paras)?, &k(150), None)?)))?);
v_s = gl(322);
if (!is_none(&(getitem(chk(&v_s)?, &P::Int(0))?)) && eq(&(getitem(chk(&v_s)?, &P::Int(0))?), chk(&v_texts)?)? && eq(&(getitem(chk(&v_s)?, &P::Int(1))?), chk(&v_flags)?)?) {
return Ok(b_minmax(vec![m_get(&(getitem(chk(&v_s)?, &P::Int(2))?), &v_key.clone(), Some(P::Int(0)))?, v_cap.clone()], None, None, false)?);
}
v_cnt = dict_from(vec![])?;
let mut brk1343 = false;
{ let mut it1344 = mkiter(&list(b_zip(vec![items(chk(&v_texts)?)?, items(chk(&v_flags)?)?])))?; while let Some(x1345) = it1344.next() {
let u1346 = unpack(&x1345, 2)?;
v_t = u1346[0].clone();
v_f = u1346[1].clone();
if truthy(chk(&v_f)?) {
continue;
}
if !is(&(bound(chk(&v_t)?, "__class__")), &(P::Type(Ty::Str))) {
brk1343 = true; break;
}
v_v = m_get(glr(321), &rd(&v_t)?, None)?;
if is_none(chk(&v_v)?) {
let a1347 = meth(&(rx_sub(glr(320), &k(1), &rd(&v_t)?, None)?), "lower", &[], &[])?;
v_v = a1347.clone();
{ let __vv = a1347.clone(); setitem(glr(321), &rd(&v_t)?, __vv)?; }
}
let a1348 = add(&(m_get(chk(&v_cnt)?, &rd(&v_v)?, Some(P::Int(0)))?), &(P::Int(1)))?;
{ let __vv = a1348.clone(); setitem(chk(&v_cnt)?, &rd(&v_v)?, __vv)?; }
} }
if !brk1343 {
let a1349 = tup(vec![rd(&v_texts)?, rd(&v_flags)?, rd(&v_cnt)?]);
let u1350 = unpack(&a1349.clone(), 3)?;
{ let __vv = u1350[0].clone(); setitem(chk(&v_s)?, &P::Int(0), __vv)?; }
{ let __vv = u1350[1].clone(); setitem(chk(&v_s)?, &P::Int(1), __vv)?; }
{ let __vv = u1350[2].clone(); setitem(chk(&v_s)?, &P::Int(2), __vv)?; }
return Ok(b_minmax(vec![m_get(chk(&v_cnt)?, &v_key.clone(), Some(P::Int(0)))?, v_cap.clone()], None, None, false)?);
}
}
return Ok(f__count_norm0(v_paras.clone(), v_key.clone(), v_cap.clone())?);
Ok(P::None)
}

pub fn f__count_norm0(mut v_paras: P, mut v_key: P, mut v_cap: P) -> R<P> {
let mut v_n = P::Unb;
let mut v_t = P::Unb;
let mut v_v = P::Unb;
let mut v_x = P::Unb;
v_n = P::Int(0);
{ let mut it1351 = mkiter(&v_paras.clone())?; while let Some(x1352) = it1351.next() {
v_x = x1352;
if truthy(&(m_get_s(chk(&v_x)?, "_tocnest", None)?)) {
continue;
}
v_t = m_get_s(chk(&v_x)?, "text", Some(k(1)))?;
v_v = m_get(glr(321), &rd(&v_t)?, None)?;
if is_none(chk(&v_v)?) {
let a1353 = meth(&(rx_sub(glr(320), &k(1), &rd(&v_t)?, None)?), "lower", &[], &[])?;
v_v = a1353.clone();
{ let __vv = a1353.clone(); setitem(glr(321), &rd(&v_t)?, __vv)?; }
}
if eq(chk(&v_v)?, &v_key)? {
v_n = iadd(&rd(&v_n)?, &P::Int(1))?;
if ge(chk(&v_n)?, &v_cap)? {
break;
}
}
} }
return Ok(rd(&v_n)?);
Ok(P::None)
}

pub fn f__att_divider(mut v_seq: P, mut v_i: P, mut v_one: P) -> R<P> {
let mut v_c__c248 = P::Unb;
let mut v_m = P::Unb;
let mut v_norm = P::Unb;
let mut v_nt = P::Unb;
let mut v_only_fig = P::Unb;
let mut v_pg = P::Unb;
let mut v_t1 = P::Unb;
let mut v_x = P::Unb;
v_m = m_rx(glr(131), 0, &v_one.clone())?;
if !(truthy(chk(&v_m)?)) {
return Ok(P::Bool(false));
}
v_pg = m_get_s(&(getitem(&v_seq, &v_i.clone())?), "page", None)?;
if is_none(chk(&v_pg)?) {
return Ok(P::Bool(false));
}
v_only_fig = P::Bool(true);
{ let mut it1354 = mkiter(&slice(&v_seq, &add(&v_i, &(P::Int(1)))?, &P::None)?)?; while let Some(x1355) = it1354.next() {
v_x = x1355;
if (eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x)?, "text", Some(k(1)))?), 3)?)))) {
continue;
}
if is_none(&(m_get_s(chk(&v_x)?, "page", None)?)) {
return Ok(P::Bool(false));
}
if eq(&(getitem_s(chk(&v_x)?, "page")?), chk(&v_pg)?)? {
if !eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(32)))? {
v_only_fig = P::Bool(false);
}
continue;
}
if lt(&(getitem_s(chk(&v_x)?, "page")?), chk(&v_pg)?)? {
return Ok(P::Bool(false));
}
if eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? {
v_nt = m_get_s(chk(&v_x)?, "text", Some(k(1)))?;
} else {
if (eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(21)))? && truthy(&(m_get_s(chk(&v_x)?, "rows", None)?))) {
v_nt = meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1356: {
{ let mut it1357 = mkiter(&getitem(&(getitem_s(chk(&v_x)?, "rows")?), &P::Int(0))?)?; while let Some(x1358) = it1357.next() {
v_c__c248 = x1358;
__o.push(f__cell_text(rd(&v_c__c248)?)?);
} }
}
list(__o) }], &[])?;
} else {
return Ok(P::Bool(false));
}
}
v_nt = m_strip(&(rx_sub(glr(57), &k(0), &rd(&v_nt)?, None)?), 3)?;
if is_none(&(m_rx(glr(305), 0, &rd(&v_nt)?)?)) {
return Ok(P::Bool(false));
}
v_norm = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_t = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(rx_sub(glr(132), &k(1), &v_t.clone(), None)?)
})) };
v_t1 = call(&rd(&v_norm)?, &[m_group1(chk(&v_m)?, Some(&P::Int(2)))?])?;
return Ok({ let b1359x0 = rd(&v_only_fig)?; if !truthy(&b1359x0) { { let b1360x0 = P::Bool(ge(&(P::Int(len(chk(&v_t1)?)?)), &(P::Int(6)))?); if truthy(&b1360x0) { P::Bool(contains(&(call(&rd(&v_norm)?, &[rd(&v_nt)?])?), chk(&v_t1)?)?) } else { b1360x0 } } } else { b1359x0 } });
} }
return Ok(P::Bool(false));
Ok(P::None)
}

pub fn f__att_listcont(mut v_seq: P, mut v_i: P, mut v_one: P) -> R<P> {
let mut v_m = P::Unb;
let mut v_m2 = P::Unb;
let mut v_m3 = P::Unb;
let mut v_t = P::Unb;
let mut v_want = P::Unb;
let mut v_x = P::Unb;
v_m = m_rx(glr(133), 0, &v_one.clone())?;
if (!(truthy(chk(&v_m)?)) || lt(&(b_int(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?), &(P::Int(2)))?) {
return Ok(P::Bool(false));
}
v_want = sub(&(b_int(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?), &(P::Int(1)))?;
{ let mut it1361 = mkiter(&list({ let mut v = items(&(slice(&v_seq, &P::None, &v_i.clone())?))?; v.reverse(); v }))?; while let Some(x1362) = it1361.next() {
v_x = x1362;
if (eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x)?, "text", Some(k(1)))?), 3)?)))) {
continue;
}
if !eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? {
return Ok(P::Bool(false));
}
v_t = m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(chk(&v_x)?, "text", Some(k(1)))?, None)?), 3)?;
v_m2 = m_rx(glr(134), 0, &rd(&v_t)?)?;
if truthy(chk(&v_m2)?) {
return Ok(P::Bool(eq(&(b_int(&(m_group1(chk(&v_m2)?, Some(&P::Int(2)))?))?), chk(&v_want)?)?));
}
v_m3 = m_rx(glr(133), 0, &rd(&v_t)?)?;
if (truthy(chk(&v_m3)?) && eq(&(b_int(&(m_group1(chk(&v_m3)?, Some(&P::Int(1)))?))?), chk(&v_want)?)? && ge(chk(&v_want)?, &(P::Int(2)))?) {
v_want = sub(&rd(&v_want)?, &P::Int(1))?;
continue;
}
return Ok(P::Bool(false));
} }
return Ok(P::Bool(false));
Ok(P::None)
}

pub fn f__toc_group(mut v_seq: P, mut v_i: P) -> R<P> {
let mut v_n = P::Unb;
let mut v_nxt = P::Unb;
let mut v_t = P::Unb;
let mut v_x = P::Unb;
let mut v_x__c249 = P::Unb;
v_nxt = { let mut __r: Option<P> = None;
'l1363: {
{ let mut it1364 = mkiter(&slice(&v_seq, &add(&v_i, &(P::Int(1)))?, &add(&v_i, &(P::Int(6)))?)?)?; while let Some(x1365) = it1364.next() {
v_x__c249 = x1365;
if (eq(&(getitem_s(chk(&v_x__c249)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_x__c249)?, "text", Some(k(1)))?), 3)?))) {
{ __r = Some(rd(&v_x__c249)?); break 'l1363; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (is_none(chk(&v_nxt)?) || !(truthy(&(m_rx(glr(324), 0, &m_strip(&(m_get_s(chk(&v_nxt)?, "text", Some(k(1)))?), 3)?)?)))) {
return Ok(P::Bool(false));
}
v_n = P::Int(0);
{ let mut it1366 = mkiter(&list({ let mut v = items(&(slice(&v_seq, &P::None, &v_i.clone())?))?; v.reverse(); v }))?; while let Some(x1367) = it1366.next() {
v_x = x1367;
if !eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? {
return Ok(P::Bool(false));
}
v_t = m_strip(&({ let b1368x0 = m_get_s(chk(&v_x)?, "text", None)?; if !truthy(&b1368x0) { k(1) } else { b1368x0 } }), 3)?;
if !(truthy(chk(&v_t)?)) {
continue;
}
if truthy(&(m_rx(glr(323), 0, &rd(&v_t)?)?)) {
return Ok(P::Bool(true));
}
v_n = iadd(&rd(&v_n)?, &P::Int(1))?;
if (gt(chk(&v_n)?, &(P::Int(40)))? || !((truthy(&(m_rx(glr(324), 0, &rd(&v_t)?)?)) || truthy(&(m_rx(glr(252), 0, &meth(chk(&v_t)?, "lstrip", &[k(151)], &[])?)?))))) {
return Ok(P::Bool(false));
}
} }
return Ok(P::Bool(false));
Ok(P::None)
}

pub fn f__sumbox_run(mut v_seq: P, mut v_i: P, mut v_mk: P, mut v_cands: P) -> R<P> {
let mut v_j = P::Unb;
let mut v_m = P::Unb;
let mut v_n = P::Unb;
let mut v_x = P::Unb;
let a1369 = tup(vec![sub(&v_i, &(P::Int(1)))?, P::Int(0)]);
let u1370 = unpack(&a1369.clone(), 2)?;
v_j = u1370[0].clone();
v_n = u1370[1].clone();
while ge(chk(&v_j)?, &(P::Int(0)))? {
v_x = getitem(&v_seq, &rd(&v_j)?)?;
if (eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x)?, "text", Some(k(1)))?), 3)?)))) {
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
continue;
}
v_m = if eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? { m_rx(glr(255), 0, &m_get_s(chk(&v_x)?, "text", Some(k(1)))?)? } else { P::None };
if (truthy(chk(&v_m)?) && eq(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?), &v_mk)?) {
v_n = iadd(&rd(&v_n)?, &P::Int(1))?;
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
continue;
}
break;
}
if (lt(chk(&v_n)?, &(P::Int(1)))? || lt(chk(&v_j)?, &(P::Int(0)))? || !(truthy(&v_cands))) {
return Ok(P::Bool(false));
}
return Ok({ let b1371x0 = P::Bool(is(&(getitem(&v_cands, &P::Int(-1))?), &(getitem(&v_seq, &rd(&v_j)?)?))); if truthy(&b1371x0) { P::Bool(contains(&(k(152)), &(getitem_s(&(getitem_s(&(getitem(&v_cands, &P::Int(-1))?), "hinfo")?), "src")?))?) } else { b1371x0 } });
Ok(P::None)
}

pub fn f__in_note_block(mut v_seq: P, mut v_i: P) -> R<P> {
let mut v_body = P::Unb;
let mut v_j = P::Unb;
let mut v_k = P::Unb;
let mut v_kind = P::Unb;
let mut v_lt = P::Unb;
let mut v_n = P::Unb;
let mut v_q = P::Unb;
let mut v_tops = P::Unb;
v_kind = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_m = P::Unb;
let mut v_t = P::Unb;
if !eq(&(getitem_s(&v_x, "t")?), &(k(6)))? {
return Ok(k(153));
}
v_t = m_strip(&({ let b1372x0 = m_get_s(&v_x, "text", None)?; if !truthy(&b1372x0) { k(1) } else { b1372x0 } }), 3)?;
if !(truthy(chk(&v_t)?)) {
return Ok(k(154));
}
if (truthy(&(m_get_s(&v_x, "hinfo", None)?)) || truthy(&(m_get_s(&v_x, "outline", None)?))) {
return Ok(k(153));
}
v_m = m_rx(glr(255), 0, &rd(&v_t)?)?;
if (truthy(chk(&v_m)?) && contains(glr(306), &(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?) {
return Ok(k(155));
}
if (truthy(chk(&v_m)?) && eq(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?), &(k(2)))?) {
return Ok(k(8));
}
if (truthy(chk(&v_m)?) && !(truthy(&(m_rx(glr(325), 0, &rd(&v_t)?)?)))) {
return Ok(k(153));
}
if (!(truthy(chk(&v_m)?)) && truthy(&(m_rx(glr(138), 0, &rd(&v_t)?)?))) {
return Ok(k(153));
}
return Ok(k(156));
Ok(P::None)
})) };
let a1373 = tup(vec![sub(&v_i, &(P::Int(1)))?, P::Int(0)]);
let u1374 = unpack(&a1373.clone(), 2)?;
v_j = u1374[0].clone();
v_n = u1374[1].clone();
let mut brk1375 = false;
while (ge(chk(&v_j)?, &(P::Int(0)))? && lt(chk(&v_n)?, &(P::Int(400)))?) {
v_k = call(&rd(&v_kind)?, &[getitem(&v_seq, &rd(&v_j)?)?])?;
if eq(chk(&v_k)?, &(k(154)))? {
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
continue;
}
v_n = iadd(&rd(&v_n)?, &P::Int(1))?;
if eq(chk(&v_k)?, &(k(8)))? {
brk1375 = true; break;
}
if eq(chk(&v_k)?, &(k(153)))? {
return Ok(P::Bool(false));
}
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
}
if !brk1375 {
return Ok(P::Bool(false));
}
if lt(chk(&v_j)?, &(P::Int(0)))? {
return Ok(P::Bool(false));
}
v_lt = m_strip(&({ let b1376x0 = m_get_s(&(getitem(&v_seq, &rd(&v_j)?)?), "text", None)?; if !truthy(&b1376x0) { k(1) } else { b1376x0 } }), 3)?;
v_body = rx_sub(glr(255), &k(1), &rd(&v_lt)?, Some(&P::Int(1)))?;
if (truthy(&(m_rx(glr(249), 1, &rd(&v_lt)?)?)) || gt(&(P::Int(len(chk(&v_body)?)?)), &(P::Int(30)))? || truthy(&(m_rx(glr(139), 1, &rd(&v_body)?)?))) {
return Ok(P::Bool(false));
}
let a1377 = tup(vec![P::Int(0), add(chk(&v_j)?, &(P::Int(1)))?]);
let u1378 = unpack(&a1377.clone(), 2)?;
v_tops = u1378[0].clone();
v_q = u1378[1].clone();
while (lt(chk(&v_q)?, &(P::Int(len(&v_seq)?)))? && lt(&(sub(chk(&v_q)?, chk(&v_j)?)?), &(P::Int(400)))?) {
v_k = call(&rd(&v_kind)?, &[getitem(&v_seq, &rd(&v_q)?)?])?;
if eq(chk(&v_k)?, &(k(155)))? {
v_tops = iadd(&rd(&v_tops)?, &P::Int(1))?;
} else {
if contains(&(k(157)), chk(&v_k)?)? {
break;
}
}
v_q = iadd(&rd(&v_q)?, &P::Int(1))?;
}
return Ok(P::Bool(ge(chk(&v_tops)?, &(P::Int(2)))?));
Ok(P::None)
}

pub fn f__lstparent_dec(mut v_seq: P, mut v_i: P, mut v_one: P, mut v_b: P) -> R<P> {
let mut v_kids = P::Unb;
let mut v_m = P::Unb;
let mut v_n = P::Unb;
let mut v_nt = P::Unb;
let mut v_nx = P::Unb;
let mut v_x = P::Unb;
v_m = m_rx(glr(140), 0, &v_one.clone())?;
if (!(truthy(chk(&v_m)?)) || truthy(&(m_get_s(&v_b, "outline", None)?)) || truthy(&(m_get_s(&v_b, "list", None)?)) || truthy(&(m_get_s(&v_b, "in_cell", None)?)) || truthy(&(m_get_s(&v_b, "inh_outline", None)?)) || truthy(&(m_get_s(&v_b, "title_style", None)?))) {
return Ok(P::Bool(false));
}
v_n = b_int(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?;
v_nx = f__next_content(v_seq.clone(), v_i.clone())?;
if (is_none(chk(&v_nx)?) || !eq(&(getitem_s(chk(&v_nx)?, "t")?), &(k(6)))? || truthy(&(m_get_s(chk(&v_nx)?, "outline", None)?))) {
return Ok(P::Bool(false));
}
v_nt = m_strip(&({ let b1379x0 = m_get_s(chk(&v_nx)?, "text", None)?; if !truthy(&b1379x0) { k(1) } else { b1379x0 } }), 3)?;
v_kids = { let b1380x0 = P::Bool(truthy(&(m_get_s(chk(&v_nx)?, "list", None)?))); if !truthy(&b1380x0) { let b1380x1 = P::Bool(!is_none(&(meth(&rx_cached(as_s(&modulo(&(k(158)), chk(&v_n)?)?)?, 0)?, "match", &vec![rd(&v_nt)?], &[])?))); if !truthy(&b1380x1) { { let b1381x0 = P::Bool(!is_none(&(m_rx(glr(255), 0, &{ let b1382x0 = m_get_s(chk(&v_nx)?, "text", None)?; if !truthy(&b1382x0) { k(1) } else { b1382x0 } })?))); if truthy(&b1381x0) { P::Bool(contains(&(k(159)), &(slice(&({ let b1383x0 = m_get_s(chk(&v_nx)?, "text", None)?; if !truthy(&b1383x0) { k(1) } else { b1383x0 } }), &P::None, &P::Int(1))?))?) } else { b1381x0 } } } else { b1380x1 } } else { b1380x0 } };
if !(truthy(chk(&v_kids)?)) {
return Ok(P::Bool(false));
}
{ let mut it1384 = mkiter(&slice(&v_seq, &add(&v_i, &(P::Int(1)))?, &P::None)?)?; while let Some(x1385) = it1384.next() {
v_x = x1385;
if (eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? && truthy(&(meth(&rx_cached(as_s(&modulo(&(k(160)), &(add(chk(&v_n)?, &(P::Int(1)))?))?)?, 0)?, "match", &vec![{ let b1386x0 = m_get_s(chk(&v_x)?, "text", None)?; if !truthy(&b1386x0) { k(1) } else { b1386x0 } }], &[])?))) {
if (!(truthy(&(m_get_s(chk(&v_x)?, "outline", None)?))) && !(truthy(&(m_get_s(&({ let b1387x0 = m_get_s(chk(&v_x)?, "style", None)?; if !truthy(&b1387x0) { dict_from(vec![])? } else { b1387x0 } }), "bold", None)?)))) {
return Ok(P::Bool(true));
}
break;
}
} }
{ let mut it1388 = mkiter(&slice(&v_seq, &P::None, &v_i.clone())?)?; while let Some(x1389) = it1388.next() {
v_x = x1389;
if (eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? && (truthy(&(m_get_s(chk(&v_x)?, "_lp", None)?)) || (truthy(&(P::Bool(b_isinstance(&(m_get_s(chk(&v_x)?, "list", None)?), &(P::Type(Ty::Dict)))?))) && truthy(&(m_get_s(&(getitem_s(chk(&v_x)?, "list")?), "ordered", None)?)) && eq(&(m_get_s(&(getitem_s(chk(&v_x)?, "list")?), "level", None)?), &(P::Int(0)))?))) {
return Ok(P::Bool(true));
}
} }
return Ok(P::Bool(false));
Ok(P::None)
}

pub fn f__typparent(mut v_bl: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_brk = P::Unb;
let mut v_ch = P::Unb;
let mut v_ch__c252 = P::Unb;
let mut v_chains = P::Unb;
let mut v_cur = P::Unb;
let mut v_decl = P::Unb;
let mut v_end = P::Unb;
let mut v_g = P::Unb;
let mut v_g__c251 = P::Unb;
let mut v_grp = P::Unb;
let mut v_i = P::Unb;
let mut v_it = P::Unb;
let mut v_items = P::Unb;
let mut v_j = P::Unb;
let mut v_k = P::Unb;
let mut v_kd = P::Unb;
let mut v_kids = P::Unb;
let mut v_kids__c252 = P::Unb;
let mut v_kinds = P::Unb;
let mut v_mn = P::Unb;
let mut v_n = P::Unb;
let mut v_num = P::Unb;
let mut v_pl = P::Unb;
let mut v_plan = P::Unb;
let mut v_sec_prev = P::Unb;
let mut v_ty = P::Unb;
let mut v_typed = P::Unb;
let mut v_x = P::Unb;
let mut v_x__c250 = P::Unb;
let mut v_x__c253 = P::Unb;
v_typed = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_kd = P::Unb;
let mut v_li = P::Unb;
let mut v_m = P::Unb;
let mut v_rx = P::Unb;
if (!eq(&(getitem_s(&v_b, "t")?), &(k(6)))? || !eq(&(m_get_s(&v_b, "role", Some(k(23)))?), &(k(23)))? || truthy(&(m_get_s(&v_b, "outline", None)?)) || truthy(&(m_get_s(&v_b, "in_cell", None)?)) || truthy(&(m_get_s(&v_b, "pre", None)?))) {
return Ok(P::None);
}
v_li = m_get_s(&v_b, "list", None)?;
if (truthy(chk(&v_li)?) && (truthy(&(m_get_s(chk(&v_li)?, "explicit", None)?)) || truthy(&(m_get_s(chk(&v_li)?, "note", None)?)) || !(truthy(&(m_get_s(chk(&v_li)?, "ordered", None)?))))) {
return Ok(P::None);
}
{ let mut it1390 = mkiter(&gl(326))?; while let Some(x1391) = it1390.next() {
let u1392 = unpack(&x1391, 2)?;
v_kd = u1392[0].clone();
v_rx = u1392[1].clone();
v_m = m_rx(chk(&v_rx)?, 0, &{ let b1393x0 = m_get_s(&v_b, "text", None)?; if !truthy(&b1393x0) { k(1) } else { b1393x0 } })?;
if truthy(chk(&v_m)?) {
return Ok(tup(vec![rd(&v_kd)?, b_int(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?]));
}
} }
return Ok(P::None);
Ok(P::None)
})) };
v_decl = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_li = P::Unb;
v_li = if eq(&(getitem_s(&v_b, "t")?), &(k(6)))? { m_get_s(&v_b, "list", None)? } else { P::None };
return Ok(P::Bool((truthy(chk(&v_li)?) && truthy(&(m_get_s(chk(&v_li)?, "explicit", None)?)) && !(truthy(&(m_get_s(chk(&v_li)?, "note", None)?))) && eq(&(m_get_s(&v_b, "role", Some(k(23)))?), &(k(23)))?)));
Ok(P::None)
})) };
v_n = P::Int(len(&v_bl)?);
v_items = list(vec![]);
{ let mut it1394 = mkiter(&v_bl.clone())?; let mut cn1396: i64 = 0; while let Some(x1395) = it1394.next() {
v_i = P::Int(cn1396);
v_b = x1395;
cn1396 += 1;
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&({ let b1397x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b1397x0) { k(1) } else { b1397x0 } }), 3)?)))) {
continue;
}
v_ty = call(&rd(&v_typed)?, &[rd(&v_b)?])?;
if truthy(chk(&v_ty)?) {
let _ = m_append(chk(&v_items)?, add(&(tup(vec![rd(&v_i)?])), chk(&v_ty)?)?)?;
}
} }
let a1398 = tup(vec![list(vec![]), list(vec![]), P::Int(-1)]);
let u1399 = unpack(&a1398.clone(), 3)?;
v_chains = u1399[0].clone();
v_cur = u1399[1].clone();
v_sec_prev = u1399[2].clone();
{ let mut it1400 = mkiter(&rd(&v_items)?)?; while let Some(x1401) = it1400.next() {
v_it = x1401;
let a1402 = rd(&v_it)?;
let u1403 = unpack(&a1402.clone(), 3)?;
v_i = u1403[0].clone();
v_kd = u1403[1].clone();
v_num = u1403[2].clone();
v_brk = if ge(chk(&v_sec_prev)?, &(P::Int(0)))? { { let mut __r = false;
'l1404: {
{ let mut it1405 = mkiter(&slice(&v_bl, &add(chk(&v_sec_prev)?, &(P::Int(1)))?, &rd(&v_i)?)?)?; while let Some(x1406) = it1405.next() {
v_x__c250 = x1406;
if (eq(&(getitem_s(chk(&v_x__c250)?, "t")?), &(k(6)))? && (truthy(&(m_get_s(chk(&v_x__c250)?, "outline", None)?)) || eq(&(m_get_s(chk(&v_x__c250)?, "role", None)?), &(k(161)))?)) { __r = true; break 'l1404; }
} }
}
P::Bool(__r) } } else { P::Bool(false) };
if (truthy(chk(&v_cur)?) && (truthy(chk(&v_brk)?) || !eq(chk(&v_kd)?, &(getitem(&(getitem(chk(&v_cur)?, &P::Int(-1))?), &P::Int(1))?))? || !eq(chk(&v_num)?, &(add(&(getitem(&(getitem(chk(&v_cur)?, &P::Int(-1))?), &P::Int(2))?), &(P::Int(1)))?))?)) {
let _ = m_append(chk(&v_chains)?, rd(&v_cur)?)?;
v_cur = list(vec![]);
}
let _ = m_append(chk(&v_cur)?, rd(&v_it)?)?;
v_sec_prev = rd(&v_i)?;
} }
if truthy(chk(&v_cur)?) {
let _ = m_append(chk(&v_chains)?, rd(&v_cur)?)?;
}
v_plan = list(vec![]);
{ let mut it1407 = mkiter(&rd(&v_chains)?)?; while let Some(x1408) = it1407.next() {
v_ch = x1408;
if lt(&(P::Int(len(chk(&v_ch)?)?)), &(P::Int(2)))? {
continue;
}
v_kids = dict_from(vec![])?;
{ let mut it1409 = mkiter(&rd(&v_ch)?)?; let mut cn1411: i64 = 0; while let Some(x1410) = it1409.next() {
v_k = P::Int(cn1411);
let u1412 = unpack(&x1410, 3)?;
v_i = u1412[0].clone();
v_kd = u1412[1].clone();
v_num = u1412[2].clone();
cn1411 += 1;
v_end = if lt(&(add(chk(&v_k)?, &(P::Int(1)))?), &(P::Int(len(chk(&v_ch)?)?)))? { getitem(&(getitem(chk(&v_ch)?, &add(chk(&v_k)?, &(P::Int(1)))?)?), &P::Int(0))? } else { rd(&v_n)? };
v_grp = list(vec![]);
{ let ra1415 = as_i(&add(chk(&v_i)?, &(P::Int(1)))?)?; let rb1416 = as_i(&rd(&v_end)?)?; let rc1417 = as_i(&P::Int(1))?; if rc1417 == 0 { return err("range step"); } let mut it1413 = ra1415 - rc1417;
loop { it1413 += rc1417; if (rc1417 > 0 && it1413 >= rb1416) || (rc1417 < 0 && it1413 <= rb1416) { break; }
v_j = P::Int(it1413);
v_b = getitem(&v_bl, &rd(&v_j)?)?;
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&({ let b1418x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b1418x0) { k(1) } else { b1418x0 } }), 3)?)))) {
continue;
}
if truthy(&(call(&rd(&v_decl)?, &[rd(&v_b)?])?)) {
let _ = m_append(chk(&v_grp)?, rd(&v_b)?)?;
} else {
break;
}
} }
v_pl = m_get_s(&({ let b1419x0 = m_get_s(&(getitem(&v_bl, &rd(&v_i)?)?), "pinfo", None)?; if !truthy(&b1419x0) { dict_from(vec![])? } else { b1419x0 } }), "left", Some(P::Int(0)))?;
if (truthy(chk(&v_grp)?) && truthy(&({ let mut __r = true;
'l1420: {
{ let mut it1421 = mkiter(&rd(&v_grp)?)?; while let Some(x1422) = it1421.next() {
v_g__c251 = x1422;
if !(gt(&(m_get_s(&({ let b1423x0 = m_get_s(chk(&v_g__c251)?, "pinfo", None)?; if !truthy(&b1423x0) { dict_from(vec![])? } else { b1423x0 } }), "left", Some(P::Int(0)))?), chk(&v_pl)?)?) { __r = false; break 'l1420; }
} }
}
P::Bool(__r) }))) {
let a1424 = rd(&v_grp)?;
{ let __vv = a1424.clone(); setitem(chk(&v_kids)?, &rd(&v_i)?, __vv)?; }
}
} }
let _ = m_append(chk(&v_plan)?, tup(vec![rd(&v_ch)?, rd(&v_kids)?]))?;
} }
v_kinds = { let mut __o: Vec<P> = Vec::new();
'l1425: {
{ let mut it1426 = mkiter(&rd(&v_plan)?)?; while let Some(x1427) = it1426.next() {
let u1428 = unpack(&x1427, 2)?;
v_ch__c252 = u1428[0].clone();
v_kids__c252 = u1428[1].clone();
if truthy(chk(&v_kids__c252)?) {
__o.push(getitem(&(getitem(chk(&v_ch__c252)?, &P::Int(0))?), &P::Int(1))?);
}
} }
}
set_from(__o)? };
{ let mut it1429 = mkiter(&rd(&v_plan)?)?; while let Some(x1430) = it1429.next() {
let u1431 = unpack(&x1430, 2)?;
v_ch = u1431[0].clone();
v_kids = u1431[1].clone();
if (!(truthy(chk(&v_kids)?)) && !((truthy(&(P::Bool(hconv(&(P::None), "typparent2")?))) && contains(chk(&v_kinds)?, &(getitem(&(getitem(chk(&v_ch)?, &P::Int(0))?), &P::Int(1))?))?))) {
continue;
}
{ let mut it1432 = mkiter(&rd(&v_ch)?)?; while let Some(x1433) = it1432.next() {
let u1434 = unpack(&x1433, 3)?;
v_i = u1434[0].clone();
v_kd = u1434[1].clone();
v_num = u1434[2].clone();
v_b = getitem(&v_bl, &rd(&v_i)?)?;
if !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) {
if eq(chk(&v_kd)?, &(k(162)))? {
let a1435 = rx_sub(glr(145), &k(163), &getitem_s(chk(&v_b)?, "text")?, Some(&P::Int(1)))?;
{ let __vv = a1435.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
}
let a1436 = dict_from(vec![(k(44), P::Int(0)), (k(45), P::Bool(true)), (k(46), modulo(&(k(164)), chk(&v_num)?)?)])?;
{ let __vv = a1436.clone(); setitem_s(chk(&v_b)?, "list", __vv)?; }
}
let _ = k(165);
let _ = slice(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = P::Int(len(&(m_get(chk(&v_kids)?, &rd(&v_i)?, Some(tup(vec![])))?))?);
v_g = m_get(chk(&v_kids)?, &rd(&v_i)?, None)?;
if truthy(chk(&v_g)?) {
v_mn = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l1437: {
{ let mut it1438 = mkiter(&rd(&v_g)?)?; while let Some(x1439) = it1438.next() {
v_x__c253 = x1439;
__o.push(m_get_s(&(getitem_s(chk(&v_x__c253)?, "list")?), "level", Some(P::Int(0)))?);
} }
}
__o }, None, None, false)?;
{ let mut it1440 = mkiter(&rd(&v_g)?)?; while let Some(x1441) = it1440.next() {
v_x = x1441;
let a1442 = b_minmax(vec![sub(&(add(&(add(&(m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "level", Some(P::Int(0)))?), &(P::Int(1)))?), &(m_get_s(&(getitem_s(chk(&v_x)?, "list")?), "level", Some(P::Int(0)))?))?), chk(&v_mn)?)?, P::Int(5)], None, None, false)?;
{ let __vv = a1442.clone(); setitem_s(&(getitem_s(chk(&v_x)?, "list")?), "level", __vv)?; }
} }
}
} }
} }
Ok(P::None)
}

pub fn f__next_content(mut v_seq: P, mut v_i: P) -> R<P> {
let mut v_x__c254 = P::Unb;
return Ok({ let mut __r: Option<P> = None;
'l1443: {
{ let mut it1444 = mkiter(&slice(&v_seq, &add(&v_i, &(P::Int(1)))?, &P::None)?)?; while let Some(x1445) = it1444.next() {
v_x__c254 = x1445;
if !((eq(&(getitem_s(chk(&v_x__c254)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x__c254)?, "text", Some(k(1)))?), 3)?))))) {
{ __r = Some(rd(&v_x__c254)?); break 'l1443; }
}
} }
}
match __r { Some(x) => x, None => P::None } });
Ok(P::None)
}

pub fn f__tbl_sizes_le(mut v_t: P, mut v_lim: P) -> R<P> {
let mut v_c__c255 = P::Unb;
let mut v_k__c255 = P::Unb;
let mut v_row__c255 = P::Unb;
let mut v_szs = P::Unb;
let mut v_x__c256 = P::Unb;
v_szs = { let mut __o: Vec<P> = Vec::new();
'l1446: {
{ let mut it1447 = mkiter(&m_get_s(&v_t, "rows", Some(list(vec![])))?)?; while let Some(x1448) = it1447.next() {
v_row__c255 = x1448;
{ let mut it1449 = mkiter(&rd(&v_row__c255)?)?; while let Some(x1450) = it1449.next() {
v_c__c255 = x1450;
{ let mut it1451 = mkiter(&m_get_s(chk(&v_c__c255)?, "kids", Some(list(vec![])))?)?; while let Some(x1452) = it1451.next() {
v_k__c255 = x1452;
if (eq(&(getitem_s(chk(&v_k__c255)?, "t")?), &(k(6)))? && truthy(&(m_strip(&({ let b1453x0 = m_get_s(chk(&v_k__c255)?, "text", None)?; if !truthy(&b1453x0) { k(1) } else { b1453x0 } }), 3)?))) {
__o.push(m_get_s(&({ let b1454x0 = m_get_s(chk(&v_k__c255)?, "style", None)?; if !truthy(&b1454x0) { dict_from(vec![])? } else { b1454x0 } }), "size", None)?);
}
} }
} }
} }
}
list(__o) };
return Ok({ let b1455x0 = P::Bool(truthy(chk(&v_szs)?)); if truthy(&b1455x0) { { let mut __r = true;
'l1456: {
{ let mut it1457 = mkiter(&rd(&v_szs)?)?; while let Some(x1458) = it1457.next() {
v_x__c256 = x1458;
if !((!is_none(chk(&v_x__c256)?) && le(chk(&v_x__c256)?, &v_lim)?)) { __r = false; break 'l1456; }
} }
}
P::Bool(__r) } } else { b1455x0 } });
Ok(P::None)
}

pub fn f__empty_after(mut v_seq: P, mut v_i: P) -> R<P> {
let mut v_c__c257 = P::Unb;
let mut v_c__c258 = P::Unb;
let mut v_cells = P::Unb;
let mut v_k__c259 = P::Unb;
let mut v_n2 = P::Unb;
let mut v_nx = P::Unb;
let mut v_row__c257 = P::Unb;
v_nx = f__next_content(v_seq.clone(), v_i.clone())?;
if is_none(chk(&v_nx)?) {
return Ok(P::Bool(true));
}
if !eq(&(getitem_s(chk(&v_nx)?, "t")?), &(k(21)))? {
return Ok(P::Bool(false));
}
v_cells = { let mut __o: Vec<P> = Vec::new();
'l1459: {
{ let mut it1460 = mkiter(&m_get_s(chk(&v_nx)?, "rows", Some(list(vec![])))?)?; while let Some(x1461) = it1460.next() {
v_row__c257 = x1461;
{ let mut it1462 = mkiter(&rd(&v_row__c257)?)?; while let Some(x1463) = it1462.next() {
v_c__c257 = x1463;
__o.push(rd(&v_c__c257)?);
} }
} }
}
list(__o) };
if (!(truthy(chk(&v_cells)?)) || truthy(&({ let mut __r = false;
'l1464: {
{ let mut it1465 = mkiter(&rd(&v_cells)?)?; while let Some(x1466) = it1465.next() {
v_c__c258 = x1466;
if (truthy(&(m_strip(&({ let b1467x0 = f__cell_text(rd(&v_c__c258)?)?; if !truthy(&b1467x0) { k(1) } else { b1467x0 } }), 3)?)) || truthy(&({ let mut __r = false;
'l1468: {
{ let mut it1469 = mkiter(&m_get_s(chk(&v_c__c258)?, "kids", Some(list(vec![])))?)?; while let Some(x1470) = it1469.next() {
v_k__c259 = x1470;
if !eq(&(getitem_s(chk(&v_k__c259)?, "t")?), &(k(6)))? { __r = true; break 'l1468; }
} }
}
P::Bool(__r) }))) { __r = true; break 'l1464; }
} }
}
P::Bool(__r) }))) {
return Ok(P::Bool(false));
}
v_n2 = f__next_content(v_seq.clone(), meth(&v_seq, "index", &[rd(&v_nx)?], &[])?)?;
return Ok({ let b1471x0 = P::Bool(is_none(chk(&v_n2)?)); if !truthy(&b1471x0) { let b1471x1 = P::Bool(eq(&(getitem_s(chk(&v_n2)?, "t")?), &(k(21)))?); if !truthy(&b1471x1) { { let b1472x0 = P::Bool(eq(&(getitem_s(chk(&v_n2)?, "t")?), &(k(6)))?); if truthy(&b1472x0) { P::Bool(truthy(&(m_get_s(&({ let b1473x0 = m_get_s(chk(&v_n2)?, "style", None)?; if !truthy(&b1473x0) { dict_from(vec![])? } else { b1473x0 } }), "bold", None)?))) } else { b1472x0 } } } else { b1471x1 } } else { b1471x0 } });
Ok(P::None)
}

pub fn f__angle_tag(mut v_seq: P, mut v_i: P, mut v_sz: P, mut v_body_sz: P) -> R<P> {
let mut v_nx = P::Unb;
let mut v_x__c260 = P::Unb;
if truthy(&({ let mut __r = false;
'l1474: {
{ let mut it1475 = mkiter(&slice(&v_seq, &P::None, &v_i.clone())?)?; while let Some(x1476) = it1475.next() {
v_x__c260 = x1476;
if !((eq(&(getitem_s(chk(&v_x__c260)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x__c260)?, "text", Some(k(1)))?), 3)?))))) { __r = true; break 'l1474; }
} }
}
P::Bool(__r) })) {
return Ok(P::Bool(false));
}
v_nx = f__next_content(v_seq.clone(), v_i.clone())?;
if (!(truthy(chk(&v_nx)?)) || !eq(&(getitem_s(chk(&v_nx)?, "t")?), &(k(6)))? || truthy(&(m_rx(glr(252), 0, &m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(chk(&v_nx)?, "text", Some(k(1)))?, None)?), 3)?)?))) {
return Ok(P::Bool(false));
}
return Ok(P::Bool(gt(&(m_get_s(&({ let b1477x0 = m_get_s(chk(&v_nx)?, "style", None)?; if !truthy(&b1477x0) { dict_from(vec![])? } else { b1477x0 } }), "size", Some(v_body_sz.clone()))?), &(mul(&v_sz, &(P::Float(f64::from_bits(0x3ff0cccccccccccd))))?))?));
Ok(P::None)
}

pub fn f__bold_run(mut v_seq: P, mut v_i: P, mut v_body_bold: P, mut v_body_sz: P) -> R<P> {
let c_seq = Rc::new(RefCell::new(v_seq.clone()));
let c_i = Rc::new(RefCell::new(v_i.clone()));
let c_body_bold = Rc::new(RefCell::new(v_body_bold.clone()));
let c_body_sz = Rc::new(RefCell::new(v_body_sz.clone()));
let mut v_bold = P::Unb;
let mut v_j = P::Unb;
let mut v_k = P::Unb;
let c_sz0 = Rc::new(RefCell::new(P::Unb));
cset(&c_sz0, m_get_s(&({ let b1478x0 = m_get_s(&(getitem(&(cget(&c_seq)?), &cget(&c_i)?)?), "style", None)?; if !truthy(&b1478x0) { dict_from(vec![])? } else { b1478x0 } }), "size", Some(cget(&c_body_sz)?))?);
v_bold = { let c_body_bold = c_body_bold.clone(); let c_body_sz = c_body_sz.clone(); let c_i = c_i.clone(); let c_seq = c_seq.clone(); let c_sz0 = c_sz0.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_st = P::Unb;
v_st = { let b1479x0 = m_get_s(&v_x, "style", None)?; if !truthy(&b1479x0) { dict_from(vec![])? } else { b1479x0 } };
if !((eq(&(getitem_s(&v_x, "t")?), &(k(6)))? && truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)) && !(truthy(&(cget(&c_body_bold)?))) && lt(&(b_abs(&(sub(&(m_get_s(chk(&v_st)?, "size", Some(cget(&c_body_sz)?))?), &(cget(&c_sz0)?))?))?), &(P::Float(f64::from_bits(0x3fd3333333333333))))?)) {
return Ok(P::Bool(false));
}
if (truthy(&(P::Bool(hconv(&(P::None), "brunlbl")?))) && gt(&(P::Int(len(&(m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(&v_x, "text", Some(k(1)))?, None)?), 3)?))?)), &(P::Int(80)))?) {
return Ok(P::Bool(false));
}
if (eq(&(getitem(glr(265), &P::Int(0))?), &(k(118)))? && truthy(&(P::Bool(hconv(&(P::None), "rtfboldalign")?))) && !eq(&(m_get_s(&({ let b1480x0 = m_get_s(&v_x, "pinfo", None)?; if !truthy(&b1480x0) { dict_from(vec![])? } else { b1480x0 } }), "align", None)?), &(m_get_s(&({ let b1481x0 = m_get_s(&(getitem(&(cget(&c_seq)?), &cget(&c_i)?)?), "pinfo", None)?; if !truthy(&b1481x0) { dict_from(vec![])? } else { b1481x0 } }), "align", None)?))?) {
return Ok(P::Bool(false));
}
if (eq(&(getitem(glr(265), &P::Int(0))?), &(k(118)))? && truthy(&(P::Bool(hconv(&(P::None), "rtfboldcolon")?))) && (truthy(&(m_startswith(&(m_strip(&(m_get_s(&v_x, "text", Some(k(1)))?), 2)?), &k(142), false)?)) && !(truthy(&(m_startswith(&(m_strip(&(m_get_s(&(getitem(&(cget(&c_seq)?), &cget(&c_i)?)?), "text", Some(k(1)))?), 2)?), &k(142), false)?))))) {
return Ok(P::Bool(false));
}
return Ok(P::Bool(true));
Ok(P::None)
})) };
let a1482 = tup(vec![cget(&c_i)?, cget(&c_i)?]);
let u1483 = unpack(&a1482.clone(), 2)?;
v_j = u1483[0].clone();
v_k = u1483[1].clone();
while (ge(&(sub(chk(&v_j)?, &(P::Int(1)))?), &(P::Int(0)))? && truthy(&(call(&rd(&v_bold)?, &[getitem(&(cget(&c_seq)?), &sub(chk(&v_j)?, &(P::Int(1)))?)?])?))) {
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
}
while (lt(&(add(chk(&v_k)?, &(P::Int(1)))?), &(P::Int(len(&(cget(&c_seq)?))?)))? && truthy(&(call(&rd(&v_bold)?, &[getitem(&(cget(&c_seq)?), &add(chk(&v_k)?, &(P::Int(1)))?)?])?))) {
v_k = iadd(&rd(&v_k)?, &P::Int(1))?;
}
return Ok(P::Bool(ge(&(add(&(sub(chk(&v_k)?, chk(&v_j)?)?), &(P::Int(1)))?), &(P::Int(3)))?));
Ok(P::None)
}

pub fn f__lbl_transp(mut v_x: P) -> R<P> {
let mut v_c__c261 = P::Unb;
let mut v_c__c262 = P::Unb;
let mut v_cells = P::Unb;
let mut v_k__c263 = P::Unb;
let mut v_row__c261 = P::Unb;
if eq(&(getitem_s(&v_x, "t")?), &(k(6)))? {
return Ok(P::Bool(!(truthy(&(m_strip(&(m_get_s(&v_x, "text", Some(k(1)))?), 3)?)))));
}
if eq(&(getitem_s(&v_x, "t")?), &(k(21)))? {
v_cells = { let mut __o: Vec<P> = Vec::new();
'l1484: {
{ let mut it1485 = mkiter(&m_get_s(&v_x, "rows", Some(list(vec![])))?)?; while let Some(x1486) = it1485.next() {
v_row__c261 = x1486;
{ let mut it1487 = mkiter(&rd(&v_row__c261)?)?; while let Some(x1488) = it1487.next() {
v_c__c261 = x1488;
__o.push(rd(&v_c__c261)?);
} }
} }
}
list(__o) };
return Ok({ let b1489x0 = P::Bool(truthy(chk(&v_cells)?)); if truthy(&b1489x0) { P::Bool(!(truthy(&({ let mut __r = false;
'l1490: {
{ let mut it1491 = mkiter(&rd(&v_cells)?)?; while let Some(x1492) = it1491.next() {
v_c__c262 = x1492;
if (truthy(&(m_strip(&({ let b1493x0 = f__cell_text(rd(&v_c__c262)?)?; if !truthy(&b1493x0) { k(1) } else { b1493x0 } }), 3)?)) || truthy(&({ let mut __r = false;
'l1494: {
{ let mut it1495 = mkiter(&m_get_s(chk(&v_c__c262)?, "kids", Some(list(vec![])))?)?; while let Some(x1496) = it1495.next() {
v_k__c263 = x1496;
if !eq(&(getitem_s(chk(&v_k__c263)?, "t")?), &(k(6)))? { __r = true; break 'l1494; }
} }
}
P::Bool(__r) }))) { __r = true; break 'l1490; }
} }
}
P::Bool(__r) })))) } else { b1489x0 } });
}
return Ok(P::Bool(false));
Ok(P::None)
}

pub fn f__lbl_run(mut v_seq: P, mut v_i: P, mut v_body_bold: P, mut v_body_sz: P) -> R<P> {
let c_seq = Rc::new(RefCell::new(v_seq.clone()));
let c_i = Rc::new(RefCell::new(v_i.clone()));
let c_body_bold = Rc::new(RefCell::new(v_body_bold.clone()));
let c_body_sz = Rc::new(RefCell::new(v_body_sz.clone()));
let mut v_e = P::Unb;
let mut v_j = P::Unb;
let mut v_lab = P::Unb;
let mut v_nxt = P::Unb;
let mut v_prev = P::Unb;
let c_sz0 = Rc::new(RefCell::new(P::Unb));
let mut v_x__c264 = P::Unb;
cset(&c_sz0, m_get_s(&({ let b1497x0 = m_get_s(&(getitem(&(cget(&c_seq)?), &cget(&c_i)?)?), "style", None)?; if !truthy(&b1497x0) { dict_from(vec![])? } else { b1497x0 } }), "size", Some(cget(&c_body_sz)?))?);
v_lab = { let c_body_bold = c_body_bold.clone(); let c_body_sz = c_body_sz.clone(); let c_i = c_i.clone(); let c_seq = c_seq.clone(); let c_sz0 = c_sz0.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_st = P::Unb;
v_st = { let b1498x0 = m_get_s(&v_x, "style", None)?; if !truthy(&b1498x0) { dict_from(vec![])? } else { b1498x0 } };
if (eq(&(getitem(glr(265), &P::Int(0))?), &(k(118)))? && truthy(&(P::Bool(hconv(&(P::None), "rtfboldcolon")?))) && eq(&(getitem_s(&v_x, "t")?), &(k(6)))? && (truthy(&(m_startswith(&(m_strip(&(m_get_s(&v_x, "text", Some(k(1)))?), 2)?), &k(142), false)?)) && !(truthy(&(m_startswith(&(m_strip(&(m_get_s(&(getitem(&(cget(&c_seq)?), &cget(&c_i)?)?), "text", Some(k(1)))?), 2)?), &k(142), false)?))))) {
return Ok(P::Bool(false));
}
return Ok({ let b1499x0 = P::Bool(eq(&(getitem_s(&v_x, "t")?), &(k(6)))?); if truthy(&b1499x0) { let b1499x1 = P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?))); if truthy(&b1499x1) { let b1499x2 = P::Bool(!(truthy(&(cget(&c_body_bold)?)))); if truthy(&b1499x2) { let b1499x3 = P::Bool(lt(&(b_abs(&(sub(&(m_get_s(chk(&v_st)?, "size", Some(cget(&c_body_sz)?))?), &(cget(&c_sz0)?))?))?), &(P::Float(f64::from_bits(0x3fd3333333333333))))?); if truthy(&b1499x3) { let b1499x4 = P::Bool(!(truthy(&(m_get_s(&v_x, "list", None)?)))); if truthy(&b1499x4) { let b1499x5 = P::Bool(!(truthy(&(m_get_s(&v_x, "in_cell", None)?)))); if truthy(&b1499x5) { let b1499x6 = P::Bool(!((truthy(&(m_get_s(&v_x, "outline", None)?)) || truthy(&(m_get_s(&v_x, "inh_outline", None)?)) || truthy(&(m_get_s(&v_x, "xf_outline", None)?))))); if truthy(&b1499x6) { P::Bool({ let c1500 = P::Int(0); let c1501 = P::Int(len(&(m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(&v_x, "text", Some(k(1)))?, None)?), 3)?))?); if lt(&c1500, &c1501)? { let c1502 = P::Int(80); le(&c1501, &c1502)? } else { false } }) } else { b1499x6 } } else { b1499x5 } } else { b1499x4 } } else { b1499x3 } } else { b1499x2 } } else { b1499x1 } } else { b1499x0 } });
Ok(P::None)
})) };
if !(truthy(&(call(&rd(&v_lab)?, &[getitem(&(cget(&c_seq)?), &cget(&c_i)?)?])?))) {
return Ok(P::None);
}
let a1503 = P::Int(0);
v_prev = a1503.clone();
v_nxt = a1503.clone();
v_j = sub(&(cget(&c_i)?), &(P::Int(1)))?;
while ge(chk(&v_j)?, &(P::Int(0)))? {
if truthy(&(call(&rd(&v_lab)?, &[getitem(&(cget(&c_seq)?), &rd(&v_j)?)?])?)) {
v_prev = iadd(&rd(&v_prev)?, &P::Int(1))?;
} else {
if !(truthy(&(f__lbl_transp(getitem(&(cget(&c_seq)?), &rd(&v_j)?)?)?))) {
break;
}
}
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
}
if !(truthy(&({ let mut __r = false;
'l1504: {
{ let mut it1505 = mkiter(&slice(&(cget(&c_seq)?), &P::None, &add(chk(&v_j)?, &(P::Int(1)))?)?)?; while let Some(x1506) = it1505.next() {
v_x__c264 = x1506;
if ((eq(&(getitem_s(chk(&v_x__c264)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_x__c264)?, "text", Some(k(1)))?), 3)?))) || (eq(&(getitem_s(chk(&v_x__c264)?, "t")?), &(k(21)))? && !(truthy(&(f__lbl_transp(rd(&v_x__c264)?)?))))) { __r = true; break 'l1504; }
} }
}
P::Bool(__r) }))) {
return Ok(P::None);
}
v_j = add(&(cget(&c_i)?), &(P::Int(1)))?;
while lt(chk(&v_j)?, &(P::Int(len(&(cget(&c_seq)?))?)))? {
if truthy(&(call(&rd(&v_lab)?, &[getitem(&(cget(&c_seq)?), &rd(&v_j)?)?])?)) {
v_nxt = iadd(&rd(&v_nxt)?, &P::Int(1))?;
} else {
if !(truthy(&(f__lbl_transp(getitem(&(cget(&c_seq)?), &rd(&v_j)?)?)?))) {
break;
}
}
v_j = iadd(&rd(&v_j)?, &P::Int(1))?;
}
if (lt(&(add(&(add(chk(&v_prev)?, chk(&v_nxt)?)?), &(P::Int(1)))?), &(P::Int(3)))? || gt(&(add(&(add(chk(&v_prev)?, chk(&v_nxt)?)?), &(P::Int(1)))?), &(P::Int(4)))?) {
return Ok(P::None);
}
v_e = if lt(chk(&v_j)?, &(P::Int(len(&(cget(&c_seq)?))?)))? { getitem(&(cget(&c_seq)?), &rd(&v_j)?)? } else { P::None };
if (is_none(chk(&v_e)?) || !((eq(&(getitem_s(chk(&v_e)?, "t")?), &(k(21)))? || truthy(&(m_rx(glr(146), 0, &{ let b1507x0 = m_get_s(chk(&v_e)?, "text", Some(k(1)))?; if !truthy(&b1507x0) { k(1) } else { b1507x0 } })?))))) {
return Ok(P::None);
}
return Ok(if eq(chk(&v_nxt)?, &(P::Int(0)))? { k(166) } else { k(167) });
Ok(P::None)
}

pub fn f__bold_run_numbered(mut v_seq: P, mut v_i: P, mut v_body_bold: P, mut v_body_sz: P) -> R<P> {
let c_body_bold = Rc::new(RefCell::new(v_body_bold.clone()));
let c_body_sz = Rc::new(RefCell::new(v_body_sz.clone()));
let mut v_bold = P::Unb;
let mut v_j = P::Unb;
let mut v_k = P::Unb;
let mut v_m__c267 = P::Unb;
let mut v_me = P::Unb;
let mut v_mem = P::Unb;
let mut v_ms = P::Unb;
let c_sz0 = Rc::new(RefCell::new(P::Unb));
let mut v_toks = P::Unb;
let mut v_x__c265 = P::Unb;
let mut v_x__c266 = P::Unb;
let mut v_x__c267 = P::Unb;
let mut v_x__c268 = P::Unb;
cset(&c_sz0, m_get_s(&({ let b1508x0 = m_get_s(&(getitem(&v_seq, &v_i.clone())?), "style", None)?; if !truthy(&b1508x0) { dict_from(vec![])? } else { b1508x0 } }), "size", Some(cget(&c_body_sz)?))?);
v_bold = { let c_body_bold = c_body_bold.clone(); let c_body_sz = c_body_sz.clone(); let c_sz0 = c_sz0.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_st = P::Unb;
v_st = { let b1509x0 = m_get_s(&v_x, "style", None)?; if !truthy(&b1509x0) { dict_from(vec![])? } else { b1509x0 } };
return Ok({ let b1510x0 = P::Bool(eq(&(getitem_s(&v_x, "t")?), &(k(6)))?); if truthy(&b1510x0) { let b1510x1 = P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?))); if truthy(&b1510x1) { let b1510x2 = P::Bool(!(truthy(&(cget(&c_body_bold)?)))); if truthy(&b1510x2) { P::Bool(lt(&(b_abs(&(sub(&(m_get_s(chk(&v_st)?, "size", Some(cget(&c_body_sz)?))?), &(cget(&c_sz0)?))?))?), &(P::Float(f64::from_bits(0x3fd3333333333333))))?) } else { b1510x2 } } else { b1510x1 } } else { b1510x0 } });
Ok(P::None)
})) };
let a1511 = tup(vec![v_i.clone(), v_i.clone()]);
let u1512 = unpack(&a1511.clone(), 2)?;
v_j = u1512[0].clone();
v_k = u1512[1].clone();
while (ge(&(sub(chk(&v_j)?, &(P::Int(1)))?), &(P::Int(0)))? && truthy(&(call(&rd(&v_bold)?, &[getitem(&v_seq, &sub(chk(&v_j)?, &(P::Int(1)))?)?])?))) {
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
}
while (lt(&(add(chk(&v_k)?, &(P::Int(1)))?), &(P::Int(len(&v_seq)?)))? && truthy(&(call(&rd(&v_bold)?, &[getitem(&v_seq, &add(chk(&v_k)?, &(P::Int(1)))?)?])?))) {
v_k = iadd(&rd(&v_k)?, &P::Int(1))?;
}
v_mem = { let mut __o: Vec<P> = Vec::new();
'l1513: {
{ let mut it1514 = mkiter(&slice(&v_seq, &rd(&v_j)?, &add(chk(&v_k)?, &(P::Int(1)))?)?)?; while let Some(x1515) = it1514.next() {
v_x__c265 = x1515;
if truthy(&(m_strip(&(m_get_s(chk(&v_x__c265)?, "text", Some(k(1)))?), 3)?)) {
__o.push(m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(chk(&v_x__c265)?, "text", Some(k(1)))?, None)?), 3)?);
}
} }
}
list(__o) };
v_ms = { let mut __o: Vec<P> = Vec::new();
'l1516: {
{ let mut it1517 = mkiter(&rd(&v_mem)?)?; while let Some(x1518) = it1517.next() {
v_x__c266 = x1518;
__o.push(m_rx(glr(327), 0, &rd(&v_x__c266)?)?);
} }
}
list(__o) };
v_toks = { let mut __o: Vec<P> = Vec::new();
'l1519: {
{ let mut it1520 = mkiter(&list(b_zip(vec![items(chk(&v_mem)?)?, items(chk(&v_ms)?)?])))?; while let Some(x1521) = it1520.next() {
let u1522 = unpack(&x1521, 2)?;
v_x__c267 = u1522[0].clone();
v_m__c267 = u1522[1].clone();
if truthy(chk(&v_m__c267)?) {
__o.push(m_group1(&(m_rx(glr(148), 0, &rd(&v_x__c267)?)?), Some(&P::Int(1)))?);
}
} }
}
list(__o) };
v_me = m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(&(getitem(&v_seq, &v_i.clone())?), "text", Some(k(1)))?, None)?), 3)?;
return Ok({ let b1523x0 = P::Bool(!is_none(&(m_rx(glr(327), 0, &rd(&v_me)?)?))); if truthy(&b1523x0) { let b1523x1 = P::Bool(!is_none(&(m_rx(glr(149), 1, &slice(chk(&v_me)?, &P::None, &P::Int(5))?)?))); if truthy(&b1523x1) { let b1523x2 = P::Bool(ge(&(P::Int(len(chk(&v_toks)?)?)), &(mul(&(P::Float(f64::from_bits(0x3fe3333333333333))), &(P::Int(len(chk(&v_mem)?)?)))?))?); if truthy(&b1523x2) { let b1523x3 = P::Bool(eq(&(P::Int(len(&(set_from(items(chk(&v_toks)?)?)?))?)), &(P::Int(len(chk(&v_toks)?)?)))?); if truthy(&b1523x3) { let b1523x4 = P::Bool(ge(&(P::Int(len(chk(&v_toks)?)?)), &(P::Int(3)))?); if truthy(&b1523x4) { { let mut __r = true;
'l1524: {
{ let mut it1525 = mkiter(&rd(&v_mem)?)?; while let Some(x1526) = it1525.next() {
v_x__c268 = x1526;
if !(le(&(P::Int(len(chk(&v_x__c268)?)?)), &(P::Int(120)))?) { __r = false; break 'l1524; }
} }
}
P::Bool(__r) } } else { b1523x4 } } else { b1523x3 } } else { b1523x2 } } else { b1523x1 } } else { b1523x0 } });
Ok(P::None)
}

pub fn f__letter_filter(mut v_cands: P, mut v_seq: P, mut v_cfg: P) -> R<P> {
let mut v_b__c269 = P::Unb;
let mut v_between = P::Unb;
let mut v_c = P::Unb;
let mut v_cc__c272 = P::Unb;
let mut v_closes = P::Unb;
let mut v_d0 = P::Unb;
let mut v_dears = P::Unb;
let mut v_drop = P::Unb;
let mut v_first = P::Unb;
let mut v_idx = P::Unb;
let mut v_n = P::Unb;
let mut v_n__c269 = P::Unb;
let mut v_n__c270 = P::Unb;
let mut v_n__c271 = P::Unb;
let mut v_n__c273 = P::Unb;
let mut v_pg = P::Unb;
let mut v_t = P::Unb;
let mut v_txt = P::Unb;
let mut v_x = P::Unb;
let mut v_x__c270 = P::Unb;
let mut v_x__c271 = P::Unb;
let mut v_x__c273 = P::Unb;
let mut v_x__c278 = P::Unb;
let mut v_y__c274 = P::Unb;
let mut v_y__c275 = P::Unb;
let mut v_y__c276 = P::Unb;
let mut v_y__c277 = P::Unb;
v_idx = { let mut __o: Vec<(P, P)> = Vec::new();
'l1527: {
{ let mut it1528 = mkiter(&v_seq.clone())?; let mut cn1530: i64 = 0; while let Some(x1529) = it1528.next() {
v_n__c269 = P::Int(cn1530);
v_b__c269 = x1529;
cn1530 += 1;
{ let __k = id_of(chk(&v_b__c269)?)?; let __v = rd(&v_n__c269)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? };
v_txt = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(if eq(&(getitem_s(&v_x, "t")?), &(k(6)))? { m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(&v_x, "text", Some(k(1)))?, None)?), 3)? } else { P::None })
})) };
v_closes = { let mut __o: Vec<P> = Vec::new();
'l1531: {
{ let mut it1532 = mkiter(&v_seq.clone())?; let mut cn1534: i64 = 0; while let Some(x1533) = it1532.next() {
v_n__c270 = P::Int(cn1534);
v_x__c270 = x1533;
cn1534 += 1;
if (eq(&(getitem_s(chk(&v_x__c270)?, "t")?), &(k(6)))? && (truthy(&(call(&rd(&v_txt)?, &[rd(&v_x__c270)?])?)) || false) && le(&(P::Int(len(&(call(&rd(&v_txt)?, &[rd(&v_x__c270)?])?))?)), &(P::Int(30)))? && truthy(&(m_rx(glr(328), 0, &call(&rd(&v_txt)?, &[rd(&v_x__c270)?])?)?))) {
__o.push(rd(&v_n__c270)?);
}
} }
}
list(__o) };
v_dears = { let mut __o: Vec<P> = Vec::new();
'l1535: {
{ let mut it1536 = mkiter(&v_seq.clone())?; let mut cn1538: i64 = 0; while let Some(x1537) = it1536.next() {
v_n__c271 = P::Int(cn1538);
v_x__c271 = x1537;
cn1538 += 1;
if (eq(&(getitem_s(chk(&v_x__c271)?, "t")?), &(k(6)))? && (truthy(&(call(&rd(&v_txt)?, &[rd(&v_x__c271)?])?)) || false) && le(&(P::Int(len(&(call(&rd(&v_txt)?, &[rd(&v_x__c271)?])?))?)), &(P::Int(80)))? && truthy(&(m_rx(glr(329), 0, &call(&rd(&v_txt)?, &[rd(&v_x__c271)?])?)?))) {
__o.push(rd(&v_n__c271)?);
}
} }
}
list(__o) };
if (!(truthy(chk(&v_closes)?)) || !(truthy(chk(&v_dears)?)) || gt(&(b_minmax(items(chk(&v_dears)?)?, None, None, false)?), &(getitem(chk(&v_closes)?, &P::Int(-1))?))?) {
return Ok(v_cands.clone());
}
v_drop = set_from(vec![])?;
if truthy(&(P::Bool(hconv(&v_cfg, "sigblock")?))) {
{ let mut it1539 = mkiter(&rd(&v_closes)?)?; while let Some(x1540) = it1539.next() {
v_c = x1540;
if lt(chk(&v_c)?, &(b_minmax(items(chk(&v_dears)?)?, None, None, false)?))? {
continue;
}
v_pg = m_get_s(&(getitem(&v_seq, &rd(&v_c)?)?), "page", None)?;
{ let ra1543 = as_i(&add(chk(&v_c)?, &(P::Int(1)))?)?; let rb1544 = as_i(&P::Int(len(&v_seq)?))?; let rc1545 = as_i(&P::Int(1))?; if rc1545 == 0 { return err("range step"); } let mut it1541 = ra1543 - rc1545;
loop { it1541 += rc1545; if (rc1545 > 0 && it1541 >= rb1544) || (rc1545 < 0 && it1541 <= rb1544) { break; }
v_n = P::Int(it1541);
v_x = getitem(&v_seq, &rd(&v_n)?)?;
if (!eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? || !eq(&(m_get_s(chk(&v_x)?, "page", None)?), chk(&v_pg)?)?) {
break;
}
v_t = call(&rd(&v_txt)?, &[rd(&v_x)?])?;
if !(truthy(chk(&v_t)?)) {
continue;
}
if gt(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(60)))? {
break;
}
if (contains(chk(&v_idx)?, &(id_of(chk(&v_x)?)?))? && truthy(&({ let mut __r = false;
'l1546: {
{ let mut it1547 = mkiter(&v_cands.clone())?; while let Some(x1548) = it1547.next() {
v_cc__c272 = x1548;
if is(chk(&v_x)?, chk(&v_cc__c272)?) { __r = true; break 'l1546; }
} }
}
P::Bool(__r) })) && contains(&(k(168)), &(m_get_s(&({ let b1549x0 = m_get_s(chk(&v_x)?, "hinfo", None)?; if !truthy(&b1549x0) { dict_from(vec![])? } else { b1549x0 } }), "src", None)?))?) {
let _ = meth(chk(&v_drop)?, "add", &[id_of(chk(&v_x)?)?], &[])?;
}
} }
} }
}
if truthy(&(P::Bool(hconv(&v_cfg, "addrbold")?))) {
v_d0 = b_minmax(items(chk(&v_dears)?)?, None, None, false)?;
v_first = { let mut __r: Option<P> = None;
'l1550: {
{ let mut it1551 = mkiter(&v_seq.clone())?; let mut cn1553: i64 = 0; while let Some(x1552) = it1551.next() {
v_n__c273 = P::Int(cn1553);
v_x__c273 = x1552;
cn1553 += 1;
if (eq(&(getitem_s(chk(&v_x__c273)?, "t")?), &(k(6)))? && (truthy(&(call(&rd(&v_txt)?, &[rd(&v_x__c273)?])?)) || false)) {
{ __r = Some(rd(&v_n__c273)?); break 'l1550; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
{ let mut it1554 = mkiter(&v_cands.clone())?; while let Some(x1555) = it1554.next() {
v_x = x1555;
v_n = m_get(chk(&v_idx)?, &id_of(chk(&v_x)?)?, None)?;
if (is_none(chk(&v_n)?) || eq(chk(&v_n)?, chk(&v_first)?)? || !eq(&(m_get_s(&({ let b1556x0 = m_get_s(chk(&v_x)?, "hinfo", None)?; if !truthy(&b1556x0) { dict_from(vec![])? } else { b1556x0 } }), "src", None)?), &(k(169)))? || truthy(&(m_get_s(chk(&v_x)?, "outline", None)?))) {
continue;
}
v_t = call(&rd(&v_txt)?, &[rd(&v_x)?])?;
if lt(chk(&v_n)?, chk(&v_d0)?)? {
v_between = { let mut __o: Vec<P> = Vec::new();
'l1557: {
{ let mut it1558 = mkiter(&slice(&v_seq, &add(chk(&v_n)?, &(P::Int(1)))?, &rd(&v_d0)?)?)?; while let Some(x1559) = it1558.next() {
v_y__c274 = x1559;
__o.push(call(&rd(&v_txt)?, &[rd(&v_y__c274)?])?);
} }
}
list(__o) };
if (truthy(&({ let mut __r = true;
'l1560: {
{ let mut it1561 = mkiter(&rd(&v_between)?)?; while let Some(x1562) = it1561.next() {
v_y__c275 = x1562;
if !((!is_none(chk(&v_y__c275)?) && le(&(P::Int(len(chk(&v_y__c275)?)?)), &(P::Int(60)))?)) { __r = false; break 'l1560; }
} }
}
P::Bool(__r) })) && le(&(P::Int(len(&({ let mut __o: Vec<P> = Vec::new();
'l1563: {
{ let mut it1564 = mkiter(&rd(&v_between)?)?; while let Some(x1565) = it1564.next() {
v_y__c276 = x1565;
if truthy(chk(&v_y__c276)?) {
__o.push(rd(&v_y__c276)?);
}
} }
}
list(__o) }))?)), &(P::Int(4)))? && le(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(60)))?) {
let _ = meth(chk(&v_drop)?, "add", &[id_of(chk(&v_x)?)?], &[])?;
}
} else {
if (lt(chk(&v_n)?, &(add(chk(&v_d0)?, &(P::Int(4)))?))? && truthy(&(m_rx(glr(330), 0, &rd(&v_t)?)?)) && truthy(&({ let mut __r = true;
'l1566: {
{ let mut it1567 = mkiter(&slice(&v_seq, &add(chk(&v_d0)?, &(P::Int(1)))?, &rd(&v_n)?)?)?; while let Some(x1568) = it1567.next() {
v_y__c277 = x1568;
if !(eq(&(getitem_s(chk(&v_y__c277)?, "t")?), &(k(6)))?) { __r = false; break 'l1566; }
} }
}
P::Bool(__r) }))) {
let _ = meth(chk(&v_drop)?, "add", &[id_of(chk(&v_x)?)?], &[])?;
}
}
} }
}
if truthy(chk(&v_drop)?) {
{ let mut it1569 = mkiter(&v_cands.clone())?; while let Some(x1570) = it1569.next() {
v_x = x1570;
if contains(chk(&v_drop)?, &(id_of(chk(&v_x)?)?))? {
let _ = if (gt(&(m_get(chk(&v_idx)?, &id_of(chk(&v_x)?)?, Some(P::Int(0)))?), &(b_minmax(items(chk(&v_dears)?)?, None, None, false)?))? && !is_none(&(m_get_s(&(getitem(&v_seq, &getitem(chk(&v_idx)?, &id_of(chk(&v_x)?)?)?)?), "page", None)?)) && gt(&(getitem(chk(&v_idx)?, &id_of(chk(&v_x)?)?)?), &(getitem(chk(&v_closes)?, &P::Int(0))?))?) { k(170) } else { k(171) };
let _ = slice(&(call(&rd(&v_txt)?, &[rd(&v_x)?])?), &P::None, &P::Int(60))?;
}
} }
v_cands = { let mut __o: Vec<P> = Vec::new();
'l1571: {
{ let mut it1572 = mkiter(&v_cands.clone())?; while let Some(x1573) = it1572.next() {
v_x__c278 = x1573;
if !contains(chk(&v_drop)?, &(id_of(chk(&v_x__c278)?)?))? {
__o.push(rd(&v_x__c278)?);
}
} }
}
list(__o) };
}
return Ok(v_cands.clone());
Ok(P::None)
}

pub fn f__sent_lead_bullet(mut v_t: P) -> R<P> {
let mut v_body = P::Unb;
let mut v_m = P::Unb;
v_m = m_rx(glr(255), 0, &v_t.clone())?;
if (!(truthy(chk(&v_m)?)) || !contains(&(k(172)), &(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?) {
return Ok(P::Bool(false));
}
v_body = m_strip(&(slice(&v_t, &meth(chk(&v_m)?, "end", &[], &[])?, &P::None)?), 3)?;
return Ok(P::Bool((truthy(&(m_rx(glr(156), 1, &rd(&v_body)?)?)) || truthy(&(m_rx(glr(333), 0, &rd(&v_body)?)?)))));
Ok(P::None)
}

pub fn f__blen(mut v_one: P, mut v_bm: P, mut v_cfg: P, mut v_bold: P, mut v_wide: P) -> R<P> {
let mut v_t = P::Unb;
v_t = slice(&v_one, &P::Int(len(&(m_group1(&v_bm, Some(&P::Int(0)))?))?), &P::None)?;
if (truthy(&(P::Bool(hconv(&v_cfg, "bparen")?))) && !(truthy(&v_bold)) && !(truthy(&v_wide)) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) {
v_t = if !(truthy(&(m_rx(glr(158), 0, &rd(&v_t)?)?))) { add(&(slice(chk(&v_t)?, &P::None, &P::Int(1))?), &(rx_sub(glr(159), &k(1), &slice(chk(&v_t)?, &P::Int(1), &P::None)?, None)?))? } else { rd(&v_t)? };
}
return Ok(P::Int(len(chk(&v_t)?)?));
Ok(P::None)
}

pub fn f__bhead_peers(mut v_seq: P, mut v_cands: P, mut v_cfg: P, mut v_branks: P, mut v_body_sz: P) -> R<P> {
let mut v_add = P::Unb;
let mut v_b = P::Unb;
let mut v_body = P::Unb;
let mut v_c = P::Unb;
let mut v_cnt = P::Unb;
let mut v_face = P::Unb;
let mut v_h = P::Unb;
let mut v_have = P::Unb;
let mut v_i = P::Unb;
let mut v_li = P::Unb;
let mut v_m = P::Unb;
let mut v_m2 = P::Unb;
let mut v_n__c279 = P::Unb;
let mut v_nxt = P::Unb;
let mut v_one = P::Unb;
let c_order = Rc::new(RefCell::new(P::Unb));
let mut v_x__c279 = P::Unb;
v_face = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_g = a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_s_ = P::Unb;
v_s_ = { let b1574x0 = m_get_s(&v_b, "style", None)?; if !truthy(&b1574x0) { dict_from(vec![])? } else { b1574x0 } };
return Ok(tup(vec![v_g.clone(), b_round(&(mul(&(m_get_s(chk(&v_s_)?, "size", Some(P::Int(0)))?), &(P::Int(2)))?), None)?, P::Bool(truthy(&(m_get_s(chk(&v_s_)?, "bold", None)?))), m_get_s(chk(&v_s_)?, "font", None)?]));
Ok(P::None)
})) };
v_cnt = counter(vec![])?;
v_have = set_from(vec![])?;
{ let mut it1575 = mkiter(&v_cands.clone())?; while let Some(x1576) = it1575.next() {
v_c = x1576;
let _ = meth(chk(&v_have)?, "add", &[id_of(chk(&v_c)?)?], &[])?;
v_h = { let b1577x0 = m_get_s(chk(&v_c)?, "hinfo", None)?; if !truthy(&b1577x0) { dict_from(vec![])? } else { b1577x0 } };
v_m = m_rx(glr(255), 0, &{ let b1578x0 = m_get_s(chk(&v_c)?, "text", Some(k(1)))?; if !truthy(&b1578x0) { k(1) } else { b1578x0 } })?;
if (eq(&(getitem_s(chk(&v_c)?, "t")?), &(k(6)))? && eq(&(m_get_s(chk(&v_h)?, "src", None)?), &(k(173)))? && !(truthy(&(m_get_s(chk(&v_h)?, "plain", None)?))) && truthy(chk(&v_m)?) && contains(glr(306), &(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?) {
{ let o1579 = rd(&v_cnt)?; let k1580 = call(&rd(&v_face)?, &[rd(&v_c)?, m_group1(chk(&v_m)?, Some(&P::Int(1)))?])?; let __cur = getitem(&o1579, &k1580)?; let __n = iadd(&__cur, &P::Int(1))?; setitem(&o1579, &k1580, __n)?; }
}
} }
v_add = list(vec![]);
{ let mut it1581 = mkiter(&v_seq.clone())?; let mut cn1583: i64 = 0; while let Some(x1582) = it1581.next() {
v_i = P::Int(cn1583);
v_b = x1582;
cn1583 += 1;
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? || contains(chk(&v_have)?, &(id_of(chk(&v_b)?)?))? || truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?)) || truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)) || !eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))?) {
continue;
}
v_li = m_get_s(chk(&v_b)?, "list", None)?;
if (truthy(chk(&v_li)?) && !((eq(&(m_get_s(chk(&v_li)?, "level", None)?), &(P::Int(0)))? && !(truthy(&(m_get_s(chk(&v_li)?, "ordered", None)?)))))) {
continue;
}
v_one = m_strip(&(rx_sub(glr(57), &k(0), &{ let b1584x0 = m_get_s(chk(&v_b)?, "text", Some(k(1)))?; if !truthy(&b1584x0) { k(1) } else { b1584x0 } }, None)?), 3)?;
v_m = m_rx(glr(255), 0, &rd(&v_one)?)?;
if (!(truthy(chk(&v_m)?)) || !contains(glr(306), &(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))? || lt(&(getitem(chk(&v_cnt)?, &call(&rd(&v_face)?, &[rd(&v_b)?, m_group1(chk(&v_m)?, Some(&P::Int(1)))?])?)?), &(P::Int(2)))?) {
continue;
}
v_body = slice(chk(&v_one)?, &P::Int(len(&(m_group1(chk(&v_m)?, Some(&P::Int(0)))?))?), &P::None)?;
if (gt(&(P::Int(len(chk(&v_body)?)?)), &(P::Int(24)))? || truthy(&(m_rx(glr(108), 1, &rd(&v_body)?)?)) || truthy(&(m_rx(glr(158), 0, &rd(&v_body)?)?)) || truthy(&(m_rx(glr(334), 1, &rd(&v_body)?)?)) || truthy(&(m_rx(glr(249), 1, &rd(&v_one)?)?)) || truthy(&(m_rx(glr(250), 1, &rd(&v_one)?)?)) || truthy(&(f__label_colon(rd(&v_body)?)?)) || truthy(&(f__bhead_kv(rd(&v_body)?, v_cfg.clone())?))) {
continue;
}
v_nxt = f__next_content(v_seq.clone(), rd(&v_i)?)?;
if is_none(chk(&v_nxt)?) {
continue;
}
if eq(&(getitem_s(chk(&v_nxt)?, "t")?), &(k(6)))? {
v_m2 = m_rx(glr(255), 0, &{ let b1585x0 = m_get_s(chk(&v_nxt)?, "text", Some(k(1)))?; if !truthy(&b1585x0) { k(1) } else { b1585x0 } })?;
if (truthy(chk(&v_m2)?) && eq(&(m_group1(chk(&v_m2)?, Some(&P::Int(1)))?), &(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?) {
continue;
}
}
let a1586 = rd(&v_one)?;
{ let __vv = a1586.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a1587 = dict_from(vec![(k(174), k(173)), (k(175), P::None), (k(176), P::Bool(false))])?;
{ let __vv = a1587.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(chk(&v_add)?, rd(&v_b)?)?;
let _ = k(177);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(60))?;
} }
if truthy(chk(&v_add)?) {
cset(&c_order, { let mut __o: Vec<(P, P)> = Vec::new();
'l1588: {
{ let mut it1589 = mkiter(&v_seq.clone())?; let mut cn1591: i64 = 0; while let Some(x1590) = it1589.next() {
v_n__c279 = P::Int(cn1591);
v_x__c279 = x1590;
cn1591 += 1;
{ let __k = id_of(chk(&v_x__c279)?)?; let __v = rd(&v_n__c279)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? });
let _ = meth(&v_cands, "extend", &[rd(&v_add)?], &[])?;
let _ = meth(&v_cands, "sort", &[], &[("key", { let c_order = c_order.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(m_get(&(cget(&c_order)?), &id_of(&v_c)?, Some(P::Int(0)))?)
})) })])?;
}
return Ok(v_cands.clone());
Ok(P::None)
}

pub fn f__bhead_style_ok(mut v_b: P, mut v_seq: P, mut v_i: P, mut v_branks: P) -> R<P> {
let mut v_a = P::Unb;
let mut v_c = P::Unb;
let mut v_l1 = P::Unb;
let mut v_l2 = P::Unb;
let mut v_m1 = P::Unb;
let mut v_m2 = P::Unb;
let mut v_nxt = P::Unb;
let mut v_r1 = P::Unb;
let mut v_r2 = P::Unb;
v_nxt = f__next_content(v_seq.clone(), v_i.clone())?;
if is_none(chk(&v_nxt)?) {
return Ok(P::Bool(false));
}
if contains(&(k(140)), &(getitem_s(chk(&v_nxt)?, "t")?))? {
return Ok(P::Bool(true));
}
if !eq(&(getitem_s(chk(&v_nxt)?, "t")?), &(k(6)))? {
return Ok(P::Bool(false));
}
let a1594 = tup(vec![{ let b1592x0 = m_get_s(&v_b, "style", None)?; if !truthy(&b1592x0) { dict_from(vec![])? } else { b1592x0 } }, { let b1593x0 = m_get_s(chk(&v_nxt)?, "style", None)?; if !truthy(&b1593x0) { dict_from(vec![])? } else { b1593x0 } }]);
let u1595 = unpack(&a1594.clone(), 2)?;
v_a = u1595[0].clone();
v_c = u1595[1].clone();
if (ge(&(m_get_s(chk(&v_a)?, "size", Some(P::Int(0)))?), &(add(&(m_get_s(chk(&v_c)?, "size", Some(P::Int(0)))?), &(P::Float(f64::from_bits(0x3fe0000000000000))))?))? || (truthy(&(m_get_s(chk(&v_a)?, "bold", None)?)) && !(truthy(&(m_get_s(chk(&v_c)?, "bold", None)?))))) {
return Ok(P::Bool(true));
}
if (truthy(&(m_get_s(chk(&v_a)?, "font", None)?)) && truthy(&(m_get_s(chk(&v_c)?, "font", None)?)) && !eq(&(getitem_s(chk(&v_a)?, "font")?), &(getitem_s(chk(&v_c)?, "font")?))? && ge(&(m_get_s(chk(&v_a)?, "size", Some(P::Int(0)))?), &(m_get_s(chk(&v_c)?, "size", Some(P::Int(0)))?))? && le(&(P::Int(len(&(rx_sub(glr(31), &k(1), &m_get_s(&v_b, "text", Some(k(1)))?, None)?))?)), &(P::Int(16)))?) {
return Ok(P::Bool(true));
}
let a1596 = tup(vec![m_rx(glr(255), 0, &m_get_s(&v_b, "text", Some(k(1)))?)?, m_rx(glr(255), 0, &m_get_s(chk(&v_nxt)?, "text", Some(k(1)))?)?]);
let u1597 = unpack(&a1596.clone(), 2)?;
v_m1 = u1597[0].clone();
v_m2 = u1597[1].clone();
if (truthy(&(P::Bool(hconv(&(P::None), "tlhead")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(chk(&v_m1)?) && !(truthy(chk(&v_m2)?)) && truthy(&(m_rx(glr(331), 0, &m_get_s(chk(&v_nxt)?, "text", Some(k(1)))?)?)) && !(truthy(&(m_rx(glr(332), 1, &slice(&({ let b1598x0 = m_get_s(&v_b, "text", None)?; if !truthy(&b1598x0) { k(1) } else { b1598x0 } }), &meth(chk(&v_m1)?, "end", &[], &[])?, &P::None)?)?)))) {
return Ok(P::Bool(true));
}
if (truthy(chk(&v_m1)?) && truthy(chk(&v_m2)?) && !eq(&(m_group1(chk(&v_m1)?, Some(&P::Int(1)))?), &(m_group1(chk(&v_m2)?, Some(&P::Int(1)))?))?) {
let a1601 = tup(vec![m_get(&({ let b1599x0 = v_branks.clone(); if !truthy(&b1599x0) { dict_from(vec![])? } else { b1599x0 } }), &m_group1(chk(&v_m1)?, Some(&P::Int(1)))?, Some(P::Int(0)))?, m_get(&({ let b1600x0 = v_branks.clone(); if !truthy(&b1600x0) { dict_from(vec![])? } else { b1600x0 } }), &m_group1(chk(&v_m2)?, Some(&P::Int(1)))?, Some(P::Int(0)))?]);
let u1602 = unpack(&a1601.clone(), 2)?;
v_r1 = u1602[0].clone();
v_r2 = u1602[1].clone();
let a1605 = tup(vec![m_get_s(&({ let b1603x0 = m_get_s(&v_b, "pinfo", None)?; if !truthy(&b1603x0) { dict_from(vec![])? } else { b1603x0 } }), "left", Some(P::Int(0)))?, m_get_s(&({ let b1604x0 = m_get_s(chk(&v_nxt)?, "pinfo", None)?; if !truthy(&b1604x0) { dict_from(vec![])? } else { b1604x0 } }), "left", Some(P::Int(0)))?]);
let u1606 = unpack(&a1605.clone(), 2)?;
v_l1 = u1606[0].clone();
v_l2 = u1606[1].clone();
return Ok({ let b1607x0 = P::Bool(gt(chk(&v_r2)?, chk(&v_r1)?)?); if !truthy(&b1607x0) { P::Bool(gt(chk(&v_l2)?, chk(&v_l1)?)?) } else { b1607x0 } });
}
return Ok(P::Bool(false));
Ok(P::None)
}

pub fn f__body_font(mut v_blocks: P, mut v_body_sz: P) -> R<P> {
let mut v__top = P::Unb;
let mut v_b = P::Unb;
let mut v_cnt = P::Unb;
let mut v_st = P::Unb;
v_cnt = counter(vec![])?;
{ let mut it1608 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x1609) = it1608.next() {
let u1610 = unpack(&x1609, 2)?;
v_b = u1610[0].clone();
v__top = u1610[1].clone();
v_st = { let b1611x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b1611x0) { dict_from(vec![])? } else { b1611x0 } };
if (eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? && truthy(&(m_get_s(chk(&v_st)?, "font", None)?)) && lt(&(b_abs(&(sub(&(m_get_s(chk(&v_st)?, "size", Some(v_body_sz.clone()))?), &v_body_sz)?))?), &(P::Float(f64::from_bits(0x3fd3333333333333))))?) {
{ let o1612 = rd(&v_cnt)?; let k1613 = getitem_s(chk(&v_st)?, "font")?; let __cur = getitem(&o1612, &k1613)?; let __n = iadd(&__cur, &P::Int(len(&(m_strip(&({ let b1614x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b1614x0) { k(1) } else { b1614x0 } }), 3)?))?))?; setitem(&o1612, &k1613, __n)?; }
}
} }
return Ok(if truthy(chk(&v_cnt)?) { getitem(&(getitem(&(meth(chk(&v_cnt)?, "most_common", &[P::Int(1)], &[])?), &P::Int(0))?), &P::Int(0))? } else { P::None });
Ok(P::None)
}

pub fn f__script_of(mut v_t: P) -> R<P> {
let mut v_ch__c280 = P::Unb;
let mut v_ch__c281 = P::Unb;
let mut v_lat = P::Unb;
let mut v_rtl = P::Unb;
v_rtl = b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1615: {
{ let mut it1616 = mkiter(&v_t.clone())?; while let Some(x1617) = it1616.next() {
v_ch__c280 = x1617;
if { let c1618 = k(178); let c1619 = rd(&v_ch__c280)?; if le(&c1618, &c1619)? { let c1620 = k(179); le(&c1619, &c1620)? } else { false } } {
__o.push(P::Int(1));
}
} }
}
__o }, None)?;
v_lat = b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1621: {
{ let mut it1622 = mkiter(&v_t.clone())?; while let Some(x1623) = it1622.next() {
v_ch__c281 = x1623;
if (truthy(&(meth(chk(&v_ch__c281)?, "isascii", &[], &[])?)) && truthy(&(meth(chk(&v_ch__c281)?, "isalpha", &[], &[])?))) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?;
if lt(&(add(chk(&v_rtl)?, chk(&v_lat)?)?), &(P::Int(4)))? {
return Ok(P::None);
}
return Ok(if gt(chk(&v_rtl)?, &(mul(&(P::Int(2)), chk(&v_lat)?)?))? { k(180) } else { if gt(chk(&v_lat)?, &(mul(&(P::Int(2)), chk(&v_rtl)?)?))? { k(181) } else { P::None } });
Ok(P::None)
}

pub fn f__script_flip(mut v_a: P, mut v_b: P) -> R<P> {
let mut v_x = P::Unb;
let mut v_y = P::Unb;
let a1624 = tup(vec![f__script_of(v_a.clone())?, f__script_of(v_b.clone())?]);
let u1625 = unpack(&a1624.clone(), 2)?;
v_x = u1625[0].clone();
v_y = u1625[1].clone();
return Ok(P::Bool((truthy(chk(&v_x)?) && truthy(chk(&v_y)?) && !eq(chk(&v_x)?, chk(&v_y)?)?)));
Ok(P::None)
}

pub fn f__fill_lum(mut v_shade: P) -> R<P> {
let mut v_i = P::Unb;
let mut v_m = P::Unb;
let mut v_v = P::Unb;
let mut v_x = P::Unb;
v_m = m_rx(glr(162), 2, &m_strip(&({ let b1626x0 = v_shade.clone(); if !truthy(&b1626x0) { k(1) } else { b1626x0 } }), 3)?)?;
if !(truthy(chk(&v_m)?)) {
return Ok(P::None);
}
v_v = list(vec![]);
{ let mut it1627 = mkiter(&k(182))?; while let Some(x1628) = it1627.next() {
v_i = x1628;
v_x = div(&(b_int16(&(slice(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?), &rd(&v_i)?, &add(chk(&v_i)?, &(P::Int(2)))?)?))?), &(P::Float(f64::from_bits(0x406fe00000000000))))?;
let _ = m_append(chk(&v_v)?, if le(chk(&v_x)?, &(P::Float(f64::from_bits(0x3fa4b5dcc63f1412))))? { div(chk(&v_x)?, &(P::Float(f64::from_bits(0x4029d70a3d70a3d7))))? } else { pow(&(div(&(add(chk(&v_x)?, &(P::Float(f64::from_bits(0x3fac28f5c28f5c29))))?), &(P::Float(f64::from_bits(0x3ff0e147ae147ae1))))?), &(P::Float(f64::from_bits(0x4003333333333333))))? })?;
} }
return Ok(add(&(add(&(mul(&(P::Float(f64::from_bits(0x3fcb367a0f9096bc))), &(getitem(chk(&v_v)?, &P::Int(0))?))?), &(mul(&(P::Float(f64::from_bits(0x3fe6e2eb1c432ca5))), &(getitem(chk(&v_v)?, &P::Int(1))?))?))?), &(mul(&(P::Float(f64::from_bits(0x3fb27bb2fec56d5d))), &(getitem(chk(&v_v)?, &P::Int(2))?))?))?);
Ok(P::None)
}

pub fn f__luma601(mut v_hexc: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_g = P::Unb;
let mut v_i__c282 = P::Unb;
let mut v_m = P::Unb;
let mut v_r = P::Unb;
v_m = m_rx(glr(162), 2, &m_strip(&({ let b1629x0 = v_hexc.clone(); if !truthy(&b1629x0) { k(1) } else { b1629x0 } }), 3)?)?;
if !(truthy(chk(&v_m)?)) {
return Ok(P::None);
}
let a1633 = { let mut __o: Vec<P> = Vec::new();
'l1630: {
{ let mut it1631 = mkiter(&k(182))?; while let Some(x1632) = it1631.next() {
v_i__c282 = x1632;
__o.push(b_int16(&(slice(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?), &rd(&v_i__c282)?, &add(chk(&v_i__c282)?, &(P::Int(2)))?)?))?);
} }
}
list(__o) };
let u1634 = unpack(&a1633.clone(), 3)?;
v_r = u1634[0].clone();
v_g = u1634[1].clone();
v_b = u1634[2].clone();
return Ok(div(&(add(&(add(&(mul(&(P::Float(f64::from_bits(0x3fd322d0e5604189))), chk(&v_r)?)?), &(mul(&(P::Float(f64::from_bits(0x3fe2c8b439581062))), chk(&v_g)?)?))?), &(mul(&(P::Float(f64::from_bits(0x3fbd2f1a9fbe76c9))), chk(&v_b)?)?))?), &(P::Float(f64::from_bits(0x406fe00000000000))))?);
Ok(P::None)
}

pub fn f__band_visible(mut v_cell: P, mut v_k: P) -> R<P> {
let mut v_tc = P::Unb;
let mut v_y = P::Unb;
v_y = f__luma601(m_get_s(&v_cell, "shade", None)?)?;
if is_none(chk(&v_y)?) {
return Ok(P::Bool(true));
}
if lt(chk(&v_y)?, &(P::Float(f64::from_bits(0x3feb851eb851eb85))))? {
return Ok(P::Bool(true));
}
v_tc = f__luma601(m_get_s(&({ let b1635x0 = m_get_s(&v_k, "style", None)?; if !truthy(&b1635x0) { dict_from(vec![])? } else { b1635x0 } }), "color", None)?)?;
return Ok({ let b1636x0 = P::Bool(!is_none(chk(&v_tc)?)); if truthy(&b1636x0) { let b1636x1 = P::Bool(gt(chk(&v_tc)?, &(P::Float(f64::from_bits(0x3feccccccccccccd))))?); if truthy(&b1636x1) { P::Bool(lt(chk(&v_y)?, &(P::Float(f64::from_bits(0x3fef0a3d70a3d70a))))?) } else { b1636x1 } } else { b1636x0 } });
Ok(P::None)
}

pub fn f__banner_bold(mut v_cell: P, mut v_k: P) -> R<P> {
let mut v_lum = P::Unb;
if truthy(&(m_get_s(&({ let b1637x0 = m_get_s(&v_k, "style", None)?; if !truthy(&b1637x0) { dict_from(vec![])? } else { b1637x0 } }), "bold", None)?)) {
return Ok(P::Bool(true));
}
if truthy(&(P::Bool(hconv(&(P::None), "tabdark")?))) {
v_lum = f__fill_lum(m_get_s(&v_cell, "shade", None)?)?;
return Ok({ let b1638x0 = P::Bool(!is_none(chk(&v_lum)?)); if truthy(&b1638x0) { P::Bool(lt(chk(&v_lum)?, &(P::Float(f64::from_bits(0x3fd0000000000000))))?) } else { b1638x0 } });
}
return Ok(P::Bool(false));
Ok(P::None)
}

pub fn f__bold_band(mut v_rows: P, mut v_ri: P, mut v_cell: P, mut v_k: P, mut v_nc: P) -> R<P> {
let mut v_c = P::Unb;
let mut v_c__c283 = P::Unb;
let mut v_c__c284 = P::Unb;
let mut v_cnt = P::Unb;
let mut v_kk = P::Unb;
let mut v_mode = P::Unb;
let mut v_mx = P::Unb;
let mut v_r2 = P::Unb;
let mut v_r__c283 = P::Unb;
let mut v_r__c284 = P::Unb;
let mut v_st = P::Unb;
let mut v_sz = P::Unb;
let mut v_t = P::Unb;
let mut v_z = P::Unb;
if (!contains(&(k(120)), &(getitem(glr(265), &P::Int(0))?))? || !({ let c1639 = P::Int(0); let c1640 = v_ri.clone(); if lt(&c1639, &c1640)? { let c1641 = sub(&(P::Int(len(&v_rows)?)), &(P::Int(1)))?; lt(&c1640, &c1641)? } else { false } }) || truthy(&(m_get_s(&v_k, "list", None)?))) {
return Ok(P::Bool(false));
}
v_st = { let b1642x0 = m_get_s(&v_k, "style", None)?; if !truthy(&b1642x0) { dict_from(vec![])? } else { b1642x0 } };
v_t = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(&v_k, "text", Some(k(1)))?, None)?), 3)?;
v_sz = m_get_s(chk(&v_st)?, "size", None)?;
if (!(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?))) || !(truthy(chk(&v_sz)?)) || !({ let c1643 = P::Int(2); let c1644 = P::Int(len(chk(&v_t)?)?); if le(&c1643, &c1644)? { let c1645 = P::Int(80); le(&c1644, &c1645)? } else { false } }) || truthy(&(m_rx(glr(249), 1, &rd(&v_t)?)?)) || truthy(&(m_startswith(chk(&v_t)?, &k(9), false)?)) || truthy(&(m_rx(glr(163), 2, &rd(&v_t)?)?))) {
return Ok(P::Bool(false));
}
if (!(truthy(&({ let mut __r = false;
'l1646: {
{ let mut it1647 = mkiter(&slice(&v_rows, &P::None, &v_ri.clone())?)?; while let Some(x1648) = it1647.next() {
v_r__c283 = x1648;
{ let mut it1649 = mkiter(&rd(&v_r__c283)?)?; while let Some(x1650) = it1649.next() {
v_c__c283 = x1650;
if truthy(&(f__has_content(rd(&v_c__c283)?)?)) { __r = true; break 'l1646; }
} }
} }
}
P::Bool(__r) }))) || !(truthy(&({ let mut __r = false;
'l1651: {
{ let mut it1652 = mkiter(&slice(&v_rows, &add(&v_ri, &(P::Int(1)))?, &P::None)?)?; while let Some(x1653) = it1652.next() {
v_r__c284 = x1653;
{ let mut it1654 = mkiter(&rd(&v_r__c284)?)?; while let Some(x1655) = it1654.next() {
v_c__c284 = x1655;
if truthy(&(f__has_content(rd(&v_c__c284)?)?)) { __r = true; break 'l1651; }
} }
} }
}
P::Bool(__r) })))) {
return Ok(P::Bool(false));
}
v_cnt = counter(vec![])?;
v_mx = P::Float(f64::from_bits(0x0));
{ let mut it1656 = mkiter(&v_rows.clone())?; while let Some(x1657) = it1656.next() {
v_r2 = x1657;
{ let mut it1658 = mkiter(&rd(&v_r2)?)?; while let Some(x1659) = it1658.next() {
v_c = x1659;
if is(chk(&v_c)?, &v_cell) {
continue;
}
{ let mut it1660 = mkiter(&m_get_s(chk(&v_c)?, "kids", Some(list(vec![])))?)?; while let Some(x1661) = it1660.next() {
v_kk = x1661;
if (eq(&(getitem_s(chk(&v_kk)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_kk)?, "text", Some(k(1)))?), 3)?))) {
v_z = m_get_s(&({ let b1662x0 = m_get_s(chk(&v_kk)?, "style", None)?; if !truthy(&b1662x0) { dict_from(vec![])? } else { b1662x0 } }), "size", None)?;
if truthy(chk(&v_z)?) {
{ let o1663 = rd(&v_cnt)?; let k1664 = div(&(b_round(&(mul(chk(&v_z)?, &(P::Int(2)))?), None)?), &(P::Int(2)))?; let __cur = getitem(&o1663, &k1664)?; let __n = iadd(&__cur, &P::Int(len(&(m_strip(&(getitem_s(chk(&v_kk)?, "text")?), 3)?))?))?; setitem(&o1663, &k1664, __n)?; }
v_mx = b_minmax(vec![rd(&v_mx)?, rd(&v_z)?], None, None, true)?;
}
}
} }
} }
} }
if !(truthy(chk(&v_cnt)?)) {
return Ok(P::Bool(false));
}
v_mode = getitem(&(getitem(&(meth(chk(&v_cnt)?, "most_common", &[P::Int(1)], &[])?), &P::Int(0))?), &P::Int(0))?;
return Ok({ let b1665x0 = P::Bool(ge(chk(&v_sz)?, &(mul(chk(&v_mode)?, &(P::Float(f64::from_bits(0x3ff199999999999a))))?))?); if truthy(&b1665x0) { let b1665x1 = P::Bool(ge(chk(&v_sz)?, &(add(chk(&v_mode)?, &(P::Float(f64::from_bits(0x3ff0000000000000))))?))?); if truthy(&b1665x1) { P::Bool(ge(chk(&v_sz)?, &(sub(chk(&v_mx)?, &(P::Float(f64::from_bits(0x3f847ae147ae147b))))?))?) } else { b1665x1 } } else { b1665x0 } });
Ok(P::None)
}

pub fn f__shade_banner(mut v_rows: P, mut v_ri: P, mut v_cell: P, mut v_k: P, mut v_nc: P) -> R<P> {
let mut v_c__c286 = P::Unb;
let mut v_c__c287 = P::Unb;
let mut v_f = P::Unb;
let mut v_ks2 = P::Unb;
let mut v_nban = P::Unb;
let mut v_nfull = P::Unb;
let mut v_r = P::Unb;
let mut v_r__c285 = P::Unb;
let mut v_rest = P::Unb;
let mut v_x__c288 = P::Unb;
if (!eq(&v_ri, &(P::Int(0)))? || !((contains(&(k(183)), &(getitem(glr(265), &P::Int(0))?))? || (eq(&(getitem(glr(265), &P::Int(0))?), &(k(118)))? && truthy(&(P::Bool(hconv(&(P::None), "rtfshade")?)))))) || !(truthy(&(m_get_s(&v_cell, "shade", None)?))) || lt(&(P::Int(len(&v_rows)?)), &(P::Int(2)))?) {
return Ok(P::Bool(false));
}
if (truthy(&(P::Bool(hconv(&(P::None), "bandlum")?))) && !(truthy(&(f__band_visible(v_cell.clone(), v_k.clone())?)))) {
return Ok(P::Bool(false));
}
if (!(truthy(&(f__banner_bold(v_cell.clone(), v_k.clone())?))) || truthy(&(m_get_s(&v_k, "list", None)?))) {
return Ok(P::Bool(false));
}
v_rest = slice(&v_rows, &P::Int(1), &P::None)?;
v_nfull = { let mut __o: Vec<P> = Vec::new();
'l1666: {
{ let mut it1667 = mkiter(&rd(&v_rest)?)?; while let Some(x1668) = it1667.next() {
v_r__c285 = x1668;
__o.push(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1669: {
{ let mut it1670 = mkiter(&rd(&v_r__c285)?)?; while let Some(x1671) = it1670.next() {
v_c__c286 = x1671;
if truthy(&(f__has_content(rd(&v_c__c286)?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?);
} }
}
list(__o) };
if !((ge(&(P::Int(len(chk(&v_rest)?)?)), &(P::Int(2)))? || (eq(&(P::Int(len(chk(&v_rest)?)?)), &(P::Int(1)))? && ge(&(getitem(chk(&v_nfull)?, &P::Int(0))?), &(P::Int(3)))?))) {
return Ok(P::Bool(false));
}
v_nban = P::Int(0);
{ let mut it1672 = mkiter(&rd(&v_rest)?)?; while let Some(x1673) = it1672.next() {
v_r = x1673;
v_f = { let mut __o: Vec<P> = Vec::new();
'l1674: {
{ let mut it1675 = mkiter(&rd(&v_r)?)?; while let Some(x1676) = it1675.next() {
v_c__c287 = x1676;
if truthy(&(f__has_content(rd(&v_c__c287)?)?)) {
__o.push(rd(&v_c__c287)?);
}
} }
}
list(__o) };
if (eq(&(P::Int(len(chk(&v_f)?)?)), &(P::Int(1)))? && truthy(&(m_get_s(&(getitem(chk(&v_f)?, &P::Int(0))?), "shade", None)?)) && ge(&(getitem_s(&(getitem(chk(&v_f)?, &P::Int(0))?), "cs")?), &v_nc)? && !((truthy(&(P::Bool(hconv(&(P::None), "bandhead")?))) && !eq(&(meth(&({ let b1678x0 = m_get_s(&(getitem(chk(&v_f)?, &P::Int(0))?), "shade", None)?; if !truthy(&b1678x0) { k(1) } else { b1678x0 } }), "lower", &[], &[])?), &(meth(&({ let b1680x0 = m_get_s(&v_cell, "shade", None)?; if !truthy(&b1680x0) { k(1) } else { b1680x0 } }), "lower", &[], &[])?))?))) {
v_ks2 = { let mut __o: Vec<P> = Vec::new();
'l1681: {
{ let mut it1682 = mkiter(&getitem_s(&(getitem(chk(&v_f)?, &P::Int(0))?), "kids")?)?; while let Some(x1683) = it1682.next() {
v_x__c288 = x1683;
if !((eq(&(getitem_s(chk(&v_x__c288)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x__c288)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_x__c288)?);
}
} }
}
list(__o) };
if (eq(&(P::Int(len(chk(&v_ks2)?)?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(chk(&v_ks2)?, &P::Int(0))?), "t")?), &(k(6)))? && truthy(&(f__banner_bold(getitem(chk(&v_f)?, &P::Int(0))?, getitem(chk(&v_ks2)?, &P::Int(0))?)?)) && le(&(P::Int(len(&(m_strip(&(m_get_s(&(getitem(chk(&v_ks2)?, &P::Int(0))?), "text", Some(k(1)))?), 3)?))?)), &(P::Int(150)))? && !(truthy(&(m_rx(glr(249), 1, &m_strip(&(m_get_s(&(getitem(chk(&v_ks2)?, &P::Int(0))?), "text", Some(k(1)))?), 3)?)?)))) {
v_nban = iadd(&rd(&v_nban)?, &P::Int(1))?;
}
}
} }
return Ok(P::Bool(lt(chk(&v_nban)?, &(P::Int(2)))?));
Ok(P::None)
}

pub fn f__edge_trim(mut v_seg: P, mut v_lead: P, mut v_trail: P, mut v_trail1: P) -> R<P> {
let mut v__emptyrow = P::Unb;
let mut v_c__c292 = P::Unb;
let mut v_i__c291 = P::Unb;
let mut v_r__c291 = P::Unb;
v__emptyrow = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_r = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_one = match a.get(1) { Some(x) => x.clone(), None => P::Bool(false) };
let mut v_c__c289 = P::Unb;
let mut v_c__c290 = P::Unb;
return Ok({ let b1684x0 = P::Bool(truthy(&v_r)); if truthy(&b1684x0) { let b1684x1 = P::Bool(!(truthy(&({ let mut __r = false;
'l1685: {
{ let mut it1686 = mkiter(&v_r.clone())?; while let Some(x1687) = it1686.next() {
v_c__c289 = x1687;
if truthy(&(f__has_content(rd(&v_c__c289)?)?)) { __r = true; break 'l1685; }
} }
}
P::Bool(__r) })))); if truthy(&b1684x1) { let b1684x2 = { let mut __r = true;
'l1688: {
{ let mut it1689 = mkiter(&v_r.clone())?; while let Some(x1690) = it1689.next() {
v_c__c290 = x1690;
if !(eq(&(getitem_s(chk(&v_c__c290)?, "rs")?), &(P::Int(1)))?) { __r = false; break 'l1688; }
} }
}
P::Bool(__r) }; if truthy(&b1684x2) { { let b1691x0 = P::Bool(!(truthy(&v_one))); if !truthy(&b1691x0) { P::Bool(eq(&(P::Int(len(&v_r)?)), &(P::Int(1)))?) } else { b1691x0 } } } else { b1684x2 } } else { b1684x1 } } else { b1684x0 } });
Ok(P::None)
})) };
if truthy(&v_lead) {
while (gt(&(P::Int(len(&v_seg)?)), &(P::Int(1)))? && truthy(&(call(&rd(&v__emptyrow)?, &[getitem(&v_seg, &P::Int(0))?])?))) {
v_seg = slice(&v_seg, &P::Int(1), &P::None)?;
}
}
if (truthy(&v_trail) || truthy(&v_trail1)) {
while (gt(&(P::Int(len(&v_seg)?)), &(P::Int(1)))? && truthy(&(call(&rd(&v__emptyrow)?, &[getitem(&v_seg, &P::Int(-1))?, P::Bool(!(truthy(&v_trail)))])?))) {
v_seg = slice(&v_seg, &P::None, &P::Int(-1))?;
}
}
return Ok({ let mut __o: Vec<P> = Vec::new();
'l1692: {
{ let mut it1693 = mkiter(&v_seg.clone())?; let mut cn1695: i64 = 0; while let Some(x1694) = it1693.next() {
v_i__c291 = P::Int(cn1695);
v_r__c291 = x1694;
cn1695 += 1;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l1696: {
{ let mut it1697 = mkiter(&rd(&v_r__c291)?)?; while let Some(x1698) = it1697.next() {
v_c__c292 = x1698;
__o.push({ let __d = b_dict_copy(chk(&v_c__c292)?)?; setitem_s(&__d, "r", rd(&v_i__c291)?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) });
Ok(P::None)
}

pub fn f__rulea_titleok(mut v_t: P) -> R<P> {
v_t = m_strip(&({ let b1699x0 = v_t.clone(); if !truthy(&b1699x0) { k(1) } else { b1699x0 } }), 3)?;
return Ok({ let b1700x0 = P::Bool(ge(&(P::Int(len(&(meth(glr(165), "findall", &[v_t.clone()], &[])?))?)), &(P::Int(2)))?); if truthy(&b1700x0) { P::Bool(!(truthy(&(m_rx(glr(337), 0, &v_t.clone())?)))) } else { b1700x0 } });
Ok(P::None)
}

pub fn f__rulea_peel(mut v_blocks: P) -> R<P> {
let mut v__paras = P::Unb;
let mut v_b = P::Unb;
let mut v_c__c293 = P::Unb;
let mut v_c__c294 = P::Unb;
let mut v_c__c295 = P::Unb;
let mut v_c__c305 = P::Unb;
let mut v_fc = P::Unb;
let mut v_fire = P::Unb;
let mut v_foot = P::Unb;
let mut v_fp = P::Unb;
let mut v_head = P::Unb;
let mut v_hp = P::Unb;
let mut v_i0 = P::Unb;
let mut v_i1 = P::Unb;
let mut v_i__c298 = P::Unb;
let mut v_i__c299 = P::Unb;
let mut v_i__c303 = P::Unb;
let mut v_i__c304 = P::Unb;
let mut v_k__c296 = P::Unb;
let mut v_kind = P::Unb;
let mut v_n = P::Unb;
let mut v_nc = P::Unb;
let mut v_out = P::Unb;
let mut v_ps = P::Unb;
let mut v_r = P::Unb;
let mut v_r__c293 = P::Unb;
let mut v_r__c294 = P::Unb;
let mut v_r__c303 = P::Unb;
let mut v_r__c304 = P::Unb;
let mut v_rest = P::Unb;
let mut v_ri = P::Unb;
let mut v_ri__c302 = P::Unb;
let c_rows = Rc::new(RefCell::new(P::Unb));
let mut v_x__c297 = P::Unb;
let mut v_x__c302 = P::Unb;
v_out = list(vec![]);
{ let mut it1701 = mkiter(&v_blocks.clone())?; while let Some(x1702) = it1701.next() {
v_b = x1702;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a1703 = f__rulea_peel(getitem_s(chk(&v_b)?, "kids")?)?;
{ let __vv = a1703.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? || lt(&(P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?)), &(P::Int(2)))?) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
cset(&c_rows, getitem_s(chk(&v_b)?, "rows")?);
v_nc = { let b1704x0 = m_get_s(chk(&v_b)?, "ncols", None)?; if !truthy(&b1704x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l1705: {
{ let mut it1706 = mkiter(&cget(&c_rows)?)?; while let Some(x1707) = it1706.next() {
v_r__c293 = x1707;
{ let mut it1708 = mkiter(&rd(&v_r__c293)?)?; while let Some(x1709) = it1708.next() {
v_c__c293 = x1709;
__o.push(add(&(getitem_s(chk(&v_c__c293)?, "c")?), &(getitem_s(chk(&v_c__c293)?, "cs")?))?);
} }
} }
}
__o }, None, None, true)? } else { b1704x0 } };
if (lt(chk(&v_nc)?, &(P::Int(2)))? || truthy(&({ let mut __r = false;
'l1710: {
{ let mut it1711 = mkiter(&cget(&c_rows)?)?; while let Some(x1712) = it1711.next() {
v_r__c294 = x1712;
{ let mut it1713 = mkiter(&rd(&v_r__c294)?)?; while let Some(x1714) = it1713.next() {
v_c__c294 = x1714;
if !eq(&(getitem_s(chk(&v_c__c294)?, "rs")?), &(P::Int(1)))? { __r = true; break 'l1710; }
} }
} }
}
P::Bool(__r) }))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_kind = list(vec![]);
{ let mut it1715 = mkiter(&cget(&c_rows)?)?; while let Some(x1716) = it1715.next() {
v_r = x1716;
v_fc = { let mut __o: Vec<P> = Vec::new();
'l1717: {
{ let mut it1718 = mkiter(&rd(&v_r)?)?; while let Some(x1719) = it1718.next() {
v_c__c295 = x1719;
if truthy(&(f__has_content(rd(&v_c__c295)?)?)) {
__o.push(rd(&v_c__c295)?);
}
} }
}
list(__o) };
if !(truthy(chk(&v_fc)?)) {
let _ = m_append(chk(&v_kind)?, k(184))?;
} else {
if (eq(&(P::Int(len(chk(&v_fc)?)?)), &(P::Int(1)))? && ge(&(getitem_s(&(getitem(chk(&v_fc)?, &P::Int(0))?), "cs")?), chk(&v_nc)?)? && truthy(&({ let mut __r = true;
'l1720: {
{ let mut it1721 = mkiter(&getitem_s(&(getitem(chk(&v_fc)?, &P::Int(0))?), "kids")?)?; while let Some(x1722) = it1721.next() {
v_k__c296 = x1722;
if !((eq(&(getitem_s(chk(&v_k__c296)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c296)?, "text", Some(k(1)))?), 3)?))))) {
if !((eq(&(getitem_s(chk(&v_k__c296)?, "t")?), &(k(6)))? || (eq(&(getitem_s(chk(&v_k__c296)?, "t")?), &(k(20)))? && !is_none(&(f__row_flat(rd(&v_k__c296)?)?)) && truthy(&({ let mut __r = true;
'l1723: {
{ let mut it1724 = mkiter(&f__row_flat(rd(&v_k__c296)?)?)?; while let Some(x1725) = it1724.next() {
v_x__c297 = x1725;
if !(eq(&(getitem_s(chk(&v_x__c297)?, "t")?), &(k(6)))?) { __r = false; break 'l1723; }
} }
}
P::Bool(__r) }))))) { __r = false; break 'l1720; }
}
} }
}
P::Bool(__r) }))) {
let _ = m_append(chk(&v_kind)?, k(185))?;
} else {
let _ = m_append(chk(&v_kind)?, k(186))?;
}
}
} }
if !contains(chk(&v_kind)?, &(k(186)))? {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_i0 = meth(chk(&v_kind)?, "index", &[k(186)], &[])?;
v_i1 = sub(&(sub(&(P::Int(len(chk(&v_kind)?)?)), &(P::Int(1)))?), &(meth(&(rev_slice(chk(&v_kind)?)?), "index", &[k(186)], &[])?))?;
v_head = { let mut __o: Vec<P> = Vec::new();
'l1726: {
{ let ra1729 = as_i(&P::Int(0))?; let rb1730 = as_i(&rd(&v_i0)?)?; let rc1731 = as_i(&P::Int(1))?; if rc1731 == 0 { return err("range step"); } let mut it1727 = ra1729 - rc1731;
loop { it1727 += rc1731; if (rc1731 > 0 && it1727 >= rb1730) || (rc1731 < 0 && it1727 <= rb1730) { break; }
v_i__c298 = P::Int(it1727);
if eq(&(getitem(chk(&v_kind)?, &rd(&v_i__c298)?)?), &(k(185)))? {
__o.push(rd(&v_i__c298)?);
}
} }
}
list(__o) };
v_foot = { let mut __o: Vec<P> = Vec::new();
'l1732: {
{ let ra1735 = as_i(&add(chk(&v_i1)?, &(P::Int(1)))?)?; let rb1736 = as_i(&P::Int(len(chk(&v_kind)?)?))?; let rc1737 = as_i(&P::Int(1))?; if rc1737 == 0 { return err("range step"); } let mut it1733 = ra1735 - rc1737;
loop { it1733 += rc1737; if (rc1737 > 0 && it1733 >= rb1736) || (rc1737 < 0 && it1733 <= rb1736) { break; }
v_i__c299 = P::Int(it1733);
if eq(&(getitem(chk(&v_kind)?, &rd(&v_i__c299)?)?), &(k(185)))? {
__o.push(rd(&v_i__c299)?);
}
} }
}
list(__o) };
if (!(truthy(chk(&v_head)?)) && !(truthy(chk(&v_foot)?))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v__paras = { let c_rows = c_rows.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_ri = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_c__c300 = P::Unb;
let mut v_k = P::Unb;
let mut v_ks = P::Unb;
let mut v_ln = P::Unb;
let mut v_mk = P::Unb;
let mut v_res = P::Unb;
let mut v_x = P::Unb;
let mut v_x__c301 = P::Unb;
v_ks = { let b1738x0 = f__row_flat(getitem(&(getitem(&(cget(&c_rows)?), &v_ri.clone())?), &meth(&({ let mut __o: Vec<P> = Vec::new();
'l1742: {
{ let mut it1743 = mkiter(&getitem(&(cget(&c_rows)?), &v_ri.clone())?)?; while let Some(x1744) = it1743.next() {
v_c__c300 = x1744;
__o.push(P::Bool(truthy(&(f__has_content(rd(&v_c__c300)?)?))));
} }
}
list(__o) }), "index", &[P::Bool(true)], &[])?)?)?; if !truthy(&b1738x0) { list(vec![]) } else { b1738x0 } };
v_res = list(vec![]);
{ let mut it1745 = mkiter(&rd(&v_ks)?)?; while let Some(x1746) = it1745.next() {
v_k = x1746;
{ let mut it1747 = mkiter(&{ let mut __o: Vec<P> = Vec::new();
'l1749: {
{ let mut it1750 = mkiter(&meth(glr(57), "split", &[m_get_s(chk(&v_k)?, "text", Some(k(1)))?], &[])?)?; while let Some(x1751) = it1750.next() {
v_x__c301 = x1751;
if truthy(&(m_strip(chk(&v_x__c301)?, 3)?)) {
__o.push(rd(&v_x__c301)?);
}
} }
}
list(__o) })?; while let Some(x1748) = it1747.next() {
v_ln = x1748;
if (truthy(&(P::Bool(hconv(&(P::None), "hwxdash")?))) && truthy(&(m_rx(glr(58), 2, &m_strip(chk(&v_ln)?, 3)?)?))) {
continue;
}
v_x = { let __d = b_dict_copy(chk(&v_k)?)?; setitem_s(&__d, "text", m_strip(chk(&v_ln)?, 3)?)?; setitem_s(&__d, "in_cell", P::Bool(false))?; setitem_s(&__d, "_fwrow", P::Bool(true))?; setitem_s(&__d, "mail_nolist", P::Bool(true))?; __d };
if !is_none(&(m_get_s(chk(&v_x)?, "list", None)?)) {
v_mk = { let b1752x0 = m_get_s(&({ let b1753x0 = getitem_s(chk(&v_x)?, "list")?; if !truthy(&b1753x0) { dict_from(vec![])? } else { b1753x0 } }), "marker", None)?; if !truthy(&b1752x0) { k(1) } else { b1752x0 } };
if (truthy(chk(&v_mk)?) && !(truthy(&(m_startswith(&(getitem_s(chk(&v_x)?, "text")?), &rd(&v_mk)?, true)?)))) {
let a1754 = add(&(add(chk(&v_mk)?, &(k(0)))?), &(getitem_s(chk(&v_x)?, "text")?))?;
{ let __vv = a1754.clone(); setitem_s(chk(&v_x)?, "text", __vv)?; }
}
let _ = meth(chk(&v_x)?, "pop", &[k(15), P::None], &[])?;
}
let _ = m_append(chk(&v_res)?, rd(&v_x)?)?;
} }
} }
return Ok(rd(&v_res)?);
Ok(P::None)
})) };
v_hp = list(vec![]);
{ let mut it1755 = mkiter(&rd(&v_head)?)?; let mut cn1757: i64 = 0; while let Some(x1756) = it1755.next() {
v_n = P::Int(cn1757);
v_ri = x1756;
cn1757 += 1;
v_ps = call(&rd(&v__paras)?, &[rd(&v_ri)?])?;
if (eq(chk(&v_n)?, &(P::Int(0)))? && eq(&(P::Int(len(chk(&v_ps)?)?)), &(P::Int(1)))? && { let c1758 = P::Int(2); let c1759 = P::Int(len(&(getitem_s(&(getitem(chk(&v_ps)?, &P::Int(0))?), "text")?))?); if le(&c1758, &c1759)? { let c1760 = P::Int(50); le(&c1759, &c1760)? } else { false } } && !contains(&(getitem_s(&(getitem(chk(&v_ps)?, &P::Int(0))?), "text")?), &(k(5)))? && (truthy(&(f__rulea_titleok(getitem_s(&(getitem(chk(&v_ps)?, &P::Int(0))?), "text")?)?)) || !(truthy(&(P::Bool(hconv(&(P::None), "hwxdate")?)))))) {
let a1761 = P::Bool(true);
{ let __vv = a1761.clone(); setitem_s(&(getitem(chk(&v_ps)?, &P::Int(0))?), "_rulea_h", __vv)?; }
}
let _ = meth(chk(&v_hp)?, "extend", &[rd(&v_ps)?], &[])?;
} }
v_fp = { let mut __o: Vec<P> = Vec::new();
'l1762: {
{ let mut it1763 = mkiter(&rd(&v_foot)?)?; while let Some(x1764) = it1763.next() {
v_ri__c302 = x1764;
{ let mut it1765 = mkiter(&call(&rd(&v__paras)?, &[rd(&v_ri__c302)?])?)?; while let Some(x1766) = it1765.next() {
v_x__c302 = x1766;
__o.push(rd(&v_x__c302)?);
} }
} }
}
list(__o) };
if truthy(&(P::Bool(hconv(&(P::None), "hwxtailfw")?))) {
let a1767 = tup(vec![f__peel_tight(rd(&v_hp)?)?, f__peel_tight(rd(&v_fp)?)?]);
let u1768 = unpack(&a1767.clone(), 2)?;
v_hp = u1768[0].clone();
v_fp = u1768[1].clone();
}
v_rest = { let mut __o: Vec<P> = Vec::new();
'l1769: {
{ let mut it1770 = mkiter(&cget(&c_rows)?)?; let mut cn1772: i64 = 0; while let Some(x1771) = it1770.next() {
v_i__c303 = P::Int(cn1772);
v_r__c303 = x1771;
cn1772 += 1;
if (!contains(chk(&v_head)?, chk(&v_i__c303)?)? && !contains(chk(&v_foot)?, chk(&v_i__c303)?)?) {
__o.push(rd(&v_r__c303)?);
}
} }
}
list(__o) };
while (truthy(chk(&v_rest)?) && eq(&(getitem(chk(&v_kind)?, &meth(&(cget(&c_rows)?), "index", &[getitem(chk(&v_rest)?, &P::Int(0))?], &[])?)?), &(k(184)))?) {
v_rest = slice(chk(&v_rest)?, &P::Int(1), &P::None)?;
}
while (truthy(chk(&v_rest)?) && eq(&(getitem(chk(&v_kind)?, &meth(&(cget(&c_rows)?), "index", &[getitem(chk(&v_rest)?, &P::Int(-1))?], &[])?)?), &(k(184)))?) {
v_rest = slice(chk(&v_rest)?, &P::None, &P::Int(-1))?;
}
v_rest = { let mut __o: Vec<P> = Vec::new();
'l1773: {
{ let mut it1774 = mkiter(&rd(&v_rest)?)?; let mut cn1776: i64 = 0; while let Some(x1775) = it1774.next() {
v_i__c304 = P::Int(cn1776);
v_r__c304 = x1775;
cn1776 += 1;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l1777: {
{ let mut it1778 = mkiter(&rd(&v_r__c304)?)?; while let Some(x1779) = it1778.next() {
v_c__c305 = x1779;
__o.push({ let __d = b_dict_copy(chk(&v_c__c305)?)?; setitem_s(&__d, "r", rd(&v_i__c304)?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) };
v_fire = extern_fn("trace", "fire");
let _ = k(187);
let _ = slice(&(getitem_s(&(getitem(&({ let b1780x0 = rd(&v_hp)?; if !truthy(&b1780x0) { rd(&v_fp)? } else { b1780x0 } }), &P::Int(0))?), "text")?), &P::None, &P::Int(60))?;
let _ = P::Int(len(chk(&v_head)?)?);
let _ = P::Int(len(chk(&v_foot)?)?);
let _ = meth(chk(&v_out)?, "extend", &[rd(&v_hp)?], &[])?;
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", rd(&v_rest)?)?; __d })?;
let _ = meth(chk(&v_out)?, "extend", &[rd(&v_fp)?], &[])?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__lift_head_rows(mut v_blocks: P) -> R<P> {
let mut v__a = P::Unb;
let mut v__b = P::Unb;
let mut v__bhend = P::Unb;
let mut v__c0 = P::Unb;
let mut v__dat = P::Unb;
let mut v__f3 = P::Unb;
let mut v__fc = P::Unb;
let mut v__figonly = P::Unb;
let mut v__figtab = P::Unb;
let mut v__fk = P::Unb;
let mut v__fl = P::Unb;
let mut v__frc = P::Unb;
let mut v__ft0 = P::Unb;
let mut v__ftitle = P::Unb;
let mut v__fwr = P::Unb;
let mut v__fwrun = P::Unb;
let mut v__hf = P::Unb;
let mut v__hfk = P::Unb;
let mut v__hk = P::Unb;
let mut v__hps = P::Unb;
let mut v__k0 = P::Unb;
let mut v__k__c347 = P::Unb;
let mut v__kg = P::Unb;
let mut v__ks0 = P::Unb;
let mut v__nx = P::Unb;
let mut v__p0 = P::Unb;
let mut v__part = P::Unb;
let mut v__pk = P::Unb;
let mut v__pk2 = P::Unb;
let mut v__pr = P::Unb;
let mut v__pt = P::Unb;
let mut v__rcut = P::Unb;
let mut v__relax = P::Unb;
let mut v__row = P::Unb;
let mut v__spn = P::Unb;
let mut v__t0 = P::Unb;
let mut v__x = P::Unb;
let mut v_b = P::Unb;
let mut v_c = P::Unb;
let mut v_c0 = P::Unb;
let mut v_c0__c347 = P::Unb;
let mut v_c1 = P::Unb;
let mut v_c__c306 = P::Unb;
let mut v_c__c307 = P::Unb;
let mut v_c__c308 = P::Unb;
let mut v_c__c309 = P::Unb;
let mut v_c__c311 = P::Unb;
let mut v_c__c315 = P::Unb;
let mut v_c__c316 = P::Unb;
let mut v_c__c319 = P::Unb;
let mut v_c__c320 = P::Unb;
let mut v_c__c325 = P::Unb;
let mut v_c__c327 = P::Unb;
let mut v_c__c328 = P::Unb;
let mut v_c__c329 = P::Unb;
let mut v_c__c330 = P::Unb;
let mut v_c__c337 = P::Unb;
let mut v_c__c349 = P::Unb;
let mut v_c__c350 = P::Unb;
let mut v_c__c351 = P::Unb;
let mut v_c__c352 = P::Unb;
let mut v_c__c354 = P::Unb;
let mut v_c__c355 = P::Unb;
let mut v_c__c357 = P::Unb;
let mut v_c__c359 = P::Unb;
let mut v_c__c361 = P::Unb;
let mut v_c__c362 = P::Unb;
let mut v_c__c364 = P::Unb;
let mut v_c__c365 = P::Unb;
let mut v_c__c366 = P::Unb;
let mut v_c__c367 = P::Unb;
let mut v_c__c368 = P::Unb;
let mut v_c__c373 = P::Unb;
let mut v_c__c375 = P::Unb;
let mut v_c__c376 = P::Unb;
let mut v_cuts = P::Unb;
let mut v_full = P::Unb;
let mut v_h = P::Unb;
let mut v_h3 = P::Unb;
let mut v_j__c348 = P::Unb;
let mut v_k = P::Unb;
let mut v_k0 = P::Unb;
let mut v_k0__c371 = P::Unb;
let mut v_k1 = P::Unb;
let mut v_k__c310 = P::Unb;
let mut v_k__c312 = P::Unb;
let mut v_k__c313 = P::Unb;
let mut v_k__c314 = P::Unb;
let mut v_k__c321 = P::Unb;
let mut v_k__c322 = P::Unb;
let mut v_k__c323 = P::Unb;
let mut v_k__c324 = P::Unb;
let mut v_k__c326 = P::Unb;
let mut v_k__c327 = P::Unb;
let mut v_k__c328 = P::Unb;
let mut v_k__c329 = P::Unb;
let mut v_k__c330 = P::Unb;
let mut v_k__c331 = P::Unb;
let mut v_k__c332 = P::Unb;
let mut v_k__c333 = P::Unb;
let mut v_k__c334 = P::Unb;
let mut v_k__c335 = P::Unb;
let mut v_k__c338 = P::Unb;
let mut v_k__c339 = P::Unb;
let mut v_k__c340 = P::Unb;
let mut v_k__c341 = P::Unb;
let mut v_k__c342 = P::Unb;
let mut v_k__c343 = P::Unb;
let mut v_k__c344 = P::Unb;
let mut v_k__c345 = P::Unb;
let mut v_k__c346 = P::Unb;
let mut v_k__c363 = P::Unb;
let mut v_k__c369 = P::Unb;
let mut v_kk = P::Unb;
let mut v_ks = P::Unb;
let mut v_ks3 = P::Unb;
let mut v_last = P::Unb;
let mut v_lst = P::Unb;
let c_nc = Rc::new(RefCell::new(P::Unb));
let mut v_nc2 = P::Unb;
let mut v_nt = P::Unb;
let mut v_numcut = P::Unb;
let mut v_out = P::Unb;
let mut v_r2__c327 = P::Unb;
let mut v_r2__c328 = P::Unb;
let mut v_r2__c329 = P::Unb;
let mut v_r2__c330 = P::Unb;
let mut v_r2__c336 = P::Unb;
let mut v_r2__c348 = P::Unb;
let mut v_r2__c353 = P::Unb;
let mut v_r2__c355 = P::Unb;
let mut v_r2__c356 = P::Unb;
let mut v_r2__c358 = P::Unb;
let mut v_r__c306 = P::Unb;
let mut v_r__c372 = P::Unb;
let mut v_r__c374 = P::Unb;
let mut v_r__c376 = P::Unb;
let mut v_ri = P::Unb;
let mut v_ri0__c371 = P::Unb;
let mut v_row = P::Unb;
let mut v_rows = P::Unb;
let mut v_seg = P::Unb;
let mut v_txc = P::Unb;
let mut v_txt = P::Unb;
let mut v_txt3 = P::Unb;
let mut v_x__c370 = P::Unb;
v_out = list(vec![]);
{ let mut it1781 = mkiter(&v_blocks.clone())?; while let Some(x1782) = it1781.next() {
v_b = x1782;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a1783 = f__lift_head_rows(getitem_s(chk(&v_b)?, "kids")?)?;
{ let __vv = a1783.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? || lt(&(P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?)), &(P::Int(2)))?) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_rows = getitem_s(chk(&v_b)?, "rows")?;
v__spn = lazyspan(rd(&v_rows)?);
cset(&c_nc, { let b1784x0 = m_get_s(chk(&v_b)?, "ncols", None)?; if !truthy(&b1784x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l1785: {
{ let mut it1786 = mkiter(&rd(&v_rows)?)?; while let Some(x1787) = it1786.next() {
v_r__c306 = x1787;
{ let mut it1788 = mkiter(&rd(&v_r__c306)?)?; while let Some(x1789) = it1788.next() {
v_c__c306 = x1789;
__o.push(add(&(getitem_s(chk(&v_c__c306)?, "c")?), &(getitem_s(chk(&v_c__c306)?, "cs")?))?);
} }
} }
}
__o }, None, None, true)? } else { b1784x0 } });
v_cuts = list(vec![]);
v__frc = set_from(vec![])?;
v__fwr = list(vec![]);
{ let mut it1790 = mkiter(&rd(&v_rows)?)?; while let Some(x1791) = it1790.next() {
v__row = x1791;
v__fc = { let mut __o: Vec<P> = Vec::new();
'l1792: {
{ let mut it1793 = mkiter(&rd(&v__row)?)?; while let Some(x1794) = it1793.next() {
v_c__c307 = x1794;
if truthy(&(f__has_content(rd(&v_c__c307)?)?)) {
__o.push(rd(&v_c__c307)?);
}
} }
}
list(__o) };
let _ = m_append(chk(&v__fwr)?, { let b1795x0 = P::Bool(eq(&(P::Int(len(chk(&v__fc)?)?)), &(P::Int(1)))?); if truthy(&b1795x0) { let b1795x1 = P::Bool(ge(&(getitem_s(&(getitem(chk(&v__fc)?, &P::Int(0))?), "cs")?), &(cget(&c_nc)?))?); if truthy(&b1795x1) { P::Bool(eq(&(getitem_s(&(getitem(chk(&v__fc)?, &P::Int(0))?), "rs")?), &(P::Int(1)))?) } else { b1795x1 } } else { b1795x0 } })?;
} }
v__fwrun = mul(&(list(vec![P::Int(0)])), &(P::Int(len(chk(&v_rows)?)?)))?;
v__a = P::Int(0);
while lt(chk(&v__a)?, &(P::Int(len(chk(&v_rows)?)?)))? {
if truthy(&(getitem(chk(&v__fwr)?, &rd(&v__a)?)?)) {
v__b = rd(&v__a)?;
while (lt(&(add(chk(&v__b)?, &(P::Int(1)))?), &(P::Int(len(chk(&v_rows)?)?)))? && truthy(&(getitem(chk(&v__fwr)?, &add(chk(&v__b)?, &(P::Int(1)))?)?))) {
v__b = iadd(&rd(&v__b)?, &P::Int(1))?;
}
{ let ra1798 = as_i(&rd(&v__a)?)?; let rb1799 = as_i(&add(chk(&v__b)?, &(P::Int(1)))?)?; let rc1800 = as_i(&P::Int(1))?; if rc1800 == 0 { return err("range step"); } let mut it1796 = ra1798 - rc1800;
loop { it1796 += rc1800; if (rc1800 > 0 && it1796 >= rb1799) || (rc1800 < 0 && it1796 <= rb1799) { break; }
v__x = P::Int(it1796);
let a1801 = add(&(sub(chk(&v__b)?, chk(&v__a)?)?), &(P::Int(1)))?;
{ let __vv = a1801.clone(); setitem(chk(&v__fwrun)?, &rd(&v__x)?, __vv)?; }
} }
v__a = add(chk(&v__b)?, &(P::Int(1)))?;
} else {
v__a = iadd(&rd(&v__a)?, &P::Int(1))?;
}
}
v__hf = if (truthy(&(P::Bool(hconv(&(P::None), "hwxheadfoot")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(25)))?) { f__hf_runs(rd(&v_rows)?, cget(&c_nc)?)? } else { dict_from(vec![])? };
{ let mut it1802 = mkiter(&rd(&v_rows)?)?; let mut cn1804: i64 = 0; while let Some(x1803) = it1802.next() {
v_ri = P::Int(cn1804);
v_row = x1803;
cn1804 += 1;
v__hfk = m_get(chk(&v__hf)?, &rd(&v_ri)?, None)?;
if (!is_none(chk(&v__hfk)?) && eq(&(P::Int(len(&({ let mut __o: Vec<P> = Vec::new();
'l1805: {
{ let mut it1806 = mkiter(&rd(&v_row)?)?; while let Some(x1807) = it1806.next() {
v_c__c308 = x1807;
if truthy(&(f__has_content(rd(&v_c__c308)?)?)) {
__o.push(rd(&v_c__c308)?);
}
} }
}
list(__o) }))?)), &(P::Int(1)))?) {
v__c0 = getitem(&({ let mut __o: Vec<P> = Vec::new();
'l1808: {
{ let mut it1809 = mkiter(&rd(&v_row)?)?; while let Some(x1810) = it1809.next() {
v_c__c309 = x1810;
if truthy(&(f__has_content(rd(&v_c__c309)?)?)) {
__o.push(rd(&v_c__c309)?);
}
} }
}
list(__o) }), &P::Int(0))?;
v__p0 = { let mut __o: Vec<P> = Vec::new();
'l1811: {
{ let mut it1812 = mkiter(&getitem_s(chk(&v__c0)?, "kids")?)?; while let Some(x1813) = it1812.next() {
v_k__c310 = x1813;
if (eq(&(getitem_s(chk(&v_k__c310)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_k__c310)?, "text", Some(k(1)))?), 3)?))) {
__o.push(rd(&v_k__c310)?);
}
} }
}
list(__o) };
if (eq(&(P::Int(len(chk(&v__p0)?)?)), &(P::Int(1)))? && ((truthy(&(P::Bool(hconv(&(P::None), "tabshade")?))) && truthy(&(f__shade_banner(rd(&v_rows)?, rd(&v_ri)?, rd(&v__c0)?, getitem(chk(&v__p0)?, &P::Int(0))?, cget(&c_nc)?)?))) || (truthy(&(P::Bool(hconv(&(P::None), "tabboldband")?))) && truthy(&(f__bold_band(rd(&v_rows)?, rd(&v_ri)?, rd(&v__c0)?, getitem(chk(&v__p0)?, &P::Int(0))?, cget(&c_nc)?)?))))) {
v__hfk = P::None;
}
}
if (!is_none(chk(&v__hfk)?) && eq(chk(&v_ri)?, &(P::Int(0)))? && truthy(&(P::Bool(hconv(&(P::None), "tabbox0")?))) && truthy(&(m_rx(glr(336), 0, &m_get_s(chk(&v__hfk)?, "text", Some(k(1)))?)?)) && le(&(P::Int(len(&(m_get_s(chk(&v__hfk)?, "text", Some(k(1)))?))?)), &(P::Int(80)))? && !(truthy(&(m_rx(glr(249), 1, &m_get_s(chk(&v__hfk)?, "text", Some(k(1)))?)?)))) {
v__hfk = P::None;
}
if !is_none(chk(&v__hfk)?) {
v__hk = b_dict_copy(&(getitem(chk(&v__hf)?, &rd(&v_ri)?)?))?;
let _ = meth(chk(&v__hk)?, "pop", &[k(15), P::None], &[])?;
let _ = meth(chk(&v__hk)?, "pop", &[k(16), P::None], &[])?;
let _ = meth(chk(&v__frc)?, "add", &[rd(&v_ri)?], &[])?;
v__hps = meth(chk(&v__hk)?, "pop", &[k(188), P::None], &[])?;
let _ = m_append(chk(&v_cuts)?, tup(vec![rd(&v_ri)?, if truthy(chk(&v__hps)?) { rd(&v__hps)? } else { list(vec![rd(&v__hk)?]) }]))?;
let _ = k(189);
let _ = slice(&(m_get_s(chk(&v__hk)?, "text", Some(k(1)))?), &P::None, &P::Int(60))?;
continue;
}
v_full = { let mut __o: Vec<P> = Vec::new();
'l1814: {
{ let mut it1815 = mkiter(&rd(&v_row)?)?; while let Some(x1816) = it1815.next() {
v_c__c311 = x1816;
if truthy(&(f__has_content(rd(&v_c__c311)?)?)) {
__o.push(rd(&v_c__c311)?);
}
} }
}
list(__o) };
if (truthy(&(P::Bool(hconv(&(P::None), "tabheadnum2")?))) && eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(2)))? && eq(&(P::Int(len(chk(&v_row)?)?)), &(P::Int(2)))? && (gt(chk(&v_ri)?, &(P::Int(0)))? || truthy(&(P::Bool(hconv(&(P::None), "tabheadnum0")?)))) && lt(chk(&v_ri)?, &(sub(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(1)))?))?) {
let a1817 = rd(&v_full)?;
let u1818 = unpack(&a1817.clone(), 2)?;
v_c0 = u1818[0].clone();
v_c1 = u1818[1].clone();
v_k0 = { let mut __o: Vec<P> = Vec::new();
'l1819: {
{ let mut it1820 = mkiter(&getitem_s(chk(&v_c0)?, "kids")?)?; while let Some(x1821) = it1820.next() {
v_k__c312 = x1821;
if !((eq(&(getitem_s(chk(&v_k__c312)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c312)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_k__c312)?);
}
} }
}
list(__o) };
v_k1 = { let mut __o: Vec<P> = Vec::new();
'l1822: {
{ let mut it1823 = mkiter(&getitem_s(chk(&v_c1)?, "kids")?)?; while let Some(x1824) = it1823.next() {
v_k__c313 = x1824;
if !((eq(&(getitem_s(chk(&v_k__c313)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c313)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_k__c313)?);
}
} }
}
list(__o) };
if (ge(&(add(&(getitem_s(chk(&v_c0)?, "cs")?), &(getitem_s(chk(&v_c1)?, "cs")?))?), &(cget(&c_nc)?))? && eq(&(getitem_s(chk(&v_c0)?, "rs")?), &(P::Int(1)))? && eq(&(getitem_s(chk(&v_c1)?, "rs")?), &(P::Int(1)))? && eq(&(P::Int(len(chk(&v_k0)?)?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(chk(&v_k0)?, &P::Int(0))?), "t")?), &(k(6)))? && truthy(chk(&v_k1)?) && truthy(&({ let mut __r = true;
'l1825: {
{ let mut it1826 = mkiter(&rd(&v_k1)?)?; while let Some(x1827) = it1826.next() {
v_k__c314 = x1827;
if !(eq(&(getitem_s(chk(&v_k__c314)?, "t")?), &(k(6)))?) { __r = false; break 'l1825; }
} }
}
P::Bool(__r) })) && truthy(&(m_rx(glr(166), 2, &m_strip(&(m_get_s(&(getitem(chk(&v_k0)?, &P::Int(0))?), "text", Some(k(1)))?), 3)?)?)) && (truthy(&(m_get_s(&(getitem(chk(&v_k1)?, &P::Int(0))?), "outline", None)?)) || truthy(&(m_rx(glr(335), 1, &{ let b1828x0 = m_get_s(&({ let b1829x0 = m_get_s(&(getitem(chk(&v_k1)?, &P::Int(0))?), "pinfo", None)?; if !truthy(&b1829x0) { dict_from(vec![])? } else { b1829x0 } }), "style_name", None)?; if !truthy(&b1828x0) { k(1) } else { b1828x0 } })?))) && (truthy(&(m_get_s(&(getitem(chk(&v_k0)?, &P::Int(0))?), "outline", None)?)) || truthy(&(m_rx(glr(335), 1, &{ let b1830x0 = m_get_s(&({ let b1831x0 = m_get_s(&(getitem(chk(&v_k0)?, &P::Int(0))?), "pinfo", None)?; if !truthy(&b1831x0) { dict_from(vec![])? } else { b1831x0 } }), "style_name", None)?; if !truthy(&b1830x0) { k(1) } else { b1830x0 } })?))) && { let c1832 = P::Int(2); let c1833 = P::Int(len(&(m_strip(&(m_get_s(&(getitem(chk(&v_k1)?, &P::Int(0))?), "text", Some(k(1)))?), 3)?))?); if le(&c1832, &c1833)? { let c1834 = P::Int(150); le(&c1833, &c1834)? } else { false } } && !(contains(chk(&v__spn)?, chk(&v_ri)?)?)) {
v_h = { let __d = b_dict_copy(&(getitem(chk(&v_k1)?, &P::Int(0))?))?; setitem_s(&__d, "text", add(&(add(&(m_strip(&(getitem_s(&(getitem(chk(&v_k0)?, &P::Int(0))?), "text")?), 3)?), &(k(0)))?), &(m_strip(&(getitem_s(&(getitem(chk(&v_k1)?, &P::Int(0))?), "text")?), 3)?))?)?; __d };
let _ = meth(chk(&v_h)?, "pop", &[k(15), P::None], &[])?;
let _ = m_append(chk(&v_cuts)?, tup(vec![rd(&v_ri)?, add(&(list(vec![rd(&v_h)?])), &(slice(chk(&v_k1)?, &P::Int(1), &P::None)?))?]))?;
}
continue;
}
if (truthy(&(P::Bool(hconv(&(P::None), "tabhead3")?))) && ge(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(2)))? && eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(len(chk(&v_row)?)?)))? && ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1835: {
{ let mut it1836 = mkiter(&rd(&v_row)?)?; while let Some(x1837) = it1836.next() {
v_c__c315 = x1837;
__o.push(getitem_s(chk(&v_c__c315)?, "cs")?);
} }
}
__o }, None)?), &(cget(&c_nc)?))? && truthy(&({ let mut __r = true;
'l1838: {
{ let mut it1839 = mkiter(&rd(&v_row)?)?; while let Some(x1840) = it1839.next() {
v_c__c316 = x1840;
if !(eq(&(getitem_s(chk(&v_c__c316)?, "rs")?), &(P::Int(1)))?) { __r = false; break 'l1838; }
} }
}
P::Bool(__r) })) && !(contains(chk(&v__spn)?, chk(&v_ri)?)?)) {
v__figonly = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_k__c317 = P::Unb;
let mut v_k__c318 = P::Unb;
return Ok({ let b1841x0 = { let mut __r = true;
'l1842: {
{ let mut it1843 = mkiter(&getitem_s(&v_c, "kids")?)?; while let Some(x1844) = it1843.next() {
v_k__c317 = x1844;
if !((eq(&(getitem_s(chk(&v_k__c317)?, "t")?), &(k(32)))? || (eq(&(getitem_s(chk(&v_k__c317)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c317)?, "text", Some(k(1)))?), 3)?)))))) { __r = false; break 'l1842; }
} }
}
P::Bool(__r) }; if truthy(&b1841x0) { { let mut __r = false;
'l1845: {
{ let mut it1846 = mkiter(&getitem_s(&v_c, "kids")?)?; while let Some(x1847) = it1846.next() {
v_k__c318 = x1847;
if eq(&(getitem_s(chk(&v_k__c318)?, "t")?), &(k(32)))? { __r = true; break 'l1845; }
} }
}
P::Bool(__r) } } else { b1841x0 } });
Ok(P::None)
})) };
v_txc = { let mut __o: Vec<P> = Vec::new();
'l1848: {
{ let mut it1849 = mkiter(&rd(&v_full)?)?; while let Some(x1850) = it1849.next() {
v_c__c319 = x1850;
if !(truthy(&(call(&rd(&v__figonly)?, &[rd(&v_c__c319)?])?))) {
__o.push(rd(&v_c__c319)?);
}
} }
}
list(__o) };
if (eq(&(P::Int(len(chk(&v_txc)?)?)), &(P::Int(1)))? && eq(&(sub(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))?), &(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1851: {
{ let mut it1852 = mkiter(&rd(&v_full)?)?; while let Some(x1853) = it1852.next() {
v_c__c320 = x1853;
if truthy(&(call(&rd(&v__figonly)?, &[rd(&v_c__c320)?])?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?))?) {
v_ks3 = { let mut __o: Vec<P> = Vec::new();
'l1854: {
{ let mut it1855 = mkiter(&getitem_s(&(getitem(chk(&v_txc)?, &P::Int(0))?), "kids")?)?; while let Some(x1856) = it1855.next() {
v_k__c321 = x1856;
if !((eq(&(getitem_s(chk(&v_k__c321)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c321)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_k__c321)?);
}
} }
}
list(__o) };
if ({ let c1857 = P::Int(1); let c1858 = P::Int(len(chk(&v_ks3)?)?); if le(&c1857, &c1858)? { let c1859 = P::Int(3); le(&c1858, &c1859)? } else { false } } && truthy(&({ let mut __r = true;
'l1860: {
{ let mut it1861 = mkiter(&rd(&v_ks3)?)?; while let Some(x1862) = it1861.next() {
v_k__c322 = x1862;
if !((eq(&(getitem_s(chk(&v_k__c322)?, "t")?), &(k(6)))? && (truthy(&(m_get_s(chk(&v_k__c322)?, "outline", None)?)) || truthy(&(m_rx(glr(335), 1, &{ let b1863x0 = m_get_s(&({ let b1864x0 = m_get_s(chk(&v_k__c322)?, "pinfo", None)?; if !truthy(&b1864x0) { dict_from(vec![])? } else { b1864x0 } }), "style_name", None)?; if !truthy(&b1863x0) { k(1) } else { b1863x0 } })?))))) { __r = false; break 'l1860; }
} }
}
P::Bool(__r) }))) {
v_txt3 = m_strip(&(meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1865: {
{ let mut it1866 = mkiter(&rd(&v_ks3)?)?; while let Some(x1867) = it1866.next() {
v_k__c323 = x1867;
__o.push(m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_k__c323)?, "text", Some(k(1)))?, None)?), 3)?);
} }
}
list(__o) }], &[])?), 3)?;
if ({ let c1868 = P::Int(2); let c1869 = P::Int(len(chk(&v_txt3)?)?); if le(&c1868, &c1869)? { let c1870 = P::Int(150); le(&c1869, &c1870)? } else { false } } && !(truthy(&(m_rx(glr(249), 1, &rd(&v_txt3)?)?))) && !(truthy(&(m_get_s(&(getitem(chk(&v_ks3)?, &P::Int(0))?), "list", None)?)))) {
v_h3 = { let __d = b_dict_copy(&(getitem(chk(&v_ks3)?, &P::Int(0))?))?; setitem_s(&__d, "text", rd(&v_txt3)?)?; __d };
v_lst = list(vec![]);
{ let mut it1871 = mkiter(&list(b_sorted(items(chk(&v_row)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?))?; while let Some(x1872) = it1871.next() {
v_c = x1872;
if is(chk(&v_c)?, &(getitem(chk(&v_txc)?, &P::Int(0))?)) {
let _ = m_append(chk(&v_lst)?, rd(&v_h3)?)?;
} else {
let _ = meth(chk(&v_lst)?, "extend", &[{ let mut __o: Vec<P> = Vec::new();
'l1873: {
{ let mut it1874 = mkiter(&getitem_s(chk(&v_c)?, "kids")?)?; while let Some(x1875) = it1874.next() {
v_k__c324 = x1875;
if eq(&(getitem_s(chk(&v_k__c324)?, "t")?), &(k(32)))? {
__o.push(rd(&v_k__c324)?);
}
} }
}
list(__o) }], &[])?;
}
} }
let _ = m_append(chk(&v_cuts)?, tup(vec![rd(&v_ri)?, rd(&v_lst)?]))?;
continue;
}
}
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "tabbox0")?))) && eq(chk(&v_ri)?, &(P::Int(0)))? && eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))? && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && eq(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "rs")?), &(P::Int(1)))? && truthy(&({ let mut __r = true;
'l1876: {
{ let mut it1877 = mkiter(&rd(&v_row)?)?; while let Some(x1878) = it1877.next() {
v_c__c325 = x1878;
if !(eq(&(getitem_s(chk(&v_c__c325)?, "rs")?), &(P::Int(1)))?) { __r = false; break 'l1876; }
} }
}
P::Bool(__r) }))) {
v__ks0 = { let mut __o: Vec<P> = Vec::new();
'l1879: {
{ let mut it1880 = mkiter(&getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "kids")?)?; while let Some(x1881) = it1880.next() {
v_k__c326 = x1881;
if !((eq(&(getitem_s(chk(&v_k__c326)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c326)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_k__c326)?);
}
} }
}
list(__o) };
if (eq(&(P::Int(len(chk(&v__ks0)?)?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(chk(&v__ks0)?, &P::Int(0))?), "t")?), &(k(6)))? && !(truthy(&(m_get_s(&(getitem(chk(&v__ks0)?, &P::Int(0))?), "list", None)?))) && !(truthy(&(m_get_s(&(getitem(chk(&v__ks0)?, &P::Int(0))?), "outline", None)?)))) {
v__t0 = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(&(getitem(chk(&v__ks0)?, &P::Int(0))?), "text", Some(k(1)))?, None)?), 3)?;
v__figtab = { let b1882x0 = { let mut __r = true;
'l1883: {
{ let mut it1884 = mkiter(&slice(chk(&v_rows)?, &P::Int(1), &P::None)?)?; while let Some(x1885) = it1884.next() {
v_r2__c327 = x1885;
{ let mut it1886 = mkiter(&rd(&v_r2__c327)?)?; while let Some(x1887) = it1886.next() {
v_c__c327 = x1887;
{ let mut it1888 = mkiter(&getitem_s(chk(&v_c__c327)?, "kids")?)?; while let Some(x1889) = it1888.next() {
v_k__c327 = x1889;
if !((eq(&(getitem_s(chk(&v_k__c327)?, "t")?), &(k(32)))? || (eq(&(getitem_s(chk(&v_k__c327)?, "t")?), &(k(6)))? && le(&(P::Int(len(&(m_strip(&(m_get_s(chk(&v_k__c327)?, "text", Some(k(1)))?), 3)?))?)), &(P::Int(12)))? && !(truthy(&(m_rx(glr(149), 1, &m_get_s(chk(&v_k__c327)?, "text", Some(k(1)))?)?)))))) { __r = false; break 'l1883; }
} }
} }
} }
}
P::Bool(__r) }; if truthy(&b1882x0) { let b1882x1 = { let mut __r = false;
'l1890: {
{ let mut it1891 = mkiter(&slice(chk(&v_rows)?, &P::Int(1), &P::None)?)?; while let Some(x1892) = it1891.next() {
v_r2__c328 = x1892;
{ let mut it1893 = mkiter(&rd(&v_r2__c328)?)?; while let Some(x1894) = it1893.next() {
v_c__c328 = x1894;
{ let mut it1895 = mkiter(&getitem_s(chk(&v_c__c328)?, "kids")?)?; while let Some(x1896) = it1895.next() {
v_k__c328 = x1896;
if eq(&(getitem_s(chk(&v_k__c328)?, "t")?), &(k(32)))? { __r = true; break 'l1890; }
} }
} }
} }
}
P::Bool(__r) }; if truthy(&b1882x1) { P::Bool(le(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1897: {
{ let mut it1898 = mkiter(&slice(chk(&v_rows)?, &P::Int(1), &P::None)?)?; while let Some(x1899) = it1898.next() {
v_r2__c329 = x1899;
{ let mut it1900 = mkiter(&rd(&v_r2__c329)?)?; while let Some(x1901) = it1900.next() {
v_c__c329 = x1901;
{ let mut it1902 = mkiter(&getitem_s(chk(&v_c__c329)?, "kids")?)?; while let Some(x1903) = it1902.next() {
v_k__c329 = x1903;
if (eq(&(getitem_s(chk(&v_k__c329)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_k__c329)?, "text", Some(k(1)))?), 3)?))) {
__o.push(P::Int(1));
}
} }
} }
} }
}
__o }, None)?), &(P::Int(2)))?) } else { b1882x1 } } else { b1882x0 } };
if (truthy(&(m_rx(glr(336), 0, &rd(&v__t0)?)?)) && le(&(P::Int(len(chk(&v__t0)?)?)), &(if !contains(&(k(190)), &(getitem(chk(&v__t0)?, &P::Int(0))?))? { P::Int(80) } else { P::Int(45) }))? && !(truthy(&(m_rx(glr(249), 1, &rd(&v__t0)?)?))) && !(truthy(chk(&v__figtab)?)) && !contains(&(k(191)), &(getitem(chk(&v__t0)?, &P::Int(0))?))? && !(truthy(&(m_rx(glr(167), 1, &rd(&v__t0)?)?))) && !(truthy(&(m_rx(glr(168), 1, &rd(&v__t0)?)?))) && !(contains(chk(&v__spn)?, chk(&v_ri)?)?)) {
v__k0 = b_dict_copy(&(getitem(chk(&v__ks0)?, &P::Int(0))?))?;
let a1904 = rd(&v__t0)?;
{ let __vv = a1904.clone(); setitem_s(chk(&v__k0)?, "text", __vv)?; }
let _ = m_append(chk(&v_cuts)?, tup(vec![rd(&v_ri)?, rd(&v__k0)?]))?;
let _ = k(192);
let _ = slice(chk(&v__t0)?, &P::None, &P::Int(60))?;
continue;
}
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "hwp3p")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(119)))? && ge(&(cget(&c_nc)?), &(P::Int(2)))? && eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))? && ge(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "cs")?), &(cget(&c_nc)?))? && eq(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "rs")?), &(P::Int(1)))? && lt(&(getitem(chk(&v__fwrun)?, &rd(&v_ri)?)?), &(P::Int(4)))? && !(contains(chk(&v__spn)?, chk(&v_ri)?)?) && !(truthy(&({ let mut __r = false;
'l1905: {
{ let mut it1906 = mkiter(&rd(&v_rows)?)?; while let Some(x1907) = it1906.next() {
v_r2__c330 = x1907;
{ let mut it1908 = mkiter(&rd(&v_r2__c330)?)?; while let Some(x1909) = it1908.next() {
v_c__c330 = x1909;
{ let mut it1910 = mkiter(&getitem_s(chk(&v_c__c330)?, "kids")?)?; while let Some(x1911) = it1910.next() {
v_k__c330 = x1911;
if eq(&(getitem_s(chk(&v_k__c330)?, "t")?), &(k(32)))? { __r = true; break 'l1905; }
} }
} }
} }
}
P::Bool(__r) })))) {
v__f3 = f__row_flat(getitem(chk(&v_full)?, &P::Int(0))?)?;
if (truthy(chk(&v__f3)?) && ge(&(P::Int(len(chk(&v__f3)?)?)), &(P::Int(3)))? && truthy(&({ let mut __r = true;
'l1912: {
{ let mut it1913 = mkiter(&rd(&v__f3)?)?; while let Some(x1914) = it1913.next() {
v_k__c331 = x1914;
if !(eq(&(getitem_s(chk(&v_k__c331)?, "t")?), &(k(6)))?) { __r = false; break 'l1912; }
} }
}
P::Bool(__r) })) && !(truthy(&({ let mut __r = false;
'l1915: {
{ let mut it1916 = mkiter(&rd(&v__f3)?)?; while let Some(x1917) = it1916.next() {
v_k__c332 = x1917;
if (truthy(&(m_get_s(chk(&v_k__c332)?, "outline", None)?)) || truthy(&(m_get_s(chk(&v_k__c332)?, "_tocref", None)?))) { __r = true; break 'l1915; }
} }
}
P::Bool(__r) }))) && ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1918: {
{ let mut it1919 = mkiter(&rd(&v__f3)?)?; while let Some(x1920) = it1919.next() {
v_k__c333 = x1920;
__o.push(P::Int(len(&(rx_sub(glr(31), &k(1), &m_get_s(chk(&v_k__c333)?, "text", Some(k(1)))?, None)?))?));
} }
}
__o }, None)?), &(P::Int(80)))? && !(truthy(&({ let mut __r = false;
'l1921: {
{ let mut it1922 = mkiter(&slice(chk(&v__f3)?, &P::None, &P::Int(1))?)?; while let Some(x1923) = it1922.next() {
v_k__c334 = x1923;
if truthy(&(m_get_s(chk(&v_k__c334)?, "list", None)?)) { __r = true; break 'l1921; }
} }
}
P::Bool(__r) }))) && !(truthy(&(m_rx(glr(169), 1, &m_strip(&({ let b1924x0 = m_get_s(&(getitem(chk(&v__f3)?, &P::Int(0))?), "text", None)?; if !truthy(&b1924x0) { k(1) } else { b1924x0 } }), 3)?)?)))) {
let _ = meth(chk(&v__frc)?, "add", &[rd(&v_ri)?], &[])?;
let _ = m_append(chk(&v_cuts)?, tup(vec![rd(&v_ri)?, { let mut __o: Vec<P> = Vec::new();
'l1925: {
{ let mut it1926 = mkiter(&rd(&v__f3)?)?; while let Some(x1927) = it1926.next() {
v_k__c335 = x1927;
__o.push({ let __d = b_dict_copy(chk(&v_k__c335)?)?; setitem_s(&__d, "_fwrow", P::Bool(true))?; __d });
} }
}
list(__o) }]))?;
let _ = k(193);
let _ = slice(&(m_get_s(&(getitem(chk(&v__f3)?, &P::Int(0))?), "text", Some(k(1)))?), &P::None, &P::Int(60))?;
let _ = P::Int(len(chk(&v__f3)?)?);
continue;
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "mastband")?))) && truthy(&({ let mut __r = true;
'l1928: {
{ let mut it1929 = mkiter(&slice(chk(&v_rows)?, &P::None, &rd(&v_ri)?)?)?; while let Some(x1930) = it1929.next() {
v_r2__c336 = x1930;
if !(!(truthy(&({ let mut __r = false;
'l1931: {
{ let mut it1932 = mkiter(&rd(&v_r2__c336)?)?; while let Some(x1933) = it1932.next() {
v_c__c337 = x1933;
if truthy(&(f__has_content(rd(&v_c__c337)?)?)) { __r = true; break 'l1931; }
} }
}
P::Bool(__r) })))) { __r = false; break 'l1928; }
} }
}
P::Bool(__r) })) && eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))? && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && ge(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "cs")?), &(cget(&c_nc)?))? && eq(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "rs")?), &(P::Int(1)))? && ge(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(3)))? && !(contains(chk(&v__spn)?, chk(&v_ri)?)?)) {
v__fl = f__row_flat(getitem(chk(&v_full)?, &P::Int(0))?)?;
if (truthy(chk(&v__fl)?) && ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1934: {
{ let mut it1935 = mkiter(&rd(&v__fl)?)?; while let Some(x1936) = it1935.next() {
v_k__c338 = x1936;
if eq(&(getitem_s(chk(&v_k__c338)?, "t")?), &(k(32)))? {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(1)))? && eq(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1937: {
{ let mut it1938 = mkiter(&rd(&v__fl)?)?; while let Some(x1939) = it1938.next() {
v_k__c339 = x1939;
if eq(&(getitem_s(chk(&v_k__c339)?, "t")?), &(k(6)))? {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(1)))? && eq(&(P::Int(len(chk(&v__fl)?)?)), &(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1940: {
{ let mut it1941 = mkiter(&rd(&v__fl)?)?; while let Some(x1942) = it1941.next() {
v_k__c340 = x1942;
if contains(&(k(194)), &(getitem_s(chk(&v_k__c340)?, "t")?))? {
__o.push(P::Int(1));
}
} }
}
__o }, None)?))?) {
v__pk = getitem(&({ let mut __o: Vec<P> = Vec::new();
'l1943: {
{ let mut it1944 = mkiter(&rd(&v__fl)?)?; while let Some(x1945) = it1944.next() {
v_k__c341 = x1945;
if eq(&(getitem_s(chk(&v_k__c341)?, "t")?), &(k(6)))? {
__o.push(rd(&v_k__c341)?);
}
} }
}
list(__o) }), &P::Int(0))?;
v__pt = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v__pk)?, "text", Some(k(1)))?, None)?), 3)?;
if ({ let c1946 = P::Int(2); let c1947 = P::Int(len(&(rx_sub(glr(31), &k(1), &rd(&v__pt)?, None)?))?); if le(&c1946, &c1947)? { let c1948 = P::Int(12); le(&c1947, &c1948)? } else { false } } && !(truthy(&(m_rx(glr(249), 1, &rd(&v__pt)?)?))) && !(truthy(&(m_get_s(chk(&v__pk)?, "list", None)?))) && !(truthy(&(m_rx(glr(170), 1, &rd(&v__pt)?)?))) && truthy(&(m_rx(glr(172), 1, &if truthy(&(m_rx(glr(171), 1, &rd(&v__pt)?)?)) { rx_sub(glr(31), &k(1), &rd(&v__pt)?, None)? } else { rd(&v__pt)? })?))) {
v__pk2 = { let __d = b_dict_copy(chk(&v__pk)?)?; setitem_s(&__d, "text", rd(&v__pt)?)?; __d };
let _ = meth(chk(&v__pk2)?, "pop", &[k(16), P::None], &[])?;
let _ = m_append(chk(&v_cuts)?, tup(vec![rd(&v_ri)?, { let mut __o: Vec<P> = Vec::new();
'l1949: {
{ let mut it1950 = mkiter(&rd(&v__fl)?)?; while let Some(x1951) = it1950.next() {
v_k__c342 = x1951;
__o.push(if is(chk(&v_k__c342)?, chk(&v__pk)?) { { let __d = b_dict_copy(chk(&v_k__c342)?)?; setitem_s(&__d, "text", rd(&v__pt)?)?; setitem_s(&__d, "_mast", P::Bool(true))?; __d } } else { rd(&v_k__c342)? });
} }
}
list(__o) }]))?;
let _ = k(195);
let _ = slice(chk(&v__pt)?, &P::None, &P::Int(40))?;
continue;
}
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "hwfullrow")?))) && (eq(&(getitem(glr(265), &P::Int(0))?), &(k(119)))? || (eq(&(getitem(glr(265), &P::Int(0))?), &(k(25)))? && truthy(&(P::Bool(hconv(&(P::None), "hwxfullrow")?))))) && ge(&(cget(&c_nc)?), &(P::Int(2)))? && eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))? && ge(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "cs")?), &(cget(&c_nc)?))? && eq(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "rs")?), &(P::Int(1)))? && lt(&(getitem(chk(&v__fwrun)?, &rd(&v_ri)?)?), &(P::Int(4)))? && lt(chk(&v_ri)?, &(sub(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(1)))?))? && !(contains(chk(&v__spn)?, chk(&v_ri)?)?)) {
v__fk = { let mut __o: Vec<P> = Vec::new();
'l1952: {
{ let mut it1953 = mkiter(&getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "kids")?)?; while let Some(x1954) = it1953.next() {
v_k__c343 = x1954;
if !((eq(&(getitem_s(chk(&v_k__c343)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c343)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_k__c343)?);
}
} }
}
list(__o) };
if (eq(&(P::Int(len(chk(&v__fk)?)?)), &(P::Int(1)))? && truthy(&({ let mut __r = true;
'l1955: {
{ let mut it1956 = mkiter(&rd(&v__fk)?)?; while let Some(x1957) = it1956.next() {
v_k__c344 = x1957;
if !(eq(&(getitem_s(chk(&v_k__c344)?, "t")?), &(k(6)))?) { __r = false; break 'l1955; }
} }
}
P::Bool(__r) })) && !(truthy(&(m_get_s(&(getitem(chk(&v__fk)?, &P::Int(0))?), "list", None)?))) && !(truthy(&({ let mut __r = false;
'l1958: {
{ let mut it1959 = mkiter(&rd(&v__fk)?)?; while let Some(x1960) = it1959.next() {
v_k__c345 = x1960;
if (truthy(&(m_get_s(chk(&v_k__c345)?, "outline", None)?)) || truthy(&(m_get_s(chk(&v_k__c345)?, "_tocref", None)?)) || truthy(&(m_rx(glr(335), 1, &{ let b1961x0 = m_get_s(&({ let b1962x0 = m_get_s(chk(&v_k__c345)?, "pinfo", None)?; if !truthy(&b1962x0) { dict_from(vec![])? } else { b1962x0 } }), "style_name", None)?; if !truthy(&b1961x0) { k(1) } else { b1961x0 } })?))) { __r = true; break 'l1958; }
} }
}
P::Bool(__r) }))) && ge(&(P::Int(len(&(rx_sub(glr(31), &k(1), &meth(&(k(1)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l1963: {
{ let mut it1964 = mkiter(&rd(&v__fk)?)?; while let Some(x1965) = it1964.next() {
v_k__c346 = x1965;
__o.push(m_get_s(chk(&v_k__c346)?, "text", Some(k(1)))?);
} }
}
list(__o) }], &[])?, None)?))?)), &(P::Int(4)))? && (!(truthy(&(m_rx(glr(173), 0, &m_get_s(&(getitem(chk(&v__fk)?, &P::Int(0))?), "text", Some(k(1)))?)?))) || (eq(&(getitem(glr(265), &P::Int(0))?), &(k(119)))? && truthy(&(P::Bool(hconv(&(P::None), "hwfwlongnum")?))) && ge(&(P::Int(len(&(rx_sub(glr(31), &k(1), &m_get_s(&(getitem(chk(&v__fk)?, &P::Int(0))?), "text", Some(k(1)))?, None)?))?)), &(P::Int(60)))? && truthy(&(m_rx(glr(249), 1, &m_strip(&(m_get_s(&(getitem(chk(&v__fk)?, &P::Int(0))?), "text", Some(k(1)))?), 3)?)?)))) && !(truthy(&(m_rx(glr(174), 0, &m_get_s(&(getitem(chk(&v__fk)?, &P::Int(0))?), "text", Some(k(1)))?)?)))) {
v__ft0 = m_get_s(&(getitem(chk(&v__fk)?, &P::Int(0))?), "text", Some(k(1)))?;
v__rcut = { let mut __o: Vec<P> = Vec::new();
'l1966: {
{ let mut it1967 = mkiter(&rd(&v_cuts)?)?; while let Some(x1968) = it1967.next() {
let u1969 = unpack(&x1968, 2)?;
v_c0__c347 = u1969[0].clone();
v__k__c347 = u1969[1].clone();
__o.push(rd(&v_c0__c347)?);
} }
}
set_from(__o)? };
v__ftitle = { let b1970x0 = P::Bool(eq(&(getitem(glr(265), &P::Int(0))?), &(k(25)))?); if truthy(&b1970x0) { let b1970x1 = P::Bool(hconv(&(P::None), "hwxfwtitle")?); if truthy(&b1970x1) { let b1970x2 = P::Bool(gt(chk(&v_ri)?, &(P::Int(0)))?); if truthy(&b1970x2) { let b1970x3 = { let b1971x0 = { let mut __r = true;
'l1972: {
{ let mut it1973 = mkiter(&slice(chk(&v_rows)?, &P::None, &rd(&v_ri)?)?)?; let mut cn1975: i64 = 0; while let Some(x1974) = it1973.next() {
v_j__c348 = P::Int(cn1975);
v_r2__c348 = x1974;
cn1975 += 1;
if !((eq(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1976: {
{ let mut it1977 = mkiter(&rd(&v_r2__c348)?)?; while let Some(x1978) = it1977.next() {
v_c__c349 = x1978;
if truthy(&(f__has_content(rd(&v_c__c349)?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(0)))? || (eq(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1979: {
{ let mut it1980 = mkiter(&rd(&v_r2__c348)?)?; while let Some(x1981) = it1980.next() {
v_c__c350 = x1981;
if truthy(&(f__has_content(rd(&v_c__c350)?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(1)))? && !(truthy(&({ let mut __r = false;
'l1982: {
{ let mut it1983 = mkiter(&rd(&v_r2__c348)?)?; while let Some(x1984) = it1983.next() {
v_c__c351 = x1984;
if (ge(&(getitem_s(chk(&v_c__c351)?, "cs")?), &(cget(&c_nc)?))? && truthy(&(f__has_content(rd(&v_c__c351)?)?))) { __r = true; break 'l1982; }
} }
}
P::Bool(__r) })))))) { __r = false; break 'l1972; }
} }
}
P::Bool(__r) }; if !truthy(&b1971x0) { { let b1985x0 = P::Bool(!(truthy(&({ let mut __r = false;
'l1986: {
{ let mut it1987 = mkiter(&getitem(chk(&v_rows)?, &sub(chk(&v_ri)?, &(P::Int(1)))?)?)?; while let Some(x1988) = it1987.next() {
v_c__c352 = x1988;
if truthy(&(f__has_content(rd(&v_c__c352)?)?)) { __r = true; break 'l1986; }
} }
}
P::Bool(__r) })))); if truthy(&b1985x0) { { let mut __r = false;
'l1989: {
{ let mut it1990 = mkiter(&slice(chk(&v_rows)?, &P::None, &rd(&v_ri)?)?)?; while let Some(x1991) = it1990.next() {
v_r2__c353 = x1991;
if ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l1992: {
{ let mut it1993 = mkiter(&rd(&v_r2__c353)?)?; while let Some(x1994) = it1993.next() {
v_c__c354 = x1994;
if truthy(&(f__has_content(rd(&v_c__c354)?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(2)))? { __r = true; break 'l1989; }
} }
}
P::Bool(__r) } } else { b1985x0 } } } else { b1971x0 } }; if truthy(&b1970x3) { let b1970x4 = { let mut __r = false;
'l1995: {
{ let mut it1996 = mkiter(&slice(chk(&v_rows)?, &add(chk(&v_ri)?, &(P::Int(1)))?, &P::None)?)?; while let Some(x1997) = it1996.next() {
v_r2__c355 = x1997;
{ let mut it1998 = mkiter(&rd(&v_r2__c355)?)?; while let Some(x1999) = it1998.next() {
v_c__c355 = x1999;
if truthy(&(f__has_content(rd(&v_c__c355)?)?)) { __r = true; break 'l1995; }
} }
} }
}
P::Bool(__r) }; if truthy(&b1970x4) { let b1970x5 = f__hwx_firsttitle(rd(&v__ft0)?)?; if truthy(&b1970x5) { let b1970x6 = P::Bool(!((truthy(&(P::Bool(hconv(&(P::None), "tabshade")?))) && truthy(&(f__shade_banner(rd(&v_rows)?, rd(&v_ri)?, getitem(chk(&v_full)?, &P::Int(0))?, getitem(chk(&v__fk)?, &P::Int(0))?, cget(&c_nc)?)?))))); if truthy(&b1970x6) { P::Bool(!((truthy(&(P::Bool(hconv(&(P::None), "tabboldband")?))) && truthy(&(f__bold_band(rd(&v_rows)?, rd(&v_ri)?, getitem(chk(&v_full)?, &P::Int(0))?, getitem(chk(&v__fk)?, &P::Int(0))?, cget(&c_nc)?)?))))) } else { b1970x6 } } else { b1970x5 } } else { b1970x4 } } else { b1970x3 } } else { b1970x2 } } else { b1970x1 } } else { b1970x0 } };
if (eq(&(getitem(glr(265), &P::Int(0))?), &(k(25)))? && truthy(&(P::Bool(hconv(&(P::None), "hwxfwcat")?))) && gt(chk(&v_ri)?, &(P::Int(0)))? && truthy(&(f__hwx_catrow(rd(&v__ft0)?)?))) {
v__pr = { let mut __o: Vec<P> = Vec::new();
'l2000: {
{ let mut it2001 = mkiter(&slice(chk(&v_rows)?, &P::None, &rd(&v_ri)?)?)?; while let Some(x2002) = it2001.next() {
v_r2__c356 = x2002;
if truthy(&({ let mut __r = false;
'l2003: {
{ let mut it2004 = mkiter(&rd(&v_r2__c356)?)?; while let Some(x2005) = it2004.next() {
v_c__c357 = x2005;
if truthy(&(f__has_content(rd(&v_c__c357)?)?)) { __r = true; break 'l2003; }
} }
}
P::Bool(__r) })) {
__o.push(rd(&v_r2__c356)?);
}
} }
}
list(__o) };
v__nx = { let mut __o: Vec<P> = Vec::new();
'l2006: {
{ let mut it2007 = mkiter(&slice(chk(&v_rows)?, &add(chk(&v_ri)?, &(P::Int(1)))?, &P::None)?)?; while let Some(x2008) = it2007.next() {
v_r2__c358 = x2008;
if truthy(&({ let mut __r = false;
'l2009: {
{ let mut it2010 = mkiter(&rd(&v_r2__c358)?)?; while let Some(x2011) = it2010.next() {
v_c__c359 = x2011;
if truthy(&(f__has_content(rd(&v_c__c359)?)?)) { __r = true; break 'l2009; }
} }
}
P::Bool(__r) })) {
__o.push(rd(&v_r2__c358)?);
}
} }
}
list(__o) };
v__dat = { let c_nc = c_nc.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_r2 = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_c__c360 = P::Unb;
Ok({ let b2012x0 = P::Bool(ge(&(P::Int(len(&v_r2)?)), &(P::Int(2)))?); if truthy(&b2012x0) { P::Bool(!(truthy(&({ let mut __r = false;
'l2013: {
{ let mut it2014 = mkiter(&v_r2.clone())?; while let Some(x2015) = it2014.next() {
v_c__c360 = x2015;
if ge(&(getitem_s(chk(&v_c__c360)?, "cs")?), &(cget(&c_nc)?))? { __r = true; break 'l2013; }
} }
}
P::Bool(__r) })))) } else { b2012x0 } })
})) };
if (truthy(chk(&v__pr)?) && truthy(chk(&v__nx)?) && truthy(&(call(&rd(&v__dat)?, &[getitem(chk(&v__pr)?, &P::Int(-1))?])?)) && truthy(&(call(&rd(&v__dat)?, &[getitem(chk(&v__nx)?, &P::Int(0))?])?)) && eq(&({ let mut __o: Vec<P> = Vec::new();
'l2016: {
{ let mut it2017 = mkiter(&getitem(chk(&v__pr)?, &P::Int(-1))?)?; while let Some(x2018) = it2017.next() {
v_c__c361 = x2018;
__o.push(tup(vec![getitem_s(chk(&v_c__c361)?, "c")?, getitem_s(chk(&v_c__c361)?, "cs")?]));
} }
}
list(__o) }), &({ let mut __o: Vec<P> = Vec::new();
'l2019: {
{ let mut it2020 = mkiter(&getitem(chk(&v__nx)?, &P::Int(0))?)?; while let Some(x2021) = it2020.next() {
v_c__c362 = x2021;
__o.push(tup(vec![getitem_s(chk(&v_c__c362)?, "c")?, getitem_s(chk(&v_c__c362)?, "cs")?]));
} }
}
list(__o) }))?) {
let _ = k(196);
let _ = slice(chk(&v__ft0)?, &P::None, &P::Int(40))?;
continue;
}
}
if truthy(chk(&v__ftitle)?) {
if truthy(&(f__hwx_bandlabel(rd(&v__ft0)?)?)) {
let _ = k(197);
let _ = slice(chk(&v__ft0)?, &P::None, &P::Int(40))?;
}
} else {
if (eq(&(getitem(glr(265), &P::Int(0))?), &(k(25)))? && truthy(&(P::Bool(hconv(&(P::None), "hwxfwband")?))) && gt(chk(&v_ri)?, &(P::Int(0)))? && truthy(&(f__hwx_bandlabel(rd(&v__ft0)?)?))) {
let _ = k(198);
let _ = slice(chk(&v__ft0)?, &P::None, &P::Int(40))?;
continue;
}
}
let _ = meth(chk(&v__frc)?, "add", &[rd(&v_ri)?], &[])?;
let _ = m_append(chk(&v_cuts)?, tup(vec![rd(&v_ri)?, { let mut __o: Vec<P> = Vec::new();
'l2022: {
{ let mut it2023 = mkiter(&rd(&v__fk)?)?; while let Some(x2024) = it2023.next() {
v_k__c363 = x2024;
__o.push({ let __d = b_dict_copy(chk(&v_k__c363)?)?; setitem_s(&__d, "_fwrow", P::Bool(true))?; __d });
} }
}
list(__o) }]))?;
continue;
}
}
v__part = { let b2025x0 = P::Bool(hconv(&(P::None), "tabpart")?); if truthy(&b2025x0) { let b2025x1 = P::Bool(eq(chk(&v_ri)?, &(P::Int(0)))?); if truthy(&b2025x1) { let b2025x2 = P::Bool(eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))?); if truthy(&b2025x2) { let b2025x3 = P::Bool(lt(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "cs")?), &(cget(&c_nc)?))?); if truthy(&b2025x3) { let b2025x4 = m_get_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "shade", None)?; if truthy(&b2025x4) { let b2025x5 = P::Bool(eq(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "c")?), &(b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2026: {
{ let mut it2027 = mkiter(&rd(&v_row)?)?; while let Some(x2028) = it2027.next() {
v_c__c364 = x2028;
__o.push(getitem_s(chk(&v_c__c364)?, "c")?);
} }
}
__o }, None, None, false)?))?); if truthy(&b2025x5) { let b2025x6 = { let mut __r = true;
'l2029: {
{ let mut it2030 = mkiter(&rd(&v_row)?)?; while let Some(x2031) = it2030.next() {
v_c__c365 = x2031;
if !(truthy(&(m_get_s(chk(&v_c__c365)?, "shade", None)?))) { __r = false; break 'l2029; }
} }
}
P::Bool(__r) }; if truthy(&b2025x6) { P::Bool(contains(&(k(131)), &(getitem(glr(265), &P::Int(0))?))?) } else { b2025x6 } } else { b2025x5 } } else { b2025x4 } } else { b2025x3 } } else { b2025x2 } } else { b2025x1 } } else { b2025x0 } };
v__relax = { let b2032x0 = P::Bool(eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))?); if truthy(&b2032x0) { let b2032x1 = P::Bool(hconv(&(P::None), "tabboldband")?); if truthy(&b2032x1) { let b2032x2 = P::Bool(contains(&(k(120)), &(getitem(glr(265), &P::Int(0))?))?); if truthy(&b2032x2) { let b2032x3 = P::Bool(lt(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "cs")?), &(cget(&c_nc)?))?); if truthy(&b2032x3) { let b2032x4 = P::Bool(ge(&(add(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "cs")?), &(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2033: {
{ let mut it2034 = mkiter(&rd(&v_row)?)?; while let Some(x2035) = it2034.next() {
v_c__c366 = x2035;
if !is(chk(&v_c__c366)?, &(getitem(chk(&v_full)?, &P::Int(0))?)) {
__o.push(getitem_s(chk(&v_c__c366)?, "cs")?);
}
} }
}
__o }, None)?))?), &(cget(&c_nc)?))?); if truthy(&b2032x4) { let b2032x5 = { let mut __r = true;
'l2036: {
{ let mut it2037 = mkiter(&rd(&v_row)?)?; while let Some(x2038) = it2037.next() {
v_c__c367 = x2038;
if !(eq(&(getitem_s(chk(&v_c__c367)?, "rs")?), &(P::Int(1)))?) { __r = false; break 'l2036; }
} }
}
P::Bool(__r) }; if truthy(&b2032x5) { P::Bool(eq(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "c")?), &(b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2039: {
{ let mut it2040 = mkiter(&rd(&v_row)?)?; while let Some(x2041) = it2040.next() {
v_c__c368 = x2041;
__o.push(getitem_s(chk(&v_c__c368)?, "c")?);
} }
}
__o }, None, None, false)?))?) } else { b2032x5 } } else { b2032x4 } } else { b2032x3 } } else { b2032x2 } } else { b2032x1 } } else { b2032x0 } };
if (!eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))? || (lt(&(cget(&c_nc)?), &(P::Int(2)))? && !(truthy(&(m_get_s(chk(&v_b)?, "_nc_ok", None)?)))) || (lt(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "cs")?), &(cget(&c_nc)?))? && !(truthy(chk(&v__part)?)) && !(truthy(chk(&v__relax)?))) || !eq(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "rs")?), &(P::Int(1)))?) {
continue;
}
v_ks = { let mut __o: Vec<P> = Vec::new();
'l2042: {
{ let mut it2043 = mkiter(&getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "kids")?)?; while let Some(x2044) = it2043.next() {
v_k__c369 = x2044;
if !((eq(&(getitem_s(chk(&v_k__c369)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c369)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_k__c369)?);
}
} }
}
list(__o) };
if (!eq(&(P::Int(len(chk(&v_ks)?)?)), &(P::Int(1)))? || !eq(&(getitem_s(&(getitem(chk(&v_ks)?, &P::Int(0))?), "t")?), &(k(6)))?) {
continue;
}
v_k = getitem(chk(&v_ks)?, &P::Int(0))?;
if (truthy(chk(&v__relax)?) && lt(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "cs")?), &(cget(&c_nc)?))? && !(truthy(chk(&v__part)?)) && !((truthy(&(P::Bool(hconv(&(P::None), "tabboldband")?))) && truthy(&(f__bold_band(rd(&v_rows)?, rd(&v_ri)?, getitem(chk(&v_full)?, &P::Int(0))?, rd(&v_k)?, cget(&c_nc)?)?))))) {
continue;
}
v_txt = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_k)?, "text", Some(k(1)))?, None)?), 3)?;
if !((truthy(&(m_get_s(chk(&v_k)?, "outline", None)?)) || truthy(&(m_get_s(chk(&v_k)?, "_tocref", None)?)) || truthy(&(m_rx(glr(335), 1, &{ let b2045x0 = m_get_s(&({ let b2046x0 = m_get_s(chk(&v_k)?, "pinfo", None)?; if !truthy(&b2046x0) { dict_from(vec![])? } else { b2046x0 } }), "style_name", None)?; if !truthy(&b2045x0) { k(1) } else { b2045x0 } })?)))) {
if (!((truthy(&(P::Bool(hconv(&(P::None), "tabshade")?))) && truthy(&(f__shade_banner(rd(&v_rows)?, rd(&v_ri)?, getitem(chk(&v_full)?, &P::Int(0))?, rd(&v_k)?, cget(&c_nc)?)?)))) && !((truthy(&(P::Bool(hconv(&(P::None), "tabboldband")?))) && truthy(&(f__bold_band(rd(&v_rows)?, rd(&v_ri)?, getitem(chk(&v_full)?, &P::Int(0))?, rd(&v_k)?, cget(&c_nc)?)?))))) {
continue;
}
}
if (truthy(chk(&v__part)?) && truthy(&(m_startswith(&(m_strip(chk(&v_txt)?, 2)?), &k(9), false)?))) {
continue;
}
v__bhend = { let b2047x0 = P::Bool(hconv(&(P::None), "bandhead")?); if truthy(&b2047x0) { let b2047x1 = P::Bool(eq(chk(&v_ri)?, &(P::Int(0)))?); if truthy(&b2047x1) { let b2047x2 = m_startswith(chk(&v_txt)?, &k(199), false)?; if truthy(&b2047x2) { let b2047x3 = P::Bool(!(truthy(&(m_rx(glr(249), 1, &slice(chk(&v_txt)?, &P::None, &P::Int(-1))?)?)))); if truthy(&b2047x3) { let b2047x4 = P::Bool(ge(&(P::Int(len(&(meth(chk(&v_txt)?, "split", &[], &[])?))?)), &(P::Int(3)))?); if truthy(&b2047x4) { let b2047x5 = P::Bool(!((truthy(&(m_get_s(chk(&v_k)?, "outline", None)?)) || truthy(&(m_rx(glr(335), 1, &{ let b2048x0 = m_get_s(&({ let b2049x0 = m_get_s(chk(&v_k)?, "pinfo", None)?; if !truthy(&b2049x0) { dict_from(vec![])? } else { b2049x0 } }), "style_name", None)?; if !truthy(&b2048x0) { k(1) } else { b2048x0 } })?))))); if truthy(&b2047x5) { P::Bool(!(truthy(&({ let mut __r = false;
'l2050: {
{ let mut it2051 = mkiter(&rd(&v_out)?)?; while let Some(x2052) = it2051.next() {
v_x__c370 = x2052;
if (!contains(&(k(83)), &(getitem_s(chk(&v_x__c370)?, "t")?))? || (eq(&(getitem_s(chk(&v_x__c370)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_x__c370)?, "text", Some(k(1)))?), 3)?)) && !contains(&(k(200)), &(m_get_s(chk(&v_x__c370)?, "role", None)?))?)) { __r = true; break 'l2050; }
} }
}
P::Bool(__r) })))) } else { b2047x5 } } else { b2047x4 } } else { b2047x3 } } else { b2047x2 } } else { b2047x1 } } else { b2047x0 } };
if (gt(&(P::Int(len(chk(&v_txt)?)?)), &(P::Int(150)))? || lt(&(P::Int(len(chk(&v_txt)?)?)), &(P::Int(2)))? || (truthy(&(m_rx(glr(249), 1, &rd(&v_txt)?)?)) && !(truthy(chk(&v__bhend)?))) || (truthy(&(m_get_s(chk(&v_k)?, "list", None)?)) && !(truthy(&(P::Bool(hconv(&(P::None), "tabheadnum")?)))))) {
continue;
}
if contains(chk(&v__spn)?, chk(&v_ri)?)? {
continue;
}
v_kk = b_dict_copy(chk(&v_k)?)?;
if truthy(chk(&v__bhend)?) {
let a2053 = P::Bool(true);
{ let __vv = a2053.clone(); setitem_s(chk(&v_kk)?, "_bnd", __vv)?; }
}
if (eq(chk(&v_ri)?, &(P::Int(0)))? && !((truthy(&(m_get_s(chk(&v_k)?, "outline", None)?)) || truthy(&(m_get_s(chk(&v_k)?, "_tocref", None)?)) || truthy(&(m_rx(glr(335), 1, &{ let b2054x0 = m_get_s(&({ let b2055x0 = m_get_s(chk(&v_k)?, "pinfo", None)?; if !truthy(&b2055x0) { dict_from(vec![])? } else { b2055x0 } }), "style_name", None)?; if !truthy(&b2054x0) { k(1) } else { b2054x0 } })?))))) {
if truthy(&(P::Bool(hconv(&(P::None), "tabpart")?))) {
let a2056 = P::Bool(true);
{ let __vv = a2056.clone(); setitem_s(chk(&v_kk)?, "_banner", __vv)?; }
}
let a2057 = P::Bool(true);
{ let __vv = a2057.clone(); setitem_s(chk(&v_kk)?, "_shcut", __vv)?; }
if (truthy(&(P::Bool(hconv(&(P::None), "tabdark")?))) && !(truthy(&(m_get_s(&({ let b2058x0 = m_get_s(chk(&v_k)?, "style", None)?; if !truthy(&b2058x0) { dict_from(vec![])? } else { b2058x0 } }), "bold", None)?)))) {
let a2060 = { let __d = b_dict_copy(&({ let b2059x0 = m_get_s(chk(&v_k)?, "style", None)?; if !truthy(&b2059x0) { dict_from(vec![])? } else { b2059x0 } }))?; setitem_s(&__d, "bold", P::Bool(true))?; __d };
{ let __vv = a2060.clone(); setitem_s(chk(&v_kk)?, "style", __vv)?; }
}
}
if (truthy(&(m_get_s(chk(&v_k)?, "list", None)?)) && truthy(&(m_get_s(&(getitem_s(chk(&v_k)?, "list")?), "marker", None)?))) {
let _ = meth(chk(&v_kk)?, "pop", &[k(15), P::None], &[])?;
let a2061 = P::Bool(true);
{ let __vv = a2061.clone(); setitem_s(chk(&v_kk)?, "_num", __vv)?; }
}
let _ = m_append(chk(&v_cuts)?, tup(vec![rd(&v_ri)?, rd(&v_kk)?]))?;
} }
if !(truthy(chk(&v_cuts)?)) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_last = P::Int(0);
v_numcut = { let b2062x0 = P::Bool(hconv(&(P::None), "tabheadnum")?); if truthy(&b2062x0) { { let mut __r = false;
'l2063: {
{ let mut it2064 = mkiter(&rd(&v_cuts)?)?; while let Some(x2065) = it2064.next() {
let u2066 = unpack(&x2065, 2)?;
v_ri0__c371 = u2066[0].clone();
v_k0__c371 = u2066[1].clone();
if ((truthy(&(P::Bool(b_isinstance(chk(&v_k0__c371)?, &(P::Type(Ty::List)))?))) && !contains(chk(&v__frc)?, chk(&v_ri0__c371)?)?) || (truthy(&(P::Bool(b_isinstance(chk(&v_k0__c371)?, &(P::Type(Ty::Dict)))?))) && truthy(&(m_get_s(chk(&v_k0__c371)?, "_num", None)?)))) { __r = true; break 'l2063; }
} }
}
P::Bool(__r) } } else { b2062x0 } };
{ let mut it2067 = mkiter(&add(chk(&v_cuts)?, &(list(vec![tup(vec![P::Int(len(chk(&v_rows)?)?), P::None])])))?)?; while let Some(x2068) = it2067.next() {
let u2069 = unpack(&x2068, 2)?;
v_ri = u2069[0].clone();
v_k = u2069[1].clone();
v_seg = { let mut __o: Vec<P> = Vec::new();
'l2070: {
{ let mut it2071 = mkiter(&slice(chk(&v_rows)?, &rd(&v_last)?, &rd(&v_ri)?)?)?; while let Some(x2072) = it2071.next() {
v_r__c372 = x2072;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l2073: {
{ let mut it2074 = mkiter(&rd(&v_r__c372)?)?; while let Some(x2075) = it2074.next() {
v_c__c373 = x2075;
__o.push({ let __d = b_dict_copy(chk(&v_c__c373)?)?; setitem_s(&__d, "r", sub(&(getitem_s(chk(&v_c__c373)?, "r")?), chk(&v_last)?)?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) };
if (truthy(&(P::Bool(hconv(&(P::None), "tabedge25")?))) && truthy(chk(&v_cuts)?) && truthy(chk(&v_seg)?)) {
v_seg = f__edge_trim(rd(&v_seg)?, P::Bool(gt(chk(&v_last)?, &(P::Int(0)))?), P::Bool(!is_none(chk(&v_k)?)), P::Bool(hconv(&(P::None), "tabedge25e")?))?;
}
if (truthy(chk(&v_seg)?) && truthy(&(P::Bool(hconv(&(P::None), "hwxtailfw")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(25)))?) {
v_seg = { let mut __o: Vec<P> = Vec::new();
'l2076: {
{ let mut it2077 = mkiter(&rd(&v_seg)?)?; while let Some(x2078) = it2077.next() {
v_r__c374 = x2078;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l2079: {
{ let mut it2080 = mkiter(&rd(&v_r__c374)?)?; while let Some(x2081) = it2080.next() {
v_c__c375 = x2081;
__o.push(if (gt(&(add(&(getitem_s(chk(&v_c__c375)?, "r")?), &(m_get_s(chk(&v_c__c375)?, "rs", Some(P::Int(1)))?))?), &(P::Int(len(chk(&v_seg)?)?)))? && gt(&(P::Int(len(chk(&v_seg)?)?)), &(getitem_s(chk(&v_c__c375)?, "r")?))?) { { let __d = b_dict_copy(chk(&v_c__c375)?)?; setitem_s(&__d, "rs", sub(&(P::Int(len(chk(&v_seg)?)?)), &(getitem_s(chk(&v_c__c375)?, "r")?))?)?; __d } } else { rd(&v_c__c375)? });
} }
}
list(__o) });
} }
}
list(__o) };
}
if (truthy(chk(&v_seg)?) && truthy(&({ let mut __r = false;
'l2082: {
{ let mut it2083 = mkiter(&rd(&v_seg)?)?; while let Some(x2084) = it2083.next() {
v_r__c376 = x2084;
{ let mut it2085 = mkiter(&rd(&v_r__c376)?)?; while let Some(x2086) = it2085.next() {
v_c__c376 = x2086;
if truthy(&(f__has_content(rd(&v_c__c376)?)?)) { __r = true; break 'l2082; }
} }
} }
}
P::Bool(__r) }))) {
v__kg = { let b2087x0 = P::Bool(hconv(&(P::None), "keepgrid25")?); if truthy(&b2087x0) { P::Bool(contains(&(k(201)), &(getitem(glr(265), &P::Int(0))?))?) } else { b2087x0 } };
let a2088 = f__compact_cols(rd(&v_seg)?, rd(&v__kg)?)?;
let u2089 = unpack(&a2088.clone(), 2)?;
v_seg = u2089[0].clone();
v_nc2 = u2089[1].clone();
v_nt = { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", rd(&v_seg)?)?; setitem_s(&__d, "ncols", { let b2090x0 = rd(&v_nc2)?; if !truthy(&b2090x0) { m_get_s(chk(&v_b)?, "ncols", None)? } else { b2090x0 } })?; dict_merge(&__d, &if truthy(chk(&v__kg)?) { dict_from(vec![(k(202), P::Bool(true))])? } else { dict_from(vec![])? })?; __d };
if (eq(chk(&v_last)?, &(P::Int(1)))? && eq(&(P::Int(len(chk(&v_seg)?)?)), &(P::Int(1)))? && truthy(chk(&v_cuts)?) && truthy(&(P::Bool(b_isinstance(&(getitem(&(getitem(chk(&v_cuts)?, &P::Int(0))?), &P::Int(1))?), &(P::Type(Ty::Dict)))?))) && truthy(&(m_get_s(&(getitem(&(getitem(chk(&v_cuts)?, &P::Int(0))?), &P::Int(1))?), "_shcut", None)?))) {
let _ = m_append(chk(&v_out)?, rd(&v_nt)?)?;
let _ = meth(&(getitem(&(getitem(chk(&v_cuts)?, &P::Int(0))?), &P::Int(1))?), "pop", &[k(203), P::None], &[])?;
} else {
let _ = meth(chk(&v_out)?, "extend", &[if (truthy(chk(&v_numcut)?) || truthy(&(P::Bool(hconv(&(P::None), "tabheadseg")?)))) { f_degen_tables(list(vec![rd(&v_nt)?]), P::Bool(false))? } else { list(vec![rd(&v_nt)?]) }], &[])?;
}
}
if !is_none(chk(&v_k)?) {
if truthy(&(P::Bool(b_isinstance(chk(&v_k)?, &(P::Type(Ty::List)))?))) {
let _ = k(204);
let _ = slice(&(m_get_s(&(getitem(chk(&v_k)?, &P::Int(0))?), "text", Some(k(1)))?), &P::None, &P::Int(80))?;
let _ = meth(chk(&v_out)?, "extend", &[rd(&v_k)?], &[])?;
v_last = add(chk(&v_ri)?, &(P::Int(1)))?;
continue;
}
let _ = k(205);
let _ = slice(&(m_get_s(chk(&v_k)?, "text", Some(k(1)))?), &P::None, &P::Int(80))?;
let _ = m_append(chk(&v_out)?, rd(&v_k)?)?;
}
v_last = add(chk(&v_ri)?, &(P::Int(1)))?;
} }
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__row_flat(mut v_cell: P) -> R<P> {
let mut v_k = P::Unb;
let mut v_out = P::Unb;
let mut v_sub = P::Unb;
v_out = list(vec![]);
{ let mut it2091 = mkiter(&m_get_s(&v_cell, "kids", Some(list(vec![])))?)?; while let Some(x2092) = it2091.next() {
v_k = x2092;
if eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(6)))? {
if truthy(&(m_strip(&(m_get_s(chk(&v_k)?, "text", Some(k(1)))?), 3)?)) {
let _ = m_append(chk(&v_out)?, rd(&v_k)?)?;
}
} else {
if eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(32)))? {
let _ = m_append(chk(&v_out)?, rd(&v_k)?)?;
} else {
if eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(20)))? {
v_sub = f__row_flat(dict_from(vec![(k(66), getitem_s(chk(&v_k)?, "kids")?)])?)?;
if is_none(chk(&v_sub)?) {
return Ok(P::None);
}
let _ = meth(chk(&v_out)?, "extend", &[rd(&v_sub)?], &[])?;
} else {
return Ok(P::None);
}
}
}
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__compact_cols(mut v_rows: P, mut v_keep: P) -> R<P> {
let mut v_b__c381 = P::Unb;
let mut v_c__c377 = P::Unb;
let mut v_c__c378 = P::Unb;
let mut v_c__c379 = P::Unb;
let mut v_c__c380 = P::Unb;
let mut v_c__c383 = P::Unb;
let mut v_cells = P::Unb;
let mut v_i__c381 = P::Unb;
let mut v_idx = P::Unb;
let mut v_r__c377 = P::Unb;
let mut v_r__c382 = P::Unb;
let mut v_used = P::Unb;
v_cells = { let mut __o: Vec<P> = Vec::new();
'l2093: {
{ let mut it2094 = mkiter(&v_rows.clone())?; while let Some(x2095) = it2094.next() {
v_r__c377 = x2095;
{ let mut it2096 = mkiter(&rd(&v_r__c377)?)?; while let Some(x2097) = it2096.next() {
v_c__c377 = x2097;
__o.push(rd(&v_c__c377)?);
} }
} }
}
list(__o) };
if !(truthy(chk(&v_cells)?)) {
return Ok(tup(vec![v_rows.clone(), P::Int(0)]));
}
if truthy(&v_keep) {
return Ok(tup(vec![v_rows.clone(), b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2098: {
{ let mut it2099 = mkiter(&rd(&v_cells)?)?; while let Some(x2100) = it2099.next() {
v_c__c378 = x2100;
__o.push(add(&(getitem_s(chk(&v_c__c378)?, "c")?), &(getitem_s(chk(&v_c__c378)?, "cs")?))?);
} }
}
__o }, None, None, true)?]));
}
v_used = list(b_sorted(items(&(bitor(&({ let mut __o: Vec<P> = Vec::new();
'l2101: {
{ let mut it2102 = mkiter(&rd(&v_cells)?)?; while let Some(x2103) = it2102.next() {
v_c__c379 = x2103;
__o.push(getitem_s(chk(&v_c__c379)?, "c")?);
} }
}
set_from(__o)? }), &({ let mut __o: Vec<P> = Vec::new();
'l2104: {
{ let mut it2105 = mkiter(&rd(&v_cells)?)?; while let Some(x2106) = it2105.next() {
v_c__c380 = x2106;
__o.push(add(&(getitem_s(chk(&v_c__c380)?, "c")?), &(getitem_s(chk(&v_c__c380)?, "cs")?))?);
} }
}
set_from(__o)? }))?))?, None, false)?);
v_idx = { let mut __o: Vec<(P, P)> = Vec::new();
'l2107: {
{ let mut it2108 = mkiter(&rd(&v_used)?)?; let mut cn2110: i64 = 0; while let Some(x2109) = it2108.next() {
v_i__c381 = P::Int(cn2110);
v_b__c381 = x2109;
cn2110 += 1;
{ let __k = rd(&v_b__c381)?; let __v = rd(&v_i__c381)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? };
v_rows = { let mut __o: Vec<P> = Vec::new();
'l2111: {
{ let mut it2112 = mkiter(&v_rows.clone())?; while let Some(x2113) = it2112.next() {
v_r__c382 = x2113;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l2114: {
{ let mut it2115 = mkiter(&rd(&v_r__c382)?)?; while let Some(x2116) = it2115.next() {
v_c__c383 = x2116;
__o.push({ let __d = b_dict_copy(chk(&v_c__c383)?)?; setitem_s(&__d, "c", getitem(chk(&v_idx)?, &getitem_s(chk(&v_c__c383)?, "c")?)?)?; setitem_s(&__d, "cs", sub(&(getitem(chk(&v_idx)?, &add(&(getitem_s(chk(&v_c__c383)?, "c")?), &(getitem_s(chk(&v_c__c383)?, "cs")?))?)?), &(getitem(chk(&v_idx)?, &getitem_s(chk(&v_c__c383)?, "c")?)?))?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) };
return Ok(tup(vec![v_rows.clone(), sub(&(P::Int(len(chk(&v_used)?)?)), &(P::Int(1)))?]));
Ok(P::None)
}

pub fn f__gap_split(mut v_blocks: P) -> R<P> {
let mut v__kg = P::Unb;
let mut v__vb = P::Unb;
let mut v_b = P::Unb;
let mut v_bnd = P::Unb;
let mut v_c__c385 = P::Unb;
let mut v_c__c386 = P::Unb;
let mut v_c__c387 = P::Unb;
let mut v_c__c388 = P::Unb;
let mut v_c__c392 = P::Unb;
let mut v_c__c393 = P::Unb;
let mut v_cuts = P::Unb;
let mut v_i__c389 = P::Unb;
let mut v_last = P::Unb;
let mut v_lens = P::Unb;
let mut v_nc2 = P::Unb;
let mut v_out = P::Unb;
let mut v_r = P::Unb;
let mut v_r2__c386 = P::Unb;
let mut v_r__c391 = P::Unb;
let mut v_r__c393 = P::Unb;
let mut v_ri = P::Unb;
let mut v_rows = P::Unb;
let mut v_seg = P::Unb;
let mut v_x__c390 = P::Unb;
v_out = list(vec![]);
{ let mut it2117 = mkiter(&v_blocks.clone())?; while let Some(x2118) = it2117.next() {
v_b = x2118;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a2119 = f__gap_split(getitem_s(chk(&v_b)?, "kids")?)?;
{ let __vv = a2119.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? || lt(&(P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?)), &(P::Int(3)))?) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_rows = getitem_s(chk(&v_b)?, "rows")?;
v__vb = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_r = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_c__c384 = P::Unb;
return Ok({ let mut __r = false;
'l2120: {
{ let mut it2121 = mkiter(&v_r.clone())?; while let Some(x2122) = it2121.next() {
v_c__c384 = x2122;
if (truthy(&(m_get_s(chk(&v_c__c384)?, "bv", None)?)) && (truthy(&(getitem(&(getitem_s(chk(&v_c__c384)?, "bv")?), &P::Int(0))?)) || truthy(&(getitem(&(getitem_s(chk(&v_c__c384)?, "bv")?), &P::Int(1))?)))) { __r = true; break 'l2120; }
} }
}
P::Bool(__r) });
Ok(P::None)
})) };
v_cuts = list(vec![]);
{ let ra2125 = as_i(&P::Int(1))?; let rb2126 = as_i(&sub(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(1)))?)?; let rc2127 = as_i(&P::Int(1))?; if rc2127 == 0 { return err("range step"); } let mut it2123 = ra2125 - rc2127;
loop { it2123 += rc2127; if (rc2127 > 0 && it2123 >= rb2126) || (rc2127 < 0 && it2123 <= rb2126) { break; }
v_ri = P::Int(it2123);
v_r = getitem(chk(&v_rows)?, &rd(&v_ri)?)?;
if (!(truthy(chk(&v_r)?)) || truthy(&({ let mut __r = false;
'l2128: {
{ let mut it2129 = mkiter(&rd(&v_r)?)?; while let Some(x2130) = it2129.next() {
v_c__c385 = x2130;
if (truthy(&(f__has_content(rd(&v_c__c385)?)?)) || is_none(&(m_get_s(chk(&v_c__c385)?, "bv", None)?)) || truthy(&(getitem(&(getitem_s(chk(&v_c__c385)?, "bv")?), &P::Int(0))?)) || truthy(&(getitem(&(getitem_s(chk(&v_c__c385)?, "bv")?), &P::Int(1))?))) { __r = true; break 'l2128; }
} }
}
P::Bool(__r) }))) {
continue;
}
if (truthy(&({ let mut __r = false;
'l2131: {
{ let mut it2132 = mkiter(&rd(&v_rows)?)?; while let Some(x2133) = it2132.next() {
v_r2__c386 = x2133;
{ let mut it2134 = mkiter(&rd(&v_r2__c386)?)?; while let Some(x2135) = it2134.next() {
v_c__c386 = x2135;
if { let c2136 = getitem_s(chk(&v_c__c386)?, "r")?; let c2137 = rd(&v_ri)?; if lt(&c2136, &c2137)? { let c2138 = add(&(getitem_s(chk(&v_c__c386)?, "r")?), &(getitem_s(chk(&v_c__c386)?, "rs")?))?; lt(&c2137, &c2138)? } else { false } } { __r = true; break 'l2131; }
} }
} }
}
P::Bool(__r) })) || truthy(&({ let mut __r = false;
'l2139: {
{ let mut it2140 = mkiter(&rd(&v_r)?)?; while let Some(x2141) = it2140.next() {
v_c__c387 = x2141;
if gt(&(getitem_s(chk(&v_c__c387)?, "rs")?), &(P::Int(1)))? { __r = true; break 'l2139; }
} }
}
P::Bool(__r) }))) {
continue;
}
if (truthy(&(call(&rd(&v__vb)?, &[getitem(chk(&v_rows)?, &sub(chk(&v_ri)?, &(P::Int(1)))?)?])?)) && truthy(&(call(&rd(&v__vb)?, &[getitem(chk(&v_rows)?, &add(chk(&v_ri)?, &(P::Int(1)))?)?])?))) {
let _ = m_append(chk(&v_cuts)?, rd(&v_ri)?)?;
}
} }
if (truthy(chk(&v_cuts)?) && lt(&(getitem(chk(&v_cuts)?, &P::Int(0))?), &(P::Int(2)))?) {
v_cuts = slice(chk(&v_cuts)?, &P::Int(1), &P::None)?;
}
if (truthy(chk(&v_cuts)?) && eq(&(sub(&(sub(&(P::Int(len(chk(&v_rows)?)?)), &(getitem(chk(&v_cuts)?, &P::Int(-1))?))?), &(P::Int(1)))?), &(P::Int(1)))? && ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2142: {
{ let mut it2143 = mkiter(&getitem(chk(&v_rows)?, &P::Int(-1))?)?; while let Some(x2144) = it2143.next() {
v_c__c388 = x2144;
if truthy(&(f__has_content(rd(&v_c__c388)?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(3)))?) {
v_cuts = slice(chk(&v_cuts)?, &P::None, &P::Int(-1))?;
}
if truthy(chk(&v_cuts)?) {
v_bnd = add(&(add(&(list(vec![P::Int(-1)])), chk(&v_cuts)?)?), &(list(vec![P::Int(len(chk(&v_rows)?)?)])))?;
v_lens = { let mut __o: Vec<P> = Vec::new();
'l2145: {
{ let ra2148 = as_i(&P::Int(0))?; let rb2149 = as_i(&sub(&(P::Int(len(chk(&v_bnd)?)?)), &(P::Int(1)))?)?; let rc2150 = as_i(&P::Int(1))?; if rc2150 == 0 { return err("range step"); } let mut it2146 = ra2148 - rc2150;
loop { it2146 += rc2150; if (rc2150 > 0 && it2146 >= rb2149) || (rc2150 < 0 && it2146 <= rb2149) { break; }
v_i__c389 = P::Int(it2146);
__o.push(sub(&(sub(&(getitem(chk(&v_bnd)?, &add(chk(&v_i__c389)?, &(P::Int(1)))?)?), &(getitem(chk(&v_bnd)?, &rd(&v_i__c389)?)?))?), &(P::Int(1)))?);
} }
}
list(__o) };
if gt(&(mul(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2151: {
{ let mut it2152 = mkiter(&rd(&v_lens)?)?; while let Some(x2153) = it2152.next() {
v_x__c390 = x2153;
if eq(chk(&v_x__c390)?, &(P::Int(1)))? {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(2)))?), &(P::Int(len(chk(&v_lens)?)?)))? {
v_cuts = list(vec![]);
}
}
if !(truthy(chk(&v_cuts)?)) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_last = P::Int(0);
{ let mut it2154 = mkiter(&add(chk(&v_cuts)?, &(list(vec![P::Int(len(chk(&v_rows)?)?)])))?)?; while let Some(x2155) = it2154.next() {
v_ri = x2155;
v_seg = { let mut __o: Vec<P> = Vec::new();
'l2156: {
{ let mut it2157 = mkiter(&slice(chk(&v_rows)?, &rd(&v_last)?, &rd(&v_ri)?)?)?; while let Some(x2158) = it2157.next() {
v_r__c391 = x2158;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l2159: {
{ let mut it2160 = mkiter(&rd(&v_r__c391)?)?; while let Some(x2161) = it2160.next() {
v_c__c392 = x2161;
__o.push({ let __d = b_dict_copy(chk(&v_c__c392)?)?; setitem_s(&__d, "r", sub(&(getitem_s(chk(&v_c__c392)?, "r")?), chk(&v_last)?)?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) };
if (truthy(chk(&v_seg)?) && truthy(&({ let mut __r = false;
'l2162: {
{ let mut it2163 = mkiter(&rd(&v_seg)?)?; while let Some(x2164) = it2163.next() {
v_r__c393 = x2164;
{ let mut it2165 = mkiter(&rd(&v_r__c393)?)?; while let Some(x2166) = it2165.next() {
v_c__c393 = x2166;
if truthy(&(f__has_content(rd(&v_c__c393)?)?)) { __r = true; break 'l2162; }
} }
} }
}
P::Bool(__r) }))) {
v__kg = { let b2167x0 = P::Bool(hconv(&(P::None), "keepgrid25")?); if truthy(&b2167x0) { P::Bool(contains(&(k(201)), &(getitem(glr(265), &P::Int(0))?))?) } else { b2167x0 } };
let a2168 = f__compact_cols(rd(&v_seg)?, rd(&v__kg)?)?;
let u2169 = unpack(&a2168.clone(), 2)?;
v_seg = u2169[0].clone();
v_nc2 = u2169[1].clone();
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", rd(&v_seg)?)?; setitem_s(&__d, "ncols", { let b2170x0 = rd(&v_nc2)?; if !truthy(&b2170x0) { m_get_s(chk(&v_b)?, "ncols", None)? } else { b2170x0 } })?; setitem_s(&__d, "_gapseg", P::Bool(eq(chk(&v_last)?, &(P::Int(0)))?))?; dict_merge(&__d, &if truthy(chk(&v__kg)?) { dict_from(vec![(k(202), P::Bool(true))])? } else { dict_from(vec![])? })?; __d })?;
}
v_last = add(chk(&v_ri)?, &(P::Int(1)))?;
} }
let _ = k(206);
let _ = k(1);
let _ = P::Int(len(chk(&v_cuts)?)?);
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__lift_prose_rows(mut v_blocks: P) -> R<P> {
let mut v__kg = P::Unb;
let mut v__l0 = P::Unb;
let mut v_b = P::Unb;
let mut v_c__c394 = P::Unb;
let mut v_c__c395 = P::Unb;
let mut v_c__c398 = P::Unb;
let mut v_c__c400 = P::Unb;
let mut v_c__c401 = P::Unb;
let mut v_cuts = P::Unb;
let mut v_flat = P::Unb;
let mut v_full = P::Unb;
let mut v_k__c396 = P::Unb;
let mut v_k__c397 = P::Unb;
let mut v_last = P::Unb;
let mut v_nc = P::Unb;
let mut v_nc2 = P::Unb;
let mut v_out = P::Unb;
let mut v_r2__c398 = P::Unb;
let mut v_r__c394 = P::Unb;
let mut v_r__c399 = P::Unb;
let mut v_r__c401 = P::Unb;
let mut v_ri = P::Unb;
let mut v_row = P::Unb;
let mut v_rows = P::Unb;
let mut v_seg = P::Unb;
v_out = list(vec![]);
{ let mut it2171 = mkiter(&v_blocks.clone())?; while let Some(x2172) = it2171.next() {
v_b = x2172;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a2173 = f__lift_prose_rows(getitem_s(chk(&v_b)?, "kids")?)?;
{ let __vv = a2173.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? || lt(&(P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?)), &(P::Int(2)))?) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_rows = getitem_s(chk(&v_b)?, "rows")?;
v_nc = { let b2174x0 = m_get_s(chk(&v_b)?, "ncols", None)?; if !truthy(&b2174x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2175: {
{ let mut it2176 = mkiter(&rd(&v_rows)?)?; while let Some(x2177) = it2176.next() {
v_r__c394 = x2177;
{ let mut it2178 = mkiter(&rd(&v_r__c394)?)?; while let Some(x2179) = it2178.next() {
v_c__c394 = x2179;
__o.push(add(&(getitem_s(chk(&v_c__c394)?, "c")?), &(getitem_s(chk(&v_c__c394)?, "cs")?))?);
} }
} }
}
__o }, None, None, true)? } else { b2174x0 } };
v_cuts = list(vec![]);
{ let mut it2180 = mkiter(&rd(&v_rows)?)?; let mut cn2182: i64 = 0; while let Some(x2181) = it2180.next() {
v_ri = P::Int(cn2182);
v_row = x2181;
cn2182 += 1;
v_full = { let mut __o: Vec<P> = Vec::new();
'l2183: {
{ let mut it2184 = mkiter(&rd(&v_row)?)?; while let Some(x2185) = it2184.next() {
v_c__c395 = x2185;
if truthy(&(f__has_content(rd(&v_c__c395)?)?)) {
__o.push(rd(&v_c__c395)?);
}
} }
}
list(__o) };
if (!eq(&(P::Int(len(chk(&v_full)?)?)), &(P::Int(1)))? || lt(chk(&v_nc)?, &(P::Int(2)))? || lt(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "cs")?), chk(&v_nc)?)? || !eq(&(getitem_s(&(getitem(chk(&v_full)?, &P::Int(0))?), "rs")?), &(P::Int(1)))?) {
continue;
}
v_flat = f__row_flat(getitem(chk(&v_full)?, &P::Int(0))?)?;
if (!(truthy(chk(&v_flat)?)) || lt(&(P::Int(len(chk(&v_flat)?)?)), &(P::Int(3)))? || !(truthy(&({ let mut __r = true;
'l2186: {
{ let mut it2187 = mkiter(&rd(&v_flat)?)?; while let Some(x2188) = it2187.next() {
v_k__c396 = x2188;
if !(eq(&(getitem_s(chk(&v_k__c396)?, "t")?), &(k(6)))?) { __r = false; break 'l2186; }
} }
}
P::Bool(__r) }))) || !(truthy(&({ let mut __r = false;
'l2189: {
{ let mut it2190 = mkiter(&rd(&v_flat)?)?; while let Some(x2191) = it2190.next() {
v_k__c397 = x2191;
if truthy(&(m_get_s(chk(&v_k__c397)?, "list", None)?)) { __r = true; break 'l2189; }
} }
}
P::Bool(__r) })))) {
continue;
}
if truthy(&({ let mut __r = false;
'l2192: {
{ let mut it2193 = mkiter(&rd(&v_rows)?)?; while let Some(x2194) = it2193.next() {
v_r2__c398 = x2194;
{ let mut it2195 = mkiter(&rd(&v_r2__c398)?)?; while let Some(x2196) = it2195.next() {
v_c__c398 = x2196;
if { let c2197 = getitem_s(chk(&v_c__c398)?, "r")?; let c2198 = rd(&v_ri)?; if lt(&c2197, &c2198)? { let c2199 = add(&(getitem_s(chk(&v_c__c398)?, "r")?), &(getitem_s(chk(&v_c__c398)?, "rs")?))?; lt(&c2198, &c2199)? } else { false } } { __r = true; break 'l2192; }
} }
} }
}
P::Bool(__r) })) {
continue;
}
v__l0 = m_strip(&({ let b2200x0 = m_get_s(&(getitem(chk(&v_flat)?, &P::Int(0))?), "text", None)?; if !truthy(&b2200x0) { k(1) } else { b2200x0 } }), 3)?;
if (truthy(&(m_rx(glr(169), 1, &rd(&v__l0)?)?)) && le(&(P::Int(len(&(meth(chk(&v__l0)?, "split", &[], &[])?))?)), &(P::Int(3)))?) {
continue;
}
let _ = m_append(chk(&v_cuts)?, tup(vec![rd(&v_ri)?, rd(&v_flat)?]))?;
} }
if !(truthy(chk(&v_cuts)?)) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_last = P::Int(0);
{ let mut it2201 = mkiter(&add(chk(&v_cuts)?, &(list(vec![tup(vec![P::Int(len(chk(&v_rows)?)?), P::None])])))?)?; while let Some(x2202) = it2201.next() {
let u2203 = unpack(&x2202, 2)?;
v_ri = u2203[0].clone();
v_flat = u2203[1].clone();
v_seg = { let mut __o: Vec<P> = Vec::new();
'l2204: {
{ let mut it2205 = mkiter(&slice(chk(&v_rows)?, &rd(&v_last)?, &rd(&v_ri)?)?)?; while let Some(x2206) = it2205.next() {
v_r__c399 = x2206;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l2207: {
{ let mut it2208 = mkiter(&rd(&v_r__c399)?)?; while let Some(x2209) = it2208.next() {
v_c__c400 = x2209;
__o.push({ let __d = b_dict_copy(chk(&v_c__c400)?)?; setitem_s(&__d, "r", sub(&(getitem_s(chk(&v_c__c400)?, "r")?), chk(&v_last)?)?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) };
if (truthy(&(P::Bool(hconv(&(P::None), "tabedge25")?))) && truthy(chk(&v_seg)?)) {
v_seg = f__edge_trim(rd(&v_seg)?, P::Bool(gt(chk(&v_last)?, &(P::Int(0)))?), P::Bool(!is_none(chk(&v_flat)?)), P::Bool(hconv(&(P::None), "tabedge25e")?))?;
}
if (truthy(chk(&v_seg)?) && truthy(&({ let mut __r = false;
'l2210: {
{ let mut it2211 = mkiter(&rd(&v_seg)?)?; while let Some(x2212) = it2211.next() {
v_r__c401 = x2212;
{ let mut it2213 = mkiter(&rd(&v_r__c401)?)?; while let Some(x2214) = it2213.next() {
v_c__c401 = x2214;
if truthy(&(f__has_content(rd(&v_c__c401)?)?)) { __r = true; break 'l2210; }
} }
} }
}
P::Bool(__r) }))) {
v__kg = { let b2215x0 = P::Bool(hconv(&(P::None), "keepgrid25")?); if truthy(&b2215x0) { P::Bool(contains(&(k(201)), &(getitem(glr(265), &P::Int(0))?))?) } else { b2215x0 } };
let a2216 = f__compact_cols(rd(&v_seg)?, rd(&v__kg)?)?;
let u2217 = unpack(&a2216.clone(), 2)?;
v_seg = u2217[0].clone();
v_nc2 = u2217[1].clone();
let _ = m_append(chk(&v_out)?, { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", rd(&v_seg)?)?; setitem_s(&__d, "ncols", { let b2218x0 = rd(&v_nc2)?; if !truthy(&b2218x0) { m_get_s(chk(&v_b)?, "ncols", None)? } else { b2218x0 } })?; dict_merge(&__d, &if truthy(chk(&v__kg)?) { dict_from(vec![(k(202), P::Bool(true))])? } else { dict_from(vec![])? })?; __d })?;
}
if !is_none(chk(&v_flat)?) {
let _ = k(207);
let _ = slice(&(m_get_s(&(getitem(chk(&v_flat)?, &P::Int(0))?), "text", Some(k(1)))?), &P::None, &P::Int(80))?;
let _ = P::Int(len(chk(&v_flat)?)?);
let _ = meth(chk(&v_out)?, "extend", &[rd(&v_flat)?], &[])?;
}
v_last = add(chk(&v_ri)?, &(P::Int(1)))?;
} }
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__t0ok(mut v_b: P, mut v_ri: P, mut v_out: P, mut v_run: P, mut v_first: P) -> R<P> {
let mut v_c__c403 = P::Unb;
let mut v_k = P::Unb;
let mut v_x__c402 = P::Unb;
v_k = getitem(&v_run, &P::Int(0))?;
return Ok({ let b2219x0 = P::Bool(eq(&v_ri, &(P::Int(0)))?); if truthy(&b2219x0) { let b2219x1 = P::Bool(eq(&(P::Int(len(&v_run)?)), &(P::Int(1)))?); if truthy(&b2219x1) { let b2219x2 = P::Bool(contains(&(k(201)), &(getitem(glr(265), &P::Int(0))?))?); if truthy(&b2219x2) { let b2219x3 = m_startswith(&v_first, &k(199), false)?; if truthy(&b2219x3) { let b2219x4 = P::Bool(!(truthy(&(m_rx(glr(249), 1, &slice(&v_first, &P::None, &P::Int(-1))?)?)))); if truthy(&b2219x4) { let b2219x5 = m_get_s(&({ let b2220x0 = m_get_s(chk(&v_k)?, "style", None)?; if !truthy(&b2220x0) { dict_from(vec![])? } else { b2220x0 } }), "bold", None)?; if truthy(&b2219x5) { let b2219x6 = P::Bool(contains(&(k(208)), &(m_get_s(&({ let b2221x0 = m_get_s(chk(&v_k)?, "pinfo", None)?; if !truthy(&b2221x0) { dict_from(vec![])? } else { b2221x0 } }), "align", None)?))?); if truthy(&b2219x6) { let b2219x7 = P::Bool(!(truthy(&({ let mut __r = false;
'l2222: {
{ let mut it2223 = mkiter(&v_out.clone())?; while let Some(x2224) = it2223.next() {
v_x__c402 = x2224;
if (!eq(&(getitem_s(chk(&v_x__c402)?, "t")?), &(k(6)))? || (truthy(&(m_strip(&(m_get_s(chk(&v_x__c402)?, "text", Some(k(1)))?), 3)?)) && !contains(&(k(200)), &(m_get_s(chk(&v_x__c402)?, "role", None)?))?)) { __r = true; break 'l2222; }
} }
}
P::Bool(__r) })))); if truthy(&b2219x7) { P::Bool(!(truthy(&({ let mut __r = false;
'l2225: {
{ let mut it2226 = mkiter(&getitem(&(getitem_s(&v_b, "rows")?), &P::Int(0))?)?; while let Some(x2227) = it2226.next() {
v_c__c403 = x2227;
if truthy(&(m_get_s(chk(&v_c__c403)?, "shade", None)?)) { __r = true; break 'l2225; }
} }
}
P::Bool(__r) })))) } else { b2219x7 } } else { b2219x6 } } else { b2219x5 } } else { b2219x4 } } else { b2219x3 } } else { b2219x2 } } else { b2219x1 } } else { b2219x0 } });
Ok(P::None)
}

pub fn f__lift_title_rows(mut v_blocks: P, mut v_body_sz: P) -> R<P> {
let mut v__ab = P::Unb;
let mut v_b = P::Unb;
let mut v_big = P::Unb;
let mut v_c = P::Unb;
let mut v_c__c404 = P::Unb;
let mut v_c__c405 = P::Unb;
let mut v_c__c406 = P::Unb;
let mut v_c__c407 = P::Unb;
let mut v_c__c409 = P::Unb;
let mut v_c__c412 = P::Unb;
let mut v_c__c413 = P::Unb;
let mut v_c__c416 = P::Unb;
let mut v_c__c423 = P::Unb;
let mut v_first = P::Unb;
let mut v_flat = P::Unb;
let mut v_grp = P::Unb;
let mut v_head = P::Unb;
let mut v_i0 = P::Unb;
let mut v_j__c421 = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c408 = P::Unb;
let mut v_k__c410 = P::Unb;
let mut v_k__c411 = P::Unb;
let mut v_k__c413 = P::Unb;
let mut v_k__c414 = P::Unb;
let mut v_k__c415 = P::Unb;
let mut v_k__c419 = P::Unb;
let mut v_k__c420 = P::Unb;
let mut v_k__c424 = P::Unb;
let mut v_k__c425 = P::Unb;
let mut v_logo = P::Unb;
let mut v_nc = P::Unb;
let mut v_nc2 = P::Unb;
let mut v_nr = P::Unb;
let mut v_out = P::Unb;
let mut v_pre = P::Unb;
let mut v_r = P::Unb;
let mut v_r__c404 = P::Unb;
let mut v_r__c421 = P::Unb;
let mut v_rest = P::Unb;
let mut v_ri = P::Unb;
let mut v_row = P::Unb;
let mut v_run = P::Unb;
let mut v_sz_of = P::Unb;
let mut v_t2 = P::Unb;
let mut v_t2s = P::Unb;
let mut v_tail = P::Unb;
let mut v_x__c417 = P::Unb;
let mut v_x__c418 = P::Unb;
let mut v_x__c422 = P::Unb;
let mut v_x__c426 = P::Unb;
let mut v_y__c426 = P::Unb;
v_out = list(vec![]);
{ let mut it2228 = mkiter(&v_blocks.clone())?; while let Some(x2229) = it2228.next() {
v_b = x2229;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a2230 = f__lift_title_rows(getitem_s(chk(&v_b)?, "kids")?, v_body_sz.clone())?;
{ let __vv = a2230.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? && (ge(&(P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?)), &(P::Int(3)))? || (eq(&(P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?)), &(P::Int(2)))? && truthy(&(m_get_s(chk(&v_b)?, "_gapseg", None)?)) && truthy(&(P::Bool(hconv(&(P::None), "gapsplitx")?)))))) {
v_nc = { let b2231x0 = m_get_s(chk(&v_b)?, "ncols", None)?; if !truthy(&b2231x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2232: {
{ let mut it2233 = mkiter(&getitem_s(chk(&v_b)?, "rows")?)?; while let Some(x2234) = it2233.next() {
v_r__c404 = x2234;
{ let mut it2235 = mkiter(&rd(&v_r__c404)?)?; while let Some(x2236) = it2235.next() {
v_c__c404 = x2236;
__o.push(add(&(getitem_s(chk(&v_c__c404)?, "c")?), &(getitem_s(chk(&v_c__c404)?, "cs")?))?);
} }
} }
}
__o }, None, None, true)? } else { b2231x0 } };
v_nr = P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?);
{ let mut it2237 = mkiter(&tup(vec![sub(chk(&v_nr)?, &(P::Int(1)))?, P::Int(0)]))?; while let Some(x2238) = it2237.next() {
v_ri = x2238;
v_row = getitem(&(getitem_s(chk(&v_b)?, "rows")?), &rd(&v_ri)?)?;
if (gt(chk(&v_ri)?, &(P::Int(0)))? && eq(&(getitem(glr(265), &P::Int(0))?), &(k(19)))? && truthy(&(P::Bool(hconv(&(P::None), "odtttlast")?)))) {
v__ab = getitem(&(getitem_s(chk(&v_b)?, "rows")?), &sub(chk(&v_ri)?, &(P::Int(1)))?)?;
if (eq(&(P::Int(len(chk(&v__ab)?)?)), chk(&v_nc)?)? && truthy(&({ let mut __r = true;
'l2239: {
{ let mut it2240 = mkiter(&rd(&v__ab)?)?; while let Some(x2241) = it2240.next() {
v_c__c405 = x2241;
if !((eq(&(getitem_s(chk(&v_c__c405)?, "cs")?), &(P::Int(1)))? && eq(&(getitem_s(chk(&v_c__c405)?, "rs")?), &(P::Int(1)))?)) { __r = false; break 'l2239; }
} }
}
P::Bool(__r) }))) {
continue;
}
}
v_logo = { let b2242x0 = P::Bool(eq(chk(&v_ri)?, &(P::Int(0)))?); if truthy(&b2242x0) { let b2242x1 = P::Bool(eq(&(P::Int(len(chk(&v_row)?)?)), &(P::Int(2)))?); if truthy(&b2242x1) { let b2242x2 = { let mut __r = true;
'l2243: {
{ let mut it2244 = mkiter(&rd(&v_row)?)?; while let Some(x2245) = it2244.next() {
v_c__c406 = x2245;
if !(eq(&(getitem_s(chk(&v_c__c406)?, "rs")?), &(P::Int(1)))?) { __r = false; break 'l2243; }
} }
}
P::Bool(__r) }; if truthy(&b2242x2) { let b2242x3 = P::Bool(ge(chk(&v_nc)?, &(if truthy(&(P::Bool(hconv(&(P::None), "logo2")?))) { P::Int(2) } else { P::Int(4) }))?); if truthy(&b2242x3) { let b2242x4 = P::Bool(eq(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2246: {
{ let mut it2247 = mkiter(&rd(&v_row)?)?; while let Some(x2248) = it2247.next() {
v_c__c407 = x2248;
if truthy(&({ let mut __r = false;
'l2249: {
{ let mut it2250 = mkiter(&getitem_s(chk(&v_c__c407)?, "kids")?)?; while let Some(x2251) = it2250.next() {
v_k__c408 = x2251;
if (eq(&(getitem_s(chk(&v_k__c408)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_k__c408)?, "text", Some(k(1)))?), 3)?))) { __r = true; break 'l2249; }
} }
}
P::Bool(__r) })) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(1)))?); if truthy(&b2242x4) { let b2242x5 = P::Bool(eq(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2252: {
{ let mut it2253 = mkiter(&rd(&v_row)?)?; while let Some(x2254) = it2253.next() {
v_c__c409 = x2254;
if (truthy(&({ let mut __r = false;
'l2255: {
{ let mut it2256 = mkiter(&getitem_s(chk(&v_c__c409)?, "kids")?)?; while let Some(x2257) = it2256.next() {
v_k__c410 = x2257;
if eq(&(getitem_s(chk(&v_k__c410)?, "t")?), &(k(32)))? { __r = true; break 'l2255; }
} }
}
P::Bool(__r) })) && !(truthy(&({ let mut __r = false;
'l2258: {
{ let mut it2259 = mkiter(&getitem_s(chk(&v_c__c409)?, "kids")?)?; while let Some(x2260) = it2259.next() {
v_k__c411 = x2260;
if (eq(&(getitem_s(chk(&v_k__c411)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_k__c411)?, "text", Some(k(1)))?), 3)?))) { __r = true; break 'l2258; }
} }
}
P::Bool(__r) })))) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(1)))?); if truthy(&b2242x5) { { let mut __r = true;
'l2261: {
{ let mut it2262 = mkiter(&rd(&v_row)?)?; while let Some(x2263) = it2262.next() {
v_c__c412 = x2263;
if !(!is_none(&(f__row_flat(rd(&v_c__c412)?)?))) { __r = false; break 'l2261; }
} }
}
P::Bool(__r) } } else { b2242x5 } } else { b2242x4 } } else { b2242x3 } } else { b2242x2 } } else { b2242x1 } } else { b2242x0 } };
if (!(truthy(chk(&v_logo)?)) && (!eq(&(P::Int(len(chk(&v_row)?)?)), &(P::Int(1)))? || lt(&(getitem_s(&(getitem(chk(&v_row)?, &P::Int(0))?), "cs")?), chk(&v_nc)?)? || lt(chk(&v_nc)?, &(P::Int(2)))? || !eq(&(getitem_s(&(getitem(chk(&v_row)?, &P::Int(0))?), "rs")?), &(P::Int(1)))?)) {
continue;
}
v_flat = if truthy(chk(&v_logo)?) { { let mut __o: Vec<P> = Vec::new();
'l2264: {
{ let mut it2265 = mkiter(&list(b_sorted(items(chk(&v_row)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?))?; while let Some(x2266) = it2265.next() {
v_c__c413 = x2266;
{ let mut it2267 = mkiter(&{ let b2269x0 = f__row_flat(rd(&v_c__c413)?)?; if !truthy(&b2269x0) { list(vec![]) } else { b2269x0 } })?; while let Some(x2268) = it2267.next() {
v_k__c413 = x2268;
__o.push(rd(&v_k__c413)?);
} }
} }
}
list(__o) } } else { f__row_flat(getitem(chk(&v_row)?, &P::Int(0))?)? };
if !(truthy(chk(&v_flat)?)) {
continue;
}
if (truthy(&(P::Bool(hconv(&(P::None), "bandmerge")?))) && eq(chk(&v_ri)?, &(P::Int(0)))? && !(truthy(chk(&v_logo)?)) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && ge(&(P::Int(len(chk(&v_flat)?)?)), &(P::Int(3)))? && eq(&(getitem_s(&(getitem(chk(&v_flat)?, &P::Int(0))?), "t")?), &(k(32)))? && eq(&(getitem_s(&(getitem(chk(&v_flat)?, &P::Int(-1))?), "t")?), &(k(32)))?) {
continue;
}
v_sz_of = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(m_get_s(&({ let b2270x0 = m_get_s(&v_k, "style", None)?; if !truthy(&b2270x0) { dict_from(vec![])? } else { b2270x0 } }), "size", Some(P::Int(0)))?)
})) };
v_big = { let mut __o: Vec<P> = Vec::new();
'l2271: {
{ let mut it2272 = mkiter(&rd(&v_flat)?)?; while let Some(x2273) = it2272.next() {
v_k__c414 = x2273;
if (eq(&(getitem_s(chk(&v_k__c414)?, "t")?), &(k(6)))? && ge(&(call(&rd(&v_sz_of)?, &[rd(&v_k__c414)?])?), &(mul(glr(338), &v_body_sz)?))?) {
__o.push(rd(&v_k__c414)?);
}
} }
}
list(__o) };
if !(truthy(chk(&v_big)?)) {
continue;
}
v_i0 = meth(chk(&v_flat)?, "index", &[getitem(chk(&v_big)?, &P::Int(0))?], &[])?;
if (eq(&(getitem(glr(265), &P::Int(0))?), &(k(19)))? && truthy(&(P::Bool(hconv(&(P::None), "odttbold")?))) && !(truthy(&(m_get_s(&({ let b2274x0 = m_get_s(&(getitem(chk(&v_big)?, &P::Int(0))?), "style", None)?; if !truthy(&b2274x0) { dict_from(vec![])? } else { b2274x0 } }), "bold", None)?)))) {
continue;
}
v_run = list(vec![]);
{ let mut it2275 = mkiter(&slice(chk(&v_flat)?, &rd(&v_i0)?, &P::None)?)?; while let Some(x2276) = it2275.next() {
v_k = x2276;
if (eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(6)))? && ge(&(call(&rd(&v_sz_of)?, &[rd(&v_k)?])?), &(mul(glr(338), &v_body_sz)?))? && lt(&(b_abs(&(sub(&(call(&rd(&v_sz_of)?, &[rd(&v_k)?])?), &(call(&rd(&v_sz_of)?, &[getitem(chk(&v_big)?, &P::Int(0))?])?))?))?), &(P::Float(f64::from_bits(0x3fd3333333333333))))?) {
let _ = m_append(chk(&v_run)?, rd(&v_k)?)?;
} else {
break;
}
} }
if (truthy(chk(&v_logo)?) && lt(chk(&v_nc)?, &(P::Int(4)))?) {
v_run = slice(chk(&v_run)?, &P::None, &P::Int(1))?;
{ let mut it2277 = mkiter(&slice(chk(&v_flat)?, &add(chk(&v_i0)?, &(P::Int(1)))?, &P::None)?)?; while let Some(x2278) = it2277.next() {
v_k = x2278;
if eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(6)))? {
let a2279 = P::Bool(true);
{ let __vv = a2279.clone(); setitem_s(chk(&v_k)?, "_nomerge", __vv)?; }
}
} }
}
v_first = m_strip(&(rx_sub(glr(29), &k(0), &meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l2280: {
{ let mut it2281 = mkiter(&rd(&v_run)?)?; while let Some(x2282) = it2281.next() {
v_k__c415 = x2282;
__o.push(getitem(&(meth(&(getitem_s(chk(&v_k__c415)?, "text")?), "split", &[k(5)], &[])?), &P::Int(0))?);
} }
}
list(__o) }], &[])?, None)?), 3)?;
if (gt(&(P::Int(len(chk(&v_first)?)?)), &(P::Int(100)))? || lt(&(P::Int(len(chk(&v_first)?)?)), &(P::Int(4)))? || (truthy(&(m_rx(glr(249), 1, &rd(&v_first)?)?)) && !((truthy(&(P::Bool(hconv(&(P::None), "tabtitle0")?))) && truthy(&(f__t0ok(rd(&v_b)?, rd(&v_ri)?, rd(&v_out)?, rd(&v_run)?, rd(&v_first)?)?))))) || gt(&(P::Int(len(chk(&v_run)?)?)), &(P::Int(3)))?) {
continue;
}
if (truthy(&(P::Bool(hconv(&(P::None), "captab")?))) && truthy(&(m_rx(glr(175), 0, &rd(&v_first)?)?))) {
continue;
}
if (truthy(chk(&v_logo)?) && lt(chk(&v_nc)?, &(P::Int(4)))? && (le(&(P::Int(len(&(rx_sub(glr(29), &k(1), &rd(&v_first)?, None)?))?)), &(P::Int(8)))? && !(truthy(&(m_rx(glr(149), 1, &rd(&v_first)?)?))))) {
continue;
}
if (truthy(chk(&v_logo)?) && ge(chk(&v_nc)?, &(P::Int(4)))? && truthy(&(P::Bool(hconv(&(P::None), "hwplogolbl")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && le(&(P::Int(len(&(rx_sub(glr(29), &k(1), &rd(&v_first)?, None)?))?)), &(P::Int(8)))? && !(truthy(&(m_rx(glr(149), 1, &rd(&v_first)?)?)))) {
let _ = k(209);
let _ = rd(&v_first)?;
continue;
}
if (truthy(&(P::Bool(hconv(&(P::None), "tabtitlepos")?))) && eq(chk(&v_ri)?, &(P::Int(0)))? && !(truthy(chk(&v_logo)?)) && contains(&(k(201)), &(getitem(glr(265), &P::Int(0))?))? && !(truthy(&({ let mut __r = false;
'l2283: {
{ let mut it2284 = mkiter(&rd(&v_row)?)?; while let Some(x2285) = it2284.next() {
v_c__c416 = x2285;
if truthy(&(m_get_s(chk(&v_c__c416)?, "shade", None)?)) { __r = true; break 'l2283; }
} }
}
P::Bool(__r) }))) && (truthy(&({ let mut __r = false;
'l2286: {
{ let mut it2287 = mkiter(&rd(&v_out)?)?; while let Some(x2288) = it2287.next() {
v_x__c417 = x2288;
if eq(&(getitem_s(chk(&v_x__c417)?, "t")?), &(k(21)))? { __r = true; break 'l2286; }
} }
}
P::Bool(__r) })) || truthy(&({ let mut __r = false;
'l2289: {
{ let mut it2290 = mkiter(&rd(&v_out)?)?; while let Some(x2291) = it2290.next() {
v_x__c418 = x2291;
if (eq(&(getitem_s(chk(&v_x__c418)?, "t")?), &(k(6)))? && (ge(&(P::Int(len(&(meth(&(m_get_s(chk(&v_x__c418)?, "text", Some(k(1)))?), "split", &[], &[])?))?)), &(P::Int(8)))? || truthy(&(m_rx(glr(249), 1, &m_strip(&(m_get_s(chk(&v_x__c418)?, "text", Some(k(1)))?), 3)?)?))) && !(truthy(&(m_get_s(chk(&v_x__c418)?, "outline", None)?))) && !(truthy(&(m_get_s(chk(&v_x__c418)?, "banner", None)?)))) { __r = true; break 'l2289; }
} }
}
P::Bool(__r) })))) {
let _ = k(209);
let _ = rd(&v_first)?;
continue;
}
v_head = { let __d = b_dict_copy(&(getitem(chk(&v_run)?, &P::Int(0))?))?; setitem_s(&__d, "banner", P::Bool(true))?; __d };
if gt(&(P::Int(len(chk(&v_run)?)?)), &(P::Int(1)))? {
let a2295 = meth(&(k(0)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l2292: {
{ let mut it2293 = mkiter(&rd(&v_run)?)?; while let Some(x2294) = it2293.next() {
v_k__c419 = x2294;
__o.push(m_strip(&(getitem_s(chk(&v_k__c419)?, "text")?), 3)?);
} }
}
list(__o) }], &[])?;
{ let __vv = a2295.clone(); setitem_s(chk(&v_head)?, "text", __vv)?; }
let a2296 = P::Int(len(chk(&v_run)?)?);
{ let __vv = a2296.clone(); setitem_s(chk(&v_head)?, "merged_lines", __vv)?; }
}
v_tail = { let mut __o: Vec<P> = Vec::new();
'l2297: {
{ let mut it2298 = mkiter(&rd(&v_flat)?)?; while let Some(x2299) = it2298.next() {
v_k__c420 = x2299;
if !contains(chk(&v_run)?, chk(&v_k__c420)?)? {
__o.push(rd(&v_k__c420)?);
}
} }
}
list(__o) };
v_rest = { let mut __o: Vec<P> = Vec::new();
'l2300: {
{ let mut it2301 = mkiter(&getitem_s(chk(&v_b)?, "rows")?)?; let mut cn2303: i64 = 0; while let Some(x2302) = it2301.next() {
v_j__c421 = P::Int(cn2303);
v_r__c421 = x2302;
cn2303 += 1;
if !eq(chk(&v_j__c421)?, chk(&v_ri)?)? {
__o.push(rd(&v_r__c421)?);
}
} }
}
list(__o) };
if eq(chk(&v_ri)?, &(P::Int(0)))? {
{ let mut it2304 = mkiter(&rd(&v_rest)?)?; while let Some(x2305) = it2304.next() {
v_r = x2305;
{ let mut it2306 = mkiter(&rd(&v_r)?)?; while let Some(x2307) = it2306.next() {
v_c = x2307;
{ let o2308 = rd(&v_c)?; let k2309 = k(39); let __cur = getitem(&o2308, &k2309)?; let __n = sub(&__cur, &P::Int(1))?; setitem(&o2308, &k2309, __n)?; }
} }
} }
}
let a2310 = f__compact_cols(rd(&v_rest)?, P::Bool(false))?;
let u2311 = unpack(&a2310.clone(), 2)?;
v_rest = u2311[0].clone();
v_nc2 = u2311[1].clone();
v_t2 = { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", rd(&v_rest)?)?; setitem_s(&__d, "ncols", { let b2312x0 = rd(&v_nc2)?; if !truthy(&b2312x0) { m_get_s(chk(&v_b)?, "ncols", None)? } else { b2312x0 } })?; __d };
let _ = k(210);
let _ = rd(&v_first)?;
let _ = { let mut __o: Vec<P> = Vec::new();
'l2313: {
{ let mut it2314 = mkiter(&slice(chk(&v_out)?, &P::Int(-4), &P::None)?)?; while let Some(x2315) = it2314.next() {
v_x__c422 = x2315;
__o.push(tup(vec![getitem_s(chk(&v_x__c422)?, "t")?, slice(&({ let b2316x0 = m_get_s(chk(&v_x__c422)?, "text", None)?; if !truthy(&b2316x0) { k(1) } else { b2316x0 } }), &P::None, &P::Int(50))?]));
} }
}
list(__o) };
let _ = P::Int(len(chk(&v_out)?)?);
let _ = rd(&v_ri)?;
let _ = rd(&v_nr)?;
let _ = rd(&v_nc)?;
let _ = { let mut __o: Vec<P> = Vec::new();
'l2317: {
{ let mut it2318 = mkiter(&rd(&v_row)?)?; while let Some(x2319) = it2318.next() {
v_c__c423 = x2319;
__o.push(m_get_s(chk(&v_c__c423)?, "shade", None)?);
} }
}
list(__o) };
let _ = call(&rd(&v_sz_of)?, &[getitem(chk(&v_run)?, &P::Int(0))?])?;
let _ = v_body_sz.clone();
let _ = P::Bool(truthy(&(m_get_s(&({ let b2320x0 = m_get_s(&(getitem(chk(&v_run)?, &P::Int(0))?), "style", None)?; if !truthy(&b2320x0) { dict_from(vec![])? } else { b2320x0 } }), "bold", None)?)));
let _ = getitem(glr(265), &P::Int(0))?;
v_pre = { let mut __o: Vec<P> = Vec::new();
'l2321: {
{ let mut it2322 = mkiter(&slice(chk(&v_flat)?, &P::None, &rd(&v_i0)?)?)?; while let Some(x2323) = it2322.next() {
v_k__c424 = x2323;
__o.push(rd(&v_k__c424)?);
} }
}
list(__o) };
v_grp = add(&(add(chk(&v_pre)?, &(list(vec![rd(&v_head)?])))?), &({ let mut __o: Vec<P> = Vec::new();
'l2324: {
{ let mut it2325 = mkiter(&slice(chk(&v_flat)?, &add(chk(&v_i0)?, &(P::Int(len(chk(&v_run)?)?)))?, &P::None)?)?; while let Some(x2326) = it2325.next() {
v_k__c425 = x2326;
__o.push(rd(&v_k__c425)?);
} }
}
list(__o) }))?;
v_t2s = list(vec![rd(&v_t2)?]);
if (truthy(chk(&v_logo)?) && truthy(&(P::Bool(hconv(&(P::None), "logo2")?)))) {
v_t2s = { let mut __o: Vec<P> = Vec::new();
'l2327: {
{ let mut it2328 = mkiter(&f__lift_head_rows(list(vec![{ let __d = b_dict_copy(chk(&v_t2)?)?; setitem_s(&__d, "_nc_ok", P::Bool(true))?; __d }]))?)?; while let Some(x2329) = it2328.next() {
v_y__c426 = x2329;
{ let mut it2330 = mkiter(&if eq(&(getitem_s(chk(&v_y__c426)?, "t")?), &(k(21)))? { f_degen_tables(list(vec![rd(&v_y__c426)?]), P::Bool(false))? } else { list(vec![rd(&v_y__c426)?]) })?; while let Some(x2331) = it2330.next() {
v_x__c426 = x2331;
__o.push(rd(&v_x__c426)?);
} }
} }
}
list(__o) };
}
let _ = meth(chk(&v_out)?, "extend", &[if eq(chk(&v_ri)?, &(P::Int(0)))? { add(chk(&v_grp)?, chk(&v_t2s)?)? } else { add(chk(&v_t2s)?, chk(&v_grp)?)? }], &[])?;
v_b = P::None;
break;
} }
if is_none(chk(&v_b)?) {
continue;
}
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__merge_number_only(mut v_bl: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_out = P::Unb;
let mut v_sa = P::Unb;
let mut v_sb = P::Unb;
v_out = list(vec![]);
{ let mut it2332 = mkiter(&v_bl.clone())?; while let Some(x2333) = it2332.next() {
v_b = x2333;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a2334 = f__merge_number_only(getitem_s(chk(&v_b)?, "kids")?)?;
{ let __vv = a2334.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
if (truthy(chk(&v_out)?) && eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && eq(&(getitem_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "t")?), &(k(6)))? && truthy(&(m_rx(glr(339), 0, &m_get_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "text", Some(k(1)))?)?)) && eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? && eq(&(m_get_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "role", Some(k(23)))?), &(k(23)))? && !(truthy(&(m_get_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "list", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && { let c2335 = P::Int(0); let c2336 = P::Int(len(&(m_strip(&(getitem_s(chk(&v_b)?, "text")?), 3)?))?); if lt(&c2335, &c2336)? { let c2337 = P::Int(40); le(&c2336, &c2337)? } else { false } } && !contains(&(getitem_s(chk(&v_b)?, "text")?), &(k(5)))? && !(truthy(&(m_rx(glr(249), 1, &getitem_s(chk(&v_b)?, "text")?)?)))) {
let a2340 = tup(vec![{ let b2338x0 = m_get_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "style", None)?; if !truthy(&b2338x0) { dict_from(vec![])? } else { b2338x0 } }, { let b2339x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b2339x0) { dict_from(vec![])? } else { b2339x0 } }]);
let u2341 = unpack(&a2340.clone(), 2)?;
v_sa = u2341[0].clone();
v_sb = u2341[1].clone();
if (lt(&(b_abs(&(sub(&(m_get_s(chk(&v_sa)?, "size", Some(P::Int(0)))?), &(m_get_s(chk(&v_sb)?, "size", Some(P::Int(0)))?))?))?), &(P::Float(f64::from_bits(0x3fd3333333333333))))? && eq(&(P::Bool(truthy(&(m_get_s(chk(&v_sa)?, "bold", None)?)))), &(P::Bool(truthy(&(m_get_s(chk(&v_sb)?, "bold", None)?)))))? && eq(&(m_get_s(&({ let b2342x0 = m_get_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "pinfo", None)?; if !truthy(&b2342x0) { dict_from(vec![])? } else { b2342x0 } }), "align", None)?), &(m_get_s(&({ let b2343x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b2343x0) { dict_from(vec![])? } else { b2343x0 } }), "align", None)?))?) {
let a2344 = add(&(add(&(m_strip(&(getitem_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "text")?), 3)?), &(k(0)))?), &(m_strip(&(getitem_s(chk(&v_b)?, "text")?), 3)?))?;
{ let __vv = a2344.clone(); setitem_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "text", __vv)?; }
let _ = k(211);
let _ = getitem_s(&(getitem(chk(&v_out)?, &P::Int(-1))?), "text")?;
continue;
}
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f_split_item_lines(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_g = P::Unb;
let mut v_g__c427 = P::Unb;
let mut v_k__c428 = P::Unb;
let mut v_lines = P::Unb;
let mut v_nb = P::Unb;
let mut v_opens = P::Unb;
let mut v_out = P::Unb;
let mut v_raw = P::Unb;
let mut v_segs = P::Unb;
let mut v_v__c428 = P::Unb;
let mut v_x = P::Unb;
let mut v_x__c429 = P::Unb;
let mut v_y = P::Unb;
let mut v_y0 = P::Unb;
v_out = list(vec![]);
{ let mut it2345 = mkiter(&v_blocks.clone())?; while let Some(x2346) = it2345.next() {
v_b = x2346;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a2347 = f_split_item_lines(getitem_s(chk(&v_b)?, "kids")?)?;
{ let __vv = a2347.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? || truthy(&(m_get_s(chk(&v_b)?, "list", None)?)) || truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)) || !eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? || !contains(&(m_strip(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), 3)?), &(k(5)))?) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
v_lines = meth(&(getitem_s(chk(&v_b)?, "text")?), "split", &[k(5)], &[])?;
v_segs = list(vec![list(vec![getitem(chk(&v_lines)?, &P::Int(0))?])]);
{ let mut it2348 = mkiter(&slice(chk(&v_lines)?, &P::Int(1), &P::None)?)?; while let Some(x2349) = it2348.next() {
v_x = x2349;
v_y = meth(chk(&v_x)?, "replace", &[k(212), k(0)], &[])?;
if ((truthy(&(m_rx(glr(258), 0, &rd(&v_y)?)?)) || (truthy(&(m_rx(glr(255), 0, &rd(&v_y)?)?)) && !contains(&(k(213)), &(slice(&(m_strip(chk(&v_y)?, 3)?), &P::None, &P::Int(1))?))?)) && !(truthy(&(m_rx(glr(270), 0, &rd(&v_y)?)?)))) {
let _ = m_append(chk(&v_segs)?, list(vec![rd(&v_x)?]))?;
} else {
let _ = m_append(&(getitem(chk(&v_segs)?, &P::Int(-1))?), rd(&v_x)?)?;
}
} }
v_segs = { let mut __o: Vec<P> = Vec::new();
'l2350: {
{ let mut it2351 = mkiter(&rd(&v_segs)?)?; while let Some(x2352) = it2351.next() {
v_g__c427 = x2352;
if truthy(&(m_strip(&(meth(&(k(1)), "join", &[rd(&v_g__c427)?], &[])?), 3)?)) {
__o.push(rd(&v_g__c427)?);
}
} }
}
list(__o) };
v_y0 = if truthy(chk(&v_segs)?) { meth(&(getitem(&(getitem(chk(&v_segs)?, &P::Int(0))?), &P::Int(0))?), "replace", &[k(212), k(0)], &[])? } else { k(1) };
v_opens = P::Bool((truthy(&(m_rx(glr(258), 0, &rd(&v_y0)?)?)) || truthy(&(m_rx(glr(255), 0, &rd(&v_y0)?)?))));
if (lt(&(P::Int(len(chk(&v_segs)?)?)), &(P::Int(2)))? || (!(truthy(chk(&v_opens)?)) && lt(&(P::Int(len(chk(&v_segs)?)?)), &(P::Int(3)))?)) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
let _ = k(214);
let _ = slice(&(getitem_s(chk(&v_b)?, "text")?), &P::None, &P::Int(160))?;
let _ = P::Int(len(chk(&v_segs)?)?);
{ let mut it2353 = mkiter(&rd(&v_segs)?)?; while let Some(x2354) = it2353.next() {
v_g = x2354;
v_raw = meth(&(meth(&(k(5)), "join", &[rd(&v_g)?], &[])?), "strip", &[k(5)], &[])?;
v_nb = { let mut __o: Vec<(P, P)> = Vec::new();
'l2355: {
{ let en2358 = dict_entries(chk(&v_b)?)?; for (e2359k, e2359v) in en2358.into_iter() {
v_k__c428 = e2359k;
v_v__c428 = e2359v;
if !contains(&(k(215)), chk(&v_k__c428)?)? {
{ let __k = rd(&v_k__c428)?; let __v = rd(&v_v__c428)?; __o.push((__k, __v)); }
}
} }
}
dict_from(__o)? };
let a2360 = m_strip(chk(&v_raw)?, 3)?;
{ let __vv = a2360.clone(); setitem_s(chk(&v_nb)?, "text", __vv)?; }
if contains(&(meth(chk(&v_raw)?, "strip", &[k(216)], &[])?), &(k(212)))? {
let a2364 = { let mut __o: Vec<P> = Vec::new();
'l2361: {
{ let mut it2362 = mkiter(&meth(glr(177), "split", &[m_strip(chk(&v_raw)?, 3)?], &[])?)?; while let Some(x2363) = it2362.next() {
v_x__c429 = x2363;
__o.push(m_strip(chk(&v_x__c429)?, 3)?);
} }
}
list(__o) };
{ let __vv = a2364.clone(); setitem_s(chk(&v_nb)?, "cols", __vv)?; }
}
let _ = m_append(chk(&v_out)?, rd(&v_nb)?)?;
} }
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__lift_lead_title(mut v_blocks: P, mut v_body_sz: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_bi = P::Unb;
let mut v_c__c430 = P::Unb;
let mut v_c__c431 = P::Unb;
let mut v_c__c433 = P::Unb;
let mut v_c__c436 = P::Unb;
let mut v_c__c437 = P::Unb;
let mut v_c__c439 = P::Unb;
let mut v_c__c440 = P::Unb;
let mut v_fig = P::Unb;
let mut v_figa = P::Unb;
let mut v_figb = P::Unb;
let mut v_flat = P::Unb;
let mut v_i__c438 = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c432 = P::Unb;
let mut v_k__c434 = P::Unb;
let mut v_k__c437 = P::Unb;
let mut v_k__c438 = P::Unb;
let mut v_k__c439 = P::Unb;
let mut v_k__c440 = P::Unb;
let mut v_nc2 = P::Unb;
let mut v_ps = P::Unb;
let mut v_r__c435 = P::Unb;
let mut v_rest = P::Unb;
let mut v_row = P::Unb;
let mut v_rows = P::Unb;
let mut v_st = P::Unb;
let mut v_t = P::Unb;
let mut v_t2 = P::Unb;
let mut v_tc = P::Unb;
let mut v_txt = P::Unb;
{ let mut it2365 = mkiter(&v_blocks.clone())?; let mut cn2367: i64 = 0; while let Some(x2366) = it2365.next() {
v_bi = P::Int(cn2367);
v_b = x2366;
cn2367 += 1;
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), 3)?)) && !contains(&(k(217)), &(m_get_s(chk(&v_b)?, "role", Some(k(23)))?))?) {
return Ok(v_blocks.clone());
}
if !eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? {
continue;
}
v_rows = getitem_s(chk(&v_b)?, "rows")?;
if lt(&(P::Int(len(chk(&v_rows)?)?)), &(P::Int(3)))? {
return Ok(v_blocks.clone());
}
v_row = getitem(chk(&v_rows)?, &P::Int(0))?;
if truthy(&({ let mut __r = false;
'l2368: {
{ let mut it2369 = mkiter(&rd(&v_row)?)?; while let Some(x2370) = it2369.next() {
v_c__c430 = x2370;
if !eq(&(getitem_s(chk(&v_c__c430)?, "rs")?), &(P::Int(1)))? { __r = true; break 'l2368; }
} }
}
P::Bool(__r) })) {
return Ok(v_blocks.clone());
}
v_txt = { let mut __o: Vec<P> = Vec::new();
'l2371: {
{ let mut it2372 = mkiter(&rd(&v_row)?)?; while let Some(x2373) = it2372.next() {
v_c__c431 = x2373;
if truthy(&({ let mut __r = false;
'l2374: {
{ let mut it2375 = mkiter(&getitem_s(chk(&v_c__c431)?, "kids")?)?; while let Some(x2376) = it2375.next() {
v_k__c432 = x2376;
if (eq(&(getitem_s(chk(&v_k__c432)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v_k__c432)?, "text", Some(k(1)))?), 3)?))) { __r = true; break 'l2374; }
} }
}
P::Bool(__r) })) {
__o.push(rd(&v_c__c431)?);
}
} }
}
list(__o) };
if (!eq(&(P::Int(len(chk(&v_txt)?)?)), &(P::Int(1)))? || truthy(&({ let mut __r = false;
'l2377: {
{ let mut it2378 = mkiter(&rd(&v_row)?)?; while let Some(x2379) = it2378.next() {
v_c__c433 = x2379;
if is_none(&(f__row_flat(rd(&v_c__c433)?)?)) { __r = true; break 'l2377; }
} }
}
P::Bool(__r) }))) {
return Ok(v_blocks.clone());
}
v_flat = f__row_flat(getitem(chk(&v_txt)?, &P::Int(0))?)?;
v_ps = { let mut __o: Vec<P> = Vec::new();
'l2380: {
{ let mut it2381 = mkiter(&rd(&v_flat)?)?; while let Some(x2382) = it2381.next() {
v_k__c434 = x2382;
if eq(&(getitem_s(chk(&v_k__c434)?, "t")?), &(k(6)))? {
__o.push(rd(&v_k__c434)?);
}
} }
}
list(__o) };
if (!({ let c2383 = P::Int(2); let c2384 = P::Int(len(chk(&v_ps)?)?); if le(&c2383, &c2384)? { let c2385 = P::Int(4); le(&c2384, &c2385)? } else { false } }) || !eq(&(P::Int(len(chk(&v_ps)?)?)), &(P::Int(len(chk(&v_flat)?)?)))?) {
return Ok(v_blocks.clone());
}
{ let mut it2386 = mkiter(&rd(&v_ps)?)?; while let Some(x2387) = it2386.next() {
v_k = x2387;
v_st = { let b2388x0 = m_get_s(chk(&v_k)?, "style", None)?; if !truthy(&b2388x0) { dict_from(vec![])? } else { b2388x0 } };
v_t = m_strip(&(rx_sub(glr(29), &k(0), &getitem_s(chk(&v_k)?, "text")?, None)?), 3)?;
if (!((truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)) || ge(&(m_get_s(chk(&v_st)?, "size", Some(P::Int(0)))?), &(mul(glr(338), &v_body_sz)?))?)) || gt(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(100)))? || lt(&(P::Int(len(chk(&v_t)?)?)), &(P::Int(3)))? || truthy(&(m_rx(glr(249), 1, &rd(&v_t)?)?)) || truthy(&(m_get_s(chk(&v_k)?, "list", None)?)) || contains(&(m_strip(&(getitem_s(chk(&v_k)?, "text")?), 3)?), &(k(5)))?) {
return Ok(v_blocks.clone());
}
} }
v_rest = { let mut __o: Vec<P> = Vec::new();
'l2389: {
{ let mut it2390 = mkiter(&slice(chk(&v_rows)?, &P::Int(1), &P::None)?)?; while let Some(x2391) = it2390.next() {
v_r__c435 = x2391;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l2392: {
{ let mut it2393 = mkiter(&rd(&v_r__c435)?)?; while let Some(x2394) = it2393.next() {
v_c__c436 = x2394;
__o.push({ let __d = b_dict_copy(chk(&v_c__c436)?)?; setitem_s(&__d, "r", sub(&(getitem_s(chk(&v_c__c436)?, "r")?), &(P::Int(1)))?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) };
v_fig = { let mut __o: Vec<P> = Vec::new();
'l2395: {
{ let mut it2396 = mkiter(&rd(&v_row)?)?; while let Some(x2397) = it2396.next() {
v_c__c437 = x2397;
{ let mut it2398 = mkiter(&getitem_s(chk(&v_c__c437)?, "kids")?)?; while let Some(x2399) = it2398.next() {
v_k__c437 = x2399;
if eq(&(getitem_s(chk(&v_k__c437)?, "t")?), &(k(32)))? {
__o.push(rd(&v_k__c437)?);
}
} }
} }
}
list(__o) };
let a2400 = f__compact_cols(rd(&v_rest)?, P::Bool(false))?;
let u2401 = unpack(&a2400.clone(), 2)?;
v_rest = u2401[0].clone();
v_nc2 = u2401[1].clone();
v_t2 = { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "rows", rd(&v_rest)?)?; setitem_s(&__d, "ncols", { let b2402x0 = rd(&v_nc2)?; if !truthy(&b2402x0) { m_get_s(chk(&v_b)?, "ncols", None)? } else { b2402x0 } })?; __d };
let _ = k(218);
let _ = slice(&(m_strip(&(rx_sub(glr(29), &k(0), &getitem_s(&(getitem(chk(&v_ps)?, &P::Int(0))?), "text")?, None)?), 3)?), &P::None, &P::Int(80))?;
let _ = P::Int(len(chk(&v_ps)?)?);
v_ps = { let mut __o: Vec<P> = Vec::new();
'l2403: {
{ let mut it2404 = mkiter(&rd(&v_ps)?)?; let mut cn2406: i64 = 0; while let Some(x2405) = it2404.next() {
v_i__c438 = P::Int(cn2406);
v_k__c438 = x2405;
cn2406 += 1;
__o.push({ let __d = b_dict_copy(chk(&v_k__c438)?)?; setitem_s(&__d, "leadline", add(chk(&v_i__c438)?, &(P::Int(1)))?)?; __d });
} }
}
list(__o) };
if truthy(&(P::Bool(hconv(&(P::None), "leadfigord")?))) {
v_tc = getitem_s(&(getitem(chk(&v_txt)?, &P::Int(0))?), "c")?;
v_figb = { let mut __o: Vec<P> = Vec::new();
'l2407: {
{ let mut it2408 = mkiter(&list(b_sorted(items(chk(&v_row)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?))?; while let Some(x2409) = it2408.next() {
v_c__c439 = x2409;
if lt(&(getitem_s(chk(&v_c__c439)?, "c")?), chk(&v_tc)?)? {
{ let mut it2410 = mkiter(&getitem_s(chk(&v_c__c439)?, "kids")?)?; while let Some(x2411) = it2410.next() {
v_k__c439 = x2411;
if eq(&(getitem_s(chk(&v_k__c439)?, "t")?), &(k(32)))? {
__o.push(rd(&v_k__c439)?);
}
} }
}
} }
}
list(__o) };
v_figa = { let mut __o: Vec<P> = Vec::new();
'l2412: {
{ let mut it2413 = mkiter(&list(b_sorted(items(chk(&v_row)?)?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem_s(&v_c, "c")?)
})) }), false)?))?; while let Some(x2414) = it2413.next() {
v_c__c440 = x2414;
if gt(&(getitem_s(chk(&v_c__c440)?, "c")?), chk(&v_tc)?)? {
{ let mut it2415 = mkiter(&getitem_s(chk(&v_c__c440)?, "kids")?)?; while let Some(x2416) = it2415.next() {
v_k__c440 = x2416;
if eq(&(getitem_s(chk(&v_k__c440)?, "t")?), &(k(32)))? {
__o.push(rd(&v_k__c440)?);
}
} }
}
} }
}
list(__o) };
return Ok(add(&(add(&(add(&(add(&(add(&(slice(&v_blocks, &P::None, &rd(&v_bi)?)?), chk(&v_figb)?)?), chk(&v_ps)?)?), chk(&v_figa)?)?), &(list(vec![rd(&v_t2)?])))?), &(slice(&v_blocks, &add(chk(&v_bi)?, &(P::Int(1)))?, &P::None)?))?);
}
return Ok(add(&(add(&(add(&(add(&(slice(&v_blocks, &P::None, &rd(&v_bi)?)?), chk(&v_ps)?)?), chk(&v_fig)?)?), &(list(vec![rd(&v_t2)?])))?), &(slice(&v_blocks, &add(chk(&v_bi)?, &(P::Int(1)))?, &P::None)?))?);
} }
return Ok(v_blocks.clone());
Ok(P::None)
}

pub fn f__cell_key(mut v_cell: P) -> R<P> {
let c_out = Rc::new(RefCell::new(P::Unb));
let c_walk = Rc::new(RefCell::new(P::Unb));
cset(&c_out, list(vec![]));
cset(&c_walk, { let c_out = c_out.clone(); let c_walk = c_walk.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_kids = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_k = P::Unb;
{ let mut it2417 = mkiter(&v_kids.clone())?; while let Some(x2418) = it2417.next() {
v_k = x2418;
if eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(6)))? {
let _ = m_append(&(cget(&c_out)?), rx_sub(glr(29), &k(1), &m_get_s(chk(&v_k)?, "text", Some(k(1)))?, None)?)?;
} else {
if eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(32)))? {
let _ = m_append(&(cget(&c_out)?), k(219))?;
} else {
if eq(&(getitem_s(chk(&v_k)?, "t")?), &(k(20)))? {
let _ = call(&cget(&c_walk)?, &[getitem_s(chk(&v_k)?, "kids")?])?;
} else {
let _ = m_append(&(cget(&c_out)?), add(&(add(&(k(81)), &(getitem_s(chk(&v_k)?, "t")?))?), &(k(220)))?)?;
}
}
}
} }
Ok(P::None)
})) });
let _ = call(&cget(&c_walk)?, &[m_get_s(&v_cell, "kids", Some(list(vec![])))?])?;
return Ok(meth(&(k(1)), "join", &[cget(&c_out)?], &[])?);
Ok(P::None)
}

pub fn f__tab_cont(mut v_blocks: P) -> R<P> {
let mut v__sg = P::Unb;
let mut v_a = P::Unb;
let mut v_b = P::Unb;
let mut v_c__c442 = P::Unb;
let mut v_c__c443 = P::Unb;
let mut v_c__c445 = P::Unb;
let mut v_c__c446 = P::Unb;
let mut v_c__c447 = P::Unb;
let mut v_c__c448 = P::Unb;
let mut v_c__c449 = P::Unb;
let mut v_c__c451 = P::Unb;
let mut v_c__c452 = P::Unb;
let mut v_c__c453 = P::Unb;
let mut v_c__c454 = P::Unb;
let mut v_c__c455 = P::Unb;
let mut v_c__c457 = P::Unb;
let mut v_c__c458 = P::Unb;
let mut v_c__c460 = P::Unb;
let mut v_e__c441 = P::Unb;
let mut v_gap = P::Unb;
let mut v_gapn = P::Unb;
let mut v_h0 = P::Unb;
let mut v_h1 = P::Unb;
let mut v_j = P::Unb;
let mut v_ka = P::Unb;
let mut v_kb = P::Unb;
let mut v_n0 = P::Unb;
let mut v_nca = P::Unb;
let mut v_ncb = P::Unb;
let mut v_out = P::Unb;
let mut v_pb = P::Unb;
let mut v_r__c442 = P::Unb;
let mut v_r__c443 = P::Unb;
let mut v_r__c445 = P::Unb;
let mut v_r__c446 = P::Unb;
let mut v_r__c450 = P::Unb;
let mut v_r__c452 = P::Unb;
let mut v_r__c453 = P::Unb;
let mut v_r__c458 = P::Unb;
let mut v_r__c459 = P::Unb;
let mut v_ra = P::Unb;
let mut v_rb = P::Unb;
let mut v_rest = P::Unb;
let mut v_skip = P::Unb;
let mut v_x__c456 = P::Unb;
let mut v_x__c461 = P::Unb;
v_out = list(vec![]);
{ let mut it2419 = mkiter(&v_blocks.clone())?; while let Some(x2420) = it2419.next() {
v_b = x2420;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let a2421 = f__tab_cont(getitem_s(chk(&v_b)?, "kids")?)?;
{ let __vv = a2421.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
}
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? && ge(&(P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?)), &(P::Int(2)))? && !((truthy(&(getitem(glr(341), &P::Int(0))?)) && !(truthy(&(m_get_s(chk(&v_b)?, "cont", None)?)))))) {
v_j = sub(&(P::Int(len(chk(&v_out)?)?)), &(P::Int(1)))?;
while (ge(chk(&v_j)?, &(P::Int(0)))? && eq(&(getitem_s(&(getitem(chk(&v_out)?, &rd(&v_j)?)?), "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(&(getitem(chk(&v_out)?, &rd(&v_j)?)?), "text", Some(k(1)))?), 3)?))) && !(truthy(&(m_get_s(&(getitem(chk(&v_out)?, &rd(&v_j)?)?), "list", None)?)))) {
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
}
v_a = if ge(chk(&v_j)?, &(P::Int(0)))? { getitem(chk(&v_out)?, &rd(&v_j)?)? } else { P::None };
if (!is_none(chk(&v_a)?) && eq(&(getitem_s(chk(&v_a)?, "t")?), &(k(21)))? && ge(&(P::Int(len(&(getitem_s(chk(&v_a)?, "rows")?))?)), &(P::Int(2)))? && truthy(&(getitem(glr(340), &P::Int(0))?))) {
v_gap = slice(chk(&v_out)?, &add(chk(&v_j)?, &(P::Int(1)))?, &P::None)?;
v_gapn = add(&(P::Int(len(chk(&v_gap)?)?)), &({ let b2422x0 = m_get_s(chk(&v_b)?, "gapn", None)?; if !truthy(&b2422x0) { P::Int(0) } else { b2422x0 } }))?;
v_pb = { let b2423x0 = { let mut __r = false;
'l2424: {
{ let mut it2425 = mkiter(&rd(&v_gap)?)?; while let Some(x2426) = it2425.next() {
v_e__c441 = x2426;
if truthy(&(m_get_s(chk(&v_e__c441)?, "pbrk", None)?)) { __r = true; break 'l2424; }
} }
}
P::Bool(__r) }; if !truthy(&b2423x0) { let b2423x1 = P::Bool(truthy(&(m_get_s(chk(&v_b)?, "gappb", None)?))); if !truthy(&b2423x1) { P::Bool(truthy(&(m_get_s(chk(&v_b)?, "pbrk", None)?))) } else { b2423x1 } } else { b2423x0 } };
let a2427 = tup(vec![getitem_s(chk(&v_a)?, "rows")?, getitem_s(chk(&v_b)?, "rows")?]);
let u2428 = unpack(&a2427.clone(), 2)?;
v_ra = u2428[0].clone();
v_rb = u2428[1].clone();
v_nca = { let b2429x0 = m_get_s(chk(&v_a)?, "ncols", None)?; if !truthy(&b2429x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2430: {
{ let mut it2431 = mkiter(&rd(&v_ra)?)?; while let Some(x2432) = it2431.next() {
v_r__c442 = x2432;
{ let mut it2433 = mkiter(&rd(&v_r__c442)?)?; while let Some(x2434) = it2433.next() {
v_c__c442 = x2434;
__o.push(add(&(getitem_s(chk(&v_c__c442)?, "c")?), &(getitem_s(chk(&v_c__c442)?, "cs")?))?);
} }
} }
}
__o }, None, None, true)? } else { b2429x0 } };
v_ncb = { let b2435x0 = m_get_s(chk(&v_b)?, "ncols", None)?; if !truthy(&b2435x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2436: {
{ let mut it2437 = mkiter(&rd(&v_rb)?)?; while let Some(x2438) = it2437.next() {
v_r__c443 = x2438;
{ let mut it2439 = mkiter(&rd(&v_r__c443)?)?; while let Some(x2440) = it2439.next() {
v_c__c443 = x2440;
__o.push(add(&(getitem_s(chk(&v_c__c443)?, "c")?), &(getitem_s(chk(&v_c__c443)?, "cs")?))?);
} }
} }
}
__o }, None, None, true)? } else { b2435x0 } };
v__sg = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_row = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_c__c444 = P::Unb;
let mut v_x__c444 = P::Unb;
return Ok({ let mut __o: Vec<P> = Vec::new();
'l2441: {
{ let mut it2442 = mkiter(&v_row.clone())?; while let Some(x2443) = it2442.next() {
v_c__c444 = x2443;
{ let mut it2444 = mkiter(&tup(vec![getitem_s(chk(&v_c__c444)?, "c")?, add(&(getitem_s(chk(&v_c__c444)?, "c")?), &(getitem_s(chk(&v_c__c444)?, "cs")?))?]))?; while let Some(x2445) = it2444.next() {
v_x__c444 = x2445;
__o.push(rd(&v_x__c444)?);
} }
} }
}
set_from(__o)? });
Ok(P::None)
})) };
if ((eq(chk(&v_gapn)?, &(P::Int(0)))? || (eq(chk(&v_gapn)?, &(P::Int(1)))? && truthy(chk(&v_pb)?))) && eq(chk(&v_nca)?, chk(&v_ncb)?)? && ge(chk(&v_nca)?, &(P::Int(2)))? && truthy(chk(&v_pb)?) && ge(&(P::Int(len(&(getitem(chk(&v_rb)?, &P::Int(0))?))?)), &(P::Int(2)))? && eq(&(call(&rd(&v__sg)?, &[getitem(chk(&v_ra)?, &P::Int(-1))?])?), &(call(&rd(&v__sg)?, &[getitem(chk(&v_rb)?, &P::Int(0))?])?))? && !(truthy(&({ let mut __r = false;
'l2446: {
{ let mut it2447 = mkiter(&rd(&v_ra)?)?; while let Some(x2448) = it2447.next() {
v_r__c445 = x2448;
{ let mut it2449 = mkiter(&rd(&v_r__c445)?)?; while let Some(x2450) = it2449.next() {
v_c__c445 = x2450;
if gt(&(add(&(getitem_s(chk(&v_c__c445)?, "r")?), &(getitem_s(chk(&v_c__c445)?, "rs")?))?), &(P::Int(len(chk(&v_ra)?)?)))? { __r = true; break 'l2446; }
} }
} }
}
P::Bool(__r) }))) && !(truthy(&({ let mut __r = false;
'l2451: {
{ let mut it2452 = mkiter(&rd(&v_rb)?)?; while let Some(x2453) = it2452.next() {
v_r__c446 = x2453;
{ let mut it2454 = mkiter(&rd(&v_r__c446)?)?; while let Some(x2455) = it2454.next() {
v_c__c446 = x2455;
if gt(&(add(&(getitem_s(chk(&v_c__c446)?, "r")?), &(getitem_s(chk(&v_c__c446)?, "rs")?))?), &(P::Int(len(chk(&v_rb)?)?)))? { __r = true; break 'l2451; }
} }
} }
}
P::Bool(__r) })))) {
v_n0 = P::Int(len(chk(&v_ra)?)?);
v_skip = P::Int(0);
if (ge(&(P::Int(len(chk(&v_rb)?)?)), &(P::Int(2)))? && truthy(&({ let mut __r = true;
'l2456: {
{ let mut it2457 = mkiter(&getitem(chk(&v_rb)?, &P::Int(0))?)?; while let Some(x2458) = it2457.next() {
v_c__c447 = x2458;
if !(eq(&(getitem_s(chk(&v_c__c447)?, "rs")?), &(P::Int(1)))?) { __r = false; break 'l2456; }
} }
}
P::Bool(__r) })) && eq(&({ let mut __o: Vec<P> = Vec::new();
'l2459: {
{ let mut it2460 = mkiter(&getitem(chk(&v_ra)?, &P::Int(0))?)?; while let Some(x2461) = it2460.next() {
v_c__c448 = x2461;
__o.push(tup(vec![getitem_s(chk(&v_c__c448)?, "c")?, getitem_s(chk(&v_c__c448)?, "cs")?, f__cell_key(rd(&v_c__c448)?)?]));
} }
}
list(__o) }), &({ let mut __o: Vec<P> = Vec::new();
'l2462: {
{ let mut it2463 = mkiter(&getitem(chk(&v_rb)?, &P::Int(0))?)?; while let Some(x2464) = it2463.next() {
v_c__c449 = x2464;
__o.push(tup(vec![getitem_s(chk(&v_c__c449)?, "c")?, getitem_s(chk(&v_c__c449)?, "cs")?, f__cell_key(rd(&v_c__c449)?)?]));
} }
}
list(__o) }))?) {
v_skip = P::Int(1);
}
v_rest = { let mut __o: Vec<P> = Vec::new();
'l2465: {
{ let mut it2466 = mkiter(&slice(chk(&v_rb)?, &rd(&v_skip)?, &P::None)?)?; while let Some(x2467) = it2466.next() {
v_r__c450 = x2467;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l2468: {
{ let mut it2469 = mkiter(&rd(&v_r__c450)?)?; while let Some(x2470) = it2469.next() {
v_c__c451 = x2470;
__o.push({ let __d = b_dict_copy(chk(&v_c__c451)?)?; setitem_s(&__d, "r", sub(&(add(&(getitem_s(chk(&v_c__c451)?, "r")?), chk(&v_n0)?)?), chk(&v_skip)?)?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) };
let a2471 = { let __d = b_dict_copy(chk(&v_a)?)?; setitem_s(&__d, "rows", add(chk(&v_ra)?, chk(&v_rest)?)?)?; __d };
{ let __vv = a2471.clone(); setitem(chk(&v_out)?, &rd(&v_j)?, __vv)?; }
del_slice(chk(&v_out)?, &add(chk(&v_j)?, &(P::Int(1)))?, &P::None)?;
let _ = k(221);
let _ = k(222);
let _ = P::Int(len(chk(&v_rb)?)?);
continue;
}
if (ge(chk(&v_gapn)?, &(P::Int(1)))? && !((eq(chk(&v_gapn)?, &(P::Int(1)))? && truthy(chk(&v_pb)?)))) {
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
continue;
}
}
if (!is_none(chk(&v_a)?) && eq(&(getitem_s(chk(&v_a)?, "t")?), &(k(21)))? && ge(&(P::Int(len(&(getitem_s(chk(&v_a)?, "rows")?))?)), &(P::Int(2)))?) {
let a2472 = tup(vec![getitem_s(chk(&v_a)?, "rows")?, getitem_s(chk(&v_b)?, "rows")?]);
let u2473 = unpack(&a2472.clone(), 2)?;
v_ra = u2473[0].clone();
v_rb = u2473[1].clone();
v_nca = { let b2474x0 = m_get_s(chk(&v_a)?, "ncols", None)?; if !truthy(&b2474x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2475: {
{ let mut it2476 = mkiter(&rd(&v_ra)?)?; while let Some(x2477) = it2476.next() {
v_r__c452 = x2477;
{ let mut it2478 = mkiter(&rd(&v_r__c452)?)?; while let Some(x2479) = it2478.next() {
v_c__c452 = x2479;
__o.push(add(&(getitem_s(chk(&v_c__c452)?, "c")?), &(getitem_s(chk(&v_c__c452)?, "cs")?))?);
} }
} }
}
__o }, None, None, true)? } else { b2474x0 } };
v_ncb = { let b2480x0 = m_get_s(chk(&v_b)?, "ncols", None)?; if !truthy(&b2480x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2481: {
{ let mut it2482 = mkiter(&rd(&v_rb)?)?; while let Some(x2483) = it2482.next() {
v_r__c453 = x2483;
{ let mut it2484 = mkiter(&rd(&v_r__c453)?)?; while let Some(x2485) = it2484.next() {
v_c__c453 = x2485;
__o.push(add(&(getitem_s(chk(&v_c__c453)?, "c")?), &(getitem_s(chk(&v_c__c453)?, "cs")?))?);
} }
} }
}
__o }, None, None, true)? } else { b2480x0 } };
let a2486 = tup(vec![getitem(chk(&v_ra)?, &P::Int(0))?, getitem(chk(&v_rb)?, &P::Int(0))?]);
let u2487 = unpack(&a2486.clone(), 2)?;
v_h0 = u2487[0].clone();
v_h1 = u2487[1].clone();
v_ka = { let mut __o: Vec<P> = Vec::new();
'l2488: {
{ let mut it2489 = mkiter(&rd(&v_h0)?)?; while let Some(x2490) = it2489.next() {
v_c__c454 = x2490;
__o.push(tup(vec![getitem_s(chk(&v_c__c454)?, "c")?, getitem_s(chk(&v_c__c454)?, "cs")?, f__cell_key(rd(&v_c__c454)?)?]));
} }
}
list(__o) };
v_kb = { let mut __o: Vec<P> = Vec::new();
'l2491: {
{ let mut it2492 = mkiter(&rd(&v_h1)?)?; while let Some(x2493) = it2492.next() {
v_c__c455 = x2493;
__o.push(tup(vec![getitem_s(chk(&v_c__c455)?, "c")?, getitem_s(chk(&v_c__c455)?, "cs")?, f__cell_key(rd(&v_c__c455)?)?]));
} }
}
list(__o) };
if (eq(chk(&v_nca)?, chk(&v_ncb)?)? && eq(chk(&v_ka)?, chk(&v_kb)?)? && ge(&(P::Int(len(chk(&v_ra)?)?)), &(P::Int(3)))? && ge(chk(&v_nca)?, &(P::Int(2)))? && ge(&(P::Int(len(chk(&v_h0)?)?)), &(P::Int(2)))? && truthy(&({ let mut __r = true;
'l2494: {
{ let mut it2495 = mkiter(&rd(&v_ka)?)?; while let Some(x2496) = it2495.next() {
v_x__c456 = x2496;
if !(truthy(&(rx_sub(glr(178), &k(1), &getitem(chk(&v_x__c456)?, &P::Int(2))?, None)?))) { __r = false; break 'l2494; }
} }
}
P::Bool(__r) })) && truthy(&({ let mut __r = true;
'l2497: {
{ let mut it2498 = mkiter(&add(chk(&v_h0)?, chk(&v_h1)?)?)?; while let Some(x2499) = it2498.next() {
v_c__c457 = x2499;
if !(eq(&(getitem_s(chk(&v_c__c457)?, "rs")?), &(P::Int(1)))?) { __r = false; break 'l2497; }
} }
}
P::Bool(__r) })) && ge(&(P::Int(len(chk(&v_rb)?)?)), &(P::Int(2)))? && !(truthy(&({ let mut __r = false;
'l2500: {
{ let mut it2501 = mkiter(&rd(&v_ra)?)?; while let Some(x2502) = it2501.next() {
v_r__c458 = x2502;
{ let mut it2503 = mkiter(&rd(&v_r__c458)?)?; while let Some(x2504) = it2503.next() {
v_c__c458 = x2504;
if gt(&(add(&(getitem_s(chk(&v_c__c458)?, "r")?), &(getitem_s(chk(&v_c__c458)?, "rs")?))?), &(P::Int(len(chk(&v_ra)?)?)))? { __r = true; break 'l2500; }
} }
} }
}
P::Bool(__r) })))) {
v_n0 = P::Int(len(chk(&v_ra)?)?);
v_rest = { let mut __o: Vec<P> = Vec::new();
'l2505: {
{ let mut it2506 = mkiter(&slice(chk(&v_rb)?, &P::Int(1), &P::None)?)?; while let Some(x2507) = it2506.next() {
v_r__c459 = x2507;
__o.push({ let mut __o: Vec<P> = Vec::new();
'l2508: {
{ let mut it2509 = mkiter(&rd(&v_r__c459)?)?; while let Some(x2510) = it2509.next() {
v_c__c460 = x2510;
__o.push({ let __d = b_dict_copy(chk(&v_c__c460)?)?; setitem_s(&__d, "r", add(&(sub(&(getitem_s(chk(&v_c__c460)?, "r")?), &(P::Int(1)))?), chk(&v_n0)?)?)?; __d });
} }
}
list(__o) });
} }
}
list(__o) };
let a2511 = { let __d = b_dict_copy(chk(&v_a)?)?; setitem_s(&__d, "rows", add(chk(&v_ra)?, chk(&v_rest)?)?)?; __d };
{ let __vv = a2511.clone(); setitem(chk(&v_out)?, &rd(&v_j)?, __vv)?; }
del_slice(chk(&v_out)?, &add(chk(&v_j)?, &(P::Int(1)))?, &P::None)?;
let _ = k(223);
let _ = slice(&(meth(&(k(1)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l2512: {
{ let mut it2513 = mkiter(&rd(&v_ka)?)?; while let Some(x2514) = it2513.next() {
v_x__c461 = x2514;
__o.push(getitem(chk(&v_x__c461)?, &P::Int(2))?);
} }
}
list(__o) }], &[])?), &P::None, &P::Int(60))?;
continue;
}
}
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__hwp_onepage_hf(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_b__c462 = P::Unb;
let mut v_b__c463 = P::Unb;
let mut v_b__c464 = P::Unb;
let mut v_b__c465 = P::Unb;
let mut v_hf = P::Unb;
let mut v_keep = P::Unb;
let mut v_nb = P::Unb;
let mut v_pg = P::Unb;
let mut v_tail = P::Unb;
let mut v_tx = P::Unb;
v_pg = { let mut __o: Vec<P> = Vec::new();
'l2515: {
{ let mut it2516 = mkiter(&v_blocks.clone())?; while let Some(x2517) = it2516.next() {
v_b__c462 = x2517;
if (truthy(&(P::Bool(b_isinstance(chk(&v_b__c462)?, &(P::Type(Ty::Dict)))?))) && eq(&(m_get_s(chk(&v_b__c462)?, "t", None)?), &(k(6)))?) {
__o.push(m_get_s(chk(&v_b__c462)?, "page", Some(P::Int(1)))?);
}
} }
}
set_from(__o)? };
v_hf = { let mut __o: Vec<P> = Vec::new();
'l2518: {
{ let mut it2519 = mkiter(&v_blocks.clone())?; while let Some(x2520) = it2519.next() {
v_b__c463 = x2520;
if (eq(&(m_get_s(chk(&v_b__c463)?, "t", None)?), &(k(6)))? && contains(&(k(200)), &(m_get_s(chk(&v_b__c463)?, "role", None)?))?) {
__o.push(rd(&v_b__c463)?);
}
} }
}
list(__o) };
if (!(truthy(chk(&v_hf)?)) || gt(&(b_minmax(items(&({ let b2521x0 = rd(&v_pg)?; if !truthy(&b2521x0) { set_from(vec![P::Int(1)])? } else { b2521x0 } }))?, None, None, true)?), &(P::Int(1)))? || truthy(&({ let mut __r = false;
'l2522: {
{ let mut it2523 = mkiter(&v_blocks.clone())?; while let Some(x2524) = it2523.next() {
v_b__c464 = x2524;
if eq(&(m_get_s(chk(&v_b__c464)?, "t", None)?), &(k(224)))? { __r = true; break 'l2522; }
} }
}
P::Bool(__r) }))) {
return Ok(v_blocks.clone());
}
if gt(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2525: {
{ let mut it2526 = mkiter(&v_blocks.clone())?; while let Some(x2527) = it2526.next() {
v_b__c465 = x2527;
if (eq(&(m_get_s(chk(&v_b__c465)?, "t", None)?), &(k(6)))? && !contains(&(k(200)), &(m_get_s(chk(&v_b__c465)?, "role", None)?))?) {
__o.push(P::Int(len(&(m_get_s(chk(&v_b__c465)?, "text", Some(k(1)))?))?));
}
} }
}
__o }, None)?), &(P::Int(3500)))? {
return Ok(v_blocks.clone());
}
let a2528 = tup(vec![list(vec![]), list(vec![])]);
let u2529 = unpack(&a2528.clone(), 2)?;
v_keep = u2529[0].clone();
v_tail = u2529[1].clone();
{ let mut it2530 = mkiter(&v_blocks.clone())?; while let Some(x2531) = it2530.next() {
v_b = x2531;
if contains(chk(&v_hf)?, chk(&v_b)?)? {
v_tx = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_b)?, "text", Some(k(1)))?, None)?), 3)?;
if (lt(&(P::Int(len(chk(&v_tx)?)?)), &(P::Int(3)))? || gt(&(P::Int(len(chk(&v_tx)?)?)), &(P::Int(160)))? || truthy(&(m_rx(glr(180), 2, &rd(&v_tx)?)?)) || truthy(&(m_rx(glr(342), 1, &rd(&v_tx)?)?))) {
let _ = m_append(chk(&v_keep)?, rd(&v_b)?)?;
continue;
}
v_nb = { let __d = b_dict_copy(chk(&v_b)?)?; setitem_s(&__d, "role", k(23))?; setitem_s(&__d, "text", rd(&v_tx)?)?; __d };
let _ = k(225);
let _ = slice(chk(&v_tx)?, &P::None, &P::Int(60))?;
let _ = m_append(&(if eq(&(getitem_s(chk(&v_b)?, "role")?), &(k(226)))? { rd(&v_tail)? } else { rd(&v_keep)? }), rd(&v_nb)?)?;
} else {
let _ = m_append(chk(&v_keep)?, rd(&v_b)?)?;
}
} }
return Ok(add(chk(&v_keep)?, chk(&v_tail)?)?);
Ok(P::None)
}

pub fn f__stamp_srcrows(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_c__c466 = P::Unb;
let mut v_row__c466 = P::Unb;
{ let mut it2532 = mkiter(&v_blocks.clone())?; while let Some(x2533) = it2532.next() {
v_b = x2533;
if !(truthy(&(P::Bool(b_isinstance(chk(&v_b)?, &(P::Type(Ty::Dict)))?)))) {
continue;
}
if (eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(21)))? && !contains(chk(&v_b)?, &(k(227)))?) {
let a2539 = b_minmax(vec![P::Int(len(&(m_get_s(chk(&v_b)?, "rows", Some(list(vec![])))?))?), b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2534: {
{ let mut it2535 = mkiter(&m_get_s(chk(&v_b)?, "rows", Some(list(vec![])))?)?; while let Some(x2536) = it2535.next() {
v_row__c466 = x2536;
{ let mut it2537 = mkiter(&rd(&v_row__c466)?)?; while let Some(x2538) = it2537.next() {
v_c__c466 = x2538;
__o.push(m_get_s(chk(&v_c__c466)?, "rs", Some(P::Int(1)))?);
} }
} }
}
__o }, None, Some(&P::Int(1)), true)?], None, None, true)?;
{ let __vv = a2539.clone(); setitem_s(chk(&v_b)?, "_srcrows", __vv)?; }
}
if eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(20)))? {
let _ = f__stamp_srcrows(m_get_s(chk(&v_b)?, "kids", Some(list(vec![])))?)?;
}
} }
return Ok(v_blocks.clone());
Ok(P::None)
}

pub fn f_infer(mut v_blocks: P, mut v_cfg: P) -> R<P> {
let c_cfg = Rc::new(RefCell::new(v_cfg.clone()));
let mut v_SZ = P::Unb;
let mut v__ = P::Unb;
let mut v__bandbb = P::Unb;
let mut v__body = P::Unb;
let mut v__box_title = P::Unb;
let c__boxes = Rc::new(RefCell::new(P::Unb));
let mut v__bs = P::Unb;
let mut v__c = P::Unb;
let mut v__c0 = P::Unb;
let mut v__c1 = P::Unb;
let c__cued = Rc::new(RefCell::new(P::Unb));
let mut v__drop = P::Unb;
let mut v__eauth = P::Unb;
let mut v__epauth = P::Unb;
let mut v__epfirst = P::Unb;
let mut v__f = P::Unb;
let mut v__f0 = P::Unb;
let mut v__faq_q = P::Unb;
let mut v__fc = P::Unb;
let mut v__flat = P::Unb;
let mut v__fp = P::Unb;
let mut v__ft = P::Unb;
let mut v__hauth = P::Unb;
let mut v__hs_first = P::Unb;
let mut v__hs_l = P::Unb;
let mut v__i0 = P::Unb;
let mut v__ix = P::Unb;
let mut v__kcl = P::Unb;
let mut v__keep = P::Unb;
let mut v__kid_run = P::Unb;
let mut v__ld = P::Unb;
let mut v__lead = P::Unb;
let c__lh_n = Rc::new(RefCell::new(P::Unb));
let mut v__li = P::Unb;
let mut v__longh_ok = P::Unb;
let mut v__lv = P::Unb;
let mut v__map = P::Unb;
let mut v__n2 = P::Unb;
let mut v__na = P::Unb;
let mut v__nface = P::Unb;
let mut v__nk = P::Unb;
let mut v__np = P::Unb;
let mut v__ns = P::Unb;
let mut v__nshape = P::Unb;
let mut v__nt = P::Unb;
let mut v__numre = P::Unb;
let mut v__nx = P::Unb;
let mut v__odthk_ok = P::Unb;
let mut v__ok = P::Unb;
let mut v__okl = P::Unb;
let c__ol = Rc::new(RefCell::new(P::Unb));
let mut v__oth = P::Unb;
let mut v__pd = P::Unb;
let mut v__pi = P::Unb;
let mut v__pos = P::Unb;
let mut v__pp = P::Unb;
let mut v__pre = P::Unb;
let mut v__pv = P::Unb;
let mut v__s0 = P::Unb;
let mut v__s1 = P::Unb;
let mut v__snm = P::Unb;
let mut v__t = P::Unb;
let mut v__t0 = P::Unb;
let mut v__t1 = P::Unb;
let mut v__tol = P::Unb;
let mut v__tph = P::Unb;
let mut v__xf = P::Unb;
let mut v_a = P::Unb;
let mut v_a_st = P::Unb;
let mut v_add = P::Unb;
let mut v_after_toc = P::Unb;
let mut v_att_br = P::Unb;
let mut v_attach = P::Unb;
let mut v_b = P::Unb;
let mut v_b2 = P::Unb;
let mut v_b__c467 = P::Unb;
let mut v_b__c471 = P::Unb;
let mut v_b__c472 = P::Unb;
let mut v_b__c474 = P::Unb;
let mut v_b__c476 = P::Unb;
let mut v_b__c477 = P::Unb;
let mut v_b__c483 = P::Unb;
let mut v_big = P::Unb;
let mut v_bm = P::Unb;
let c_body_bold = Rc::new(RefCell::new(P::Unb));
let mut v_body_font = P::Unb;
let c_body_sz = Rc::new(RefCell::new(P::Unb));
let mut v_boldish = P::Unb;
let c_box_of = Rc::new(RefCell::new(P::Unb));
let c_branks = Rc::new(RefCell::new(P::Unb));
let mut v_bs = P::Unb;
let mut v_c = P::Unb;
let mut v_c__c468 = P::Unb;
let mut v_c__c469 = P::Unb;
let mut v_c__c501 = P::Unb;
let mut v_c__c503 = P::Unb;
let mut v_c__c507 = P::Unb;
let mut v_c__c509 = P::Unb;
let mut v_c__c510 = P::Unb;
let mut v_c__c512 = P::Unb;
let mut v_c__c513 = P::Unb;
let mut v_c__c514 = P::Unb;
let mut v_c__c515 = P::Unb;
let mut v_c__c516 = P::Unb;
let mut v_c__c517 = P::Unb;
let mut v_c__c518 = P::Unb;
let mut v_c__c519 = P::Unb;
let mut v_c__c520 = P::Unb;
let mut v_c__c529 = P::Unb;
let mut v_c__c530 = P::Unb;
let mut v_c__c533 = P::Unb;
let mut v_c__c534 = P::Unb;
let mut v_c__c535 = P::Unb;
let mut v_c__c540 = P::Unb;
let mut v_c__c541 = P::Unb;
let mut v_c__c542 = P::Unb;
let mut v_c__c543 = P::Unb;
let mut v_c__c544 = P::Unb;
let mut v_c__c545 = P::Unb;
let mut v_c__c546 = P::Unb;
let mut v_c__c547 = P::Unb;
let c_cands = Rc::new(RefCell::new(P::Unb));
let mut v_ch = P::Unb;
let mut v_ch__c495 = P::Unb;
let mut v_ch__c500 = P::Unb;
let mut v_chains = P::Unb;
let mut v_cleanup = P::Unb;
let mut v_expl_ok = P::Unb;
let mut v_explicit = P::Unb;
let mut v_fa = P::Unb;
let mut v_fam = P::Unb;
let mut v_faq_ids = P::Unb;
let mut v_fb = P::Unb;
let mut v_first_p = P::Unb;
let mut v_floor = P::Unb;
let mut v_fs = P::Unb;
let mut v_g__c470 = P::Unb;
let mut v_good = P::Unb;
let mut v_grp = P::Unb;
let mut v_have = P::Unb;
let c_hc_boxhead = Rc::new(RefCell::new(P::Unb));
let c_hc_boxtitle = Rc::new(RefCell::new(P::Unb));
let mut v_hf = P::Unb;
let mut v_hk = P::Unb;
let mut v_hn = P::Unb;
let mut v_hnum_fams = P::Unb;
let mut v_i = P::Unb;
let mut v_i__c483 = P::Unb;
let mut v_ia = P::Unb;
let mut v_ib = P::Unb;
let mut v_ids = P::Unb;
let mut v_inhhead = P::Unb;
let mut v_j__c486 = P::Unb;
let mut v_j__c494 = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c505 = P::Unb;
let mut v_k__c531 = P::Unb;
let mut v_k__c533 = P::Unb;
let mut v_keep = P::Unb;
let mut v_keys = P::Unb;
let mut v_l1 = P::Unb;
let mut v_l2 = P::Unb;
let mut v_ladder_depth = P::Unb;
let mut v_last = P::Unb;
let mut v_lead = P::Unb;
let mut v_li = P::Unb;
let mut v_ls = P::Unb;
let mut v_lv = P::Unb;
let mut v_m = P::Unb;
let mut v_mast = P::Unb;
let mut v_mk = P::Unb;
let mut v_mm = P::Unb;
let mut v_msz = P::Unb;
let mut v_mx = P::Unb;
let mut v_n = P::Unb;
let mut v_n__c504 = P::Unb;
let mut v_n__c508 = P::Unb;
let mut v_n__c511 = P::Unb;
let mut v_n__c521 = P::Unb;
let mut v_n__c524 = P::Unb;
let mut v_n__c527 = P::Unb;
let mut v_n_st = P::Unb;
let mut v_nsz = P::Unb;
let mut v_numhead = P::Unb;
let mut v_numsib = P::Unb;
let mut v_nx = P::Unb;
let mut v_nxt = P::Unb;
let mut v_ok = P::Unb;
let mut v_one = P::Unb;
let mut v_one0 = P::Unb;
let mut v_one_c = P::Unb;
let c_order = Rc::new(RefCell::new(P::Unb));
let mut v_paras = P::Unb;
let mut v_pi = P::Unb;
let mut v_plain = P::Unb;
let mut v_prev = P::Unb;
let mut v_pv = P::Unb;
let mut v_rid = P::Unb;
let mut v_sa = P::Unb;
let mut v_sb = P::Unb;
let c_seq = Rc::new(RefCell::new(P::Unb));
let mut v_sh = P::Unb;
let mut v_sib = P::Unb;
let mut v_sn = P::Unb;
let mut v_src = P::Unb;
let mut v_st = P::Unb;
let mut v_sz = P::Unb;
let mut v_title_p = P::Unb;
let mut v_txt = P::Unb;
let mut v_v = P::Unb;
let mut v_v__c505 = P::Unb;
let mut v_x = P::Unb;
let mut v_x__c475 = P::Unb;
let mut v_x__c478 = P::Unb;
let mut v_x__c479 = P::Unb;
let mut v_x__c480 = P::Unb;
let mut v_x__c481 = P::Unb;
let mut v_x__c484 = P::Unb;
let mut v_x__c485 = P::Unb;
let mut v_x__c486 = P::Unb;
let mut v_x__c487 = P::Unb;
let mut v_x__c488 = P::Unb;
let mut v_x__c489 = P::Unb;
let mut v_x__c490 = P::Unb;
let mut v_x__c491 = P::Unb;
let mut v_x__c492 = P::Unb;
let mut v_x__c493 = P::Unb;
let mut v_x__c496 = P::Unb;
let mut v_x__c498 = P::Unb;
let mut v_x__c499 = P::Unb;
let mut v_x__c502 = P::Unb;
let mut v_x__c504 = P::Unb;
let mut v_x__c506 = P::Unb;
let mut v_x__c508 = P::Unb;
let mut v_x__c511 = P::Unb;
let mut v_x__c521 = P::Unb;
let mut v_x__c522 = P::Unb;
let mut v_x__c523 = P::Unb;
let mut v_x__c524 = P::Unb;
let mut v_x__c525 = P::Unb;
let mut v_x__c526 = P::Unb;
let mut v_x__c527 = P::Unb;
let mut v_x__c528 = P::Unb;
let mut v_x__c531 = P::Unb;
let mut v_x__c532 = P::Unb;
let mut v_y__c497 = P::Unb;
cset(&c_cfg, { let b2540x0 = cget(&c_cfg)?; if !truthy(&b2540x0) { dict_from(vec![])? } else { b2540x0 } });
let a2541 = m_get_s(&(cget(&c_cfg)?), "_fmt", None)?;
{ let __vv = a2541.clone(); setitem(glr(265), &P::Int(0), __vv)?; }
if truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "onerowtext")?))) {
v_blocks = f__stamp_srcrows(v_blocks.clone())?;
}
v_SZ = m_get_s(&(cget(&c_cfg)?), "size_ratio", Some(P::Float(f64::from_bits(0x3ff2666666666666))))?;
v_blocks = f_split_item_lines(v_blocks.clone())?;
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwonepagehf")?))) && eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(119)))?) {
v_blocks = f__hwp_onepage_hf(v_blocks.clone())?;
}
let a2543 = { let b2542x0 = P::Bool(hconv(&(cget(&c_cfg)?), "tabsep24")?); if truthy(&b2542x0) { P::Bool(contains(&(k(183)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) } else { b2542x0 } };
{ let __vv = a2543.clone(); setitem(glr(340), &P::Int(0), __vv)?; }
let a2545 = { let b2544x0 = P::Bool(hconv(&(cget(&c_cfg)?), "odtsep")?); if truthy(&b2544x0) { P::Bool(eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(19)))?) } else { b2544x0 } };
{ let __vv = a2545.clone(); setitem(glr(341), &P::Int(0), __vv)?; }
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "tabcont")?))) && contains(&(k(228)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_blocks = f__tab_cont(v_blocks.clone())?;
}
if truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "tabprose")?))) {
v_blocks = f__lift_prose_rows(v_blocks.clone())?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "gapsplit")?))) && (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(19)))? || (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "gapsplitx")?))) && contains(&(k(229)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?))) {
v_blocks = f__gap_split(v_blocks.clone())?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwptitlecell")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_blocks = f__hwp_titlecell(v_blocks.clone())?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwptitletab")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_blocks = f__hwp_titletab(v_blocks.clone())?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "brktab")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_blocks = f__hwp_brktab(v_blocks.clone())?;
}
if !(truthy(&(m_get_s(&(cget(&c_cfg)?), "no_degen", None)?))) {
v_blocks = f_degen_tables(f_tab_tables(v_blocks.clone())?, P::Bool(false))?;
}
let a2546 = f_body_style(v_blocks.clone())?;
let u2547 = unpack(&a2546.clone(), 2)?;
cset(&c_body_sz, u2547[0].clone());
cset(&c_body_bold, u2547[1].clone());
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwpmastlbl")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_blocks = f__hwp_mastlabel(v_blocks.clone())?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwpembargo")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_blocks = f__hwp_embargo(v_blocks.clone())?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwpclosers")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_blocks = f__hwp_closers(v_blocks.clone(), P::Bool(hconv(&(cget(&c_cfg)?), "hwpsig")?))?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwptsplit")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_blocks = f__hwp_titlesplit(v_blocks.clone(), cget(&c_body_sz)?, P::None, P::None)?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwpart")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_blocks = f__hwp_artsplit(v_blocks.clone(), P::None)?;
}
v_blocks = f__lift_title_rows(v_blocks.clone(), cget(&c_body_sz)?)?;
if truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "leadtitle")?))) {
v_blocks = f__lift_lead_title(v_blocks.clone(), cget(&c_body_sz)?)?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "tocref")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_ids = f__tocref_ids(v_blocks.clone())?;
{ let mut it2548 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x2549) = it2548.next() {
let u2550 = unpack(&x2549, 2)?;
v_b = u2550[0].clone();
v__ = u2550[1].clone();
if contains(chk(&v_ids)?, &(id_of(chk(&v_b)?)?))? {
let a2551 = P::Bool(true);
{ let __vv = a2551.clone(); setitem_s(chk(&v_b)?, "_tocref", __vv)?; }
}
} }
} else {
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "tocreflist")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_ids = f__tocref_ids(v_blocks.clone())?;
{ let mut it2552 = mkiter(&f__iter_paras(v_blocks.clone(), P::Bool(true))?)?; while let Some(x2553) = it2552.next() {
let u2554 = unpack(&x2553, 2)?;
v_b = u2554[0].clone();
v__ = u2554[1].clone();
if (contains(chk(&v_ids)?, &(id_of(chk(&v_b)?)?))? && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && truthy(&(m_rx(glr(181), 0, &m_get_s(chk(&v_b)?, "text", Some(k(1)))?)?))) {
let a2555 = P::Bool(true);
{ let __vv = a2555.clone(); setitem_s(chk(&v_b)?, "_tocref", __vv)?; }
}
} }
}
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwxformrow")?))) && eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(25)))?) {
v_blocks = f__rulea_peel(v_blocks.clone())?;
}
if truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "tabhead")?))) {
v_blocks = f__lift_head_rows(v_blocks.clone())?;
}
let a2557 = { let b2556x0 = P::Bool(hconv(&(cget(&c_cfg)?), "titlesz")?); if truthy(&b2556x0) { P::Bool(!(truthy(&(m_get_s(&(cget(&c_cfg)?), "slides", None)?)))) } else { b2556x0 } };
{ let __vv = a2557.clone(); setitem(glr(318), &P::Int(0), __vv)?; }
let a2559 = { let b2558x0 = P::Bool(hconv(&(cget(&c_cfg)?), "hmerge2")?); if truthy(&b2558x0) { let b2558x1 = P::Bool(!(truthy(&(m_get_s(&(cget(&c_cfg)?), "slides", None)?)))); if truthy(&b2558x1) { P::Bool(contains(&(k(114)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) } else { b2558x1 } } else { b2558x0 } };
{ let __vv = a2559.clone(); setitem(glr(317), &P::Int(0), __vv)?; }
let a2561 = { let b2560x0 = P::Bool(hconv(&(cget(&c_cfg)?), "coverorg")?); if truthy(&b2560x0) { P::Bool(contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) } else { b2560x0 } };
{ let __vv = a2561.clone(); setitem(glr(319), &P::Int(0), __vv)?; }
v_blocks = f__merge_number_only(f__merge_title_lines(v_blocks.clone(), cget(&c_body_sz)?, P::Bool(false))?)?;
v_body_font = f__body_font(v_blocks.clone(), cget(&c_body_sz)?)?;
cset(&c_seq, list(items(&(f__seq(v_blocks.clone())?))?));
v_paras = { let mut __o: Vec<P> = Vec::new();
'l2562: {
{ let mut it2563 = mkiter(&cget(&c_seq)?)?; while let Some(x2564) = it2563.next() {
v_b__c467 = x2564;
if eq(&(getitem_s(chk(&v_b__c467)?, "t")?), &(k(6)))? {
__o.push(rd(&v_b__c467)?);
}
} }
}
list(__o) };
cset(&c_branks, f__bullet_ranks(cget(&c_seq)?)?);
cset(&c_cands, list(vec![]));
v_numsib = list(vec![]);
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "numsib")?))) && (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(230)))? || (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(118)))? && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "rtfnum")?)))))) {
let a2565 = tup(vec![dict_from(vec![])?, dict_from(vec![])?, dict_from(vec![])?]);
let u2566 = unpack(&a2565.clone(), 3)?;
v_hk = u2566[0].clone();
v_hf = u2566[1].clone();
v_hn = u2566[2].clone();
{ let mut it2567 = mkiter(&rd(&v_paras)?)?; while let Some(x2568) = it2567.next() {
v_b = x2568;
if (truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)) && truthy(&(m_get_s(chk(&v_b)?, "nkey", None)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && le(&(m_get_s(chk(&v_b)?, "outline", None)?), &(P::Int(3)))?) {
let _ = meth(&(meth(chk(&v_hk)?, "setdefault", &[getitem_s(chk(&v_b)?, "nkey")?, set_from(vec![])?], &[])?), "add", &[getitem_s(chk(&v_b)?, "outline")?], &[])?;
let _ = meth(&(meth(chk(&v_hf)?, "setdefault", &[getitem_s(chk(&v_b)?, "nkey")?, set_from(vec![])?], &[])?), "add", &[f_num_family(m_get_s(chk(&v_b)?, "text", Some(k(1)))?)?], &[])?;
let a2569 = add(&(m_get(chk(&v_hn)?, &getitem_s(chk(&v_b)?, "nkey")?, Some(P::Int(0)))?), &(P::Int(1)))?;
{ let __vv = a2569.clone(); setitem(chk(&v_hn)?, &getitem_s(chk(&v_b)?, "nkey")?, __vv)?; }
}
} }
{ let mut it2570 = mkiter(&cget(&c_seq)?)?; let mut cn2572: i64 = 0; while let Some(x2571) = it2570.next() {
v_i = P::Int(cn2572);
v_b = x2571;
cn2572 += 1;
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && truthy(&(m_get_s(&(m_get_s(chk(&v_b)?, "list", Some(dict_from(vec![])?))?), "explicit", None)?)) && truthy(&(m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "ordered", None)?)) && contains(chk(&v_hk)?, &(m_get_s(chk(&v_b)?, "nkey", None)?))? && eq(&(P::Int(len(&(getitem(chk(&v_hk)?, &getitem_s(chk(&v_b)?, "nkey")?)?))?)), &(P::Int(1)))? && ge(&(getitem(chk(&v_hn)?, &getitem_s(chk(&v_b)?, "nkey")?)?), &(P::Int(2)))? && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)))) {
v_one = m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(chk(&v_b)?, "text", Some(k(1)))?, None)?), 3)?;
v_nx = f__next_content(cget(&c_seq)?, rd(&v_i)?)?;
if (le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(50)))? && !(truthy(&(m_rx(glr(249), 1, &rd(&v_one)?)?))) && !(truthy(&(m_rx(glr(182), 1, &rd(&v_one)?)?))) && !contains(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &(k(5)))? && contains(&(getitem(chk(&v_hf)?, &getitem_s(chk(&v_b)?, "nkey")?)?), &(f_num_family(rd(&v_one)?)?))? && eq(&(getitem(&(getitem_s(chk(&v_b)?, "nkey")?), &P::Int(1))?), &(P::Int(0)))? && !(truthy(&(m_rx(glr(183), 0, &rd(&v_one)?)?))) && !is_none(chk(&v_nx)?) && contains(&(k(231)), &(getitem_s(chk(&v_nx)?, "t")?))? && !((eq(&(getitem_s(chk(&v_nx)?, "t")?), &(k(6)))? && truthy(&(meth(&(slice(&(m_get_s(chk(&v_nx)?, "text", Some(k(1)))?), &P::None, &P::Int(1))?), "islower", &[], &[])?))))) {
let _ = m_append(chk(&v_numsib)?, tup(vec![rd(&v_b)?, first_of(&(list(items(&(getitem(chk(&v_hk)?, &getitem_s(chk(&v_b)?, "nkey")?)?))?)))?, rd(&v_one)?]))?;
}
}
} }
}
let a2573 = tup(vec![list(vec![]), list(vec![])]);
let u2574 = unpack(&a2573.clone(), 2)?;
v_numhead = u2574[0].clone();
v_inhhead = u2574[1].clone();
if truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "numhead")?))) {
v_chains = list(vec![]);
{ let mut it2575 = mkiter(&cget(&c_seq)?)?; let mut cn2577: i64 = 0; while let Some(x2576) = it2575.next() {
v_i = P::Int(cn2577);
v_b = x2576;
cn2577 += 1;
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? || truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)) || truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?))) {
continue;
}
v_ls = { let b2578x0 = m_get_s(chk(&v_b)?, "list", None)?; if !truthy(&b2578x0) { dict_from(vec![])? } else { b2578x0 } };
v_mm = m_rx(glr(184), 0, &m_strip(&({ let b2579x0 = m_get_s(chk(&v_ls)?, "marker", None)?; if !truthy(&b2579x0) { k(1) } else { b2579x0 } }), 3)?)?;
if !((truthy(&(m_get_s(chk(&v_ls)?, "explicit", None)?)) && truthy(&(m_get_s(chk(&v_ls)?, "ordered", None)?)) && eq(&(m_get_s(chk(&v_ls)?, "level", Some(P::Int(0)))?), &(P::Int(0)))? && truthy(chk(&v_mm)?))) {
continue;
}
v_n = b_int(&(m_group1(chk(&v_mm)?, Some(&P::Int(1)))?))?;
v_ch = { let mut __r: Option<P> = None;
'l2580: {
{ let mut it2581 = mkiter(&rd(&v_chains)?)?; while let Some(x2582) = it2581.next() {
v_c__c468 = x2582;
if (eq(&(getitem_s(chk(&v_c__c468)?, "last")?), &(sub(chk(&v_n)?, &(P::Int(1)))?))? && eq(&(getitem_s(chk(&v_c__c468)?, "nk")?), &(m_get_s(chk(&v_b)?, "nkey", None)?))?) {
{ __r = Some(rd(&v_c__c468)?); break 'l2580; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (is_none(chk(&v_ch)?) && eq(chk(&v_n)?, &(P::Int(1)))?) {
v_ch = dict_from(vec![(k(166), P::Int(0)), (k(232), m_get_s(chk(&v_b)?, "nkey", None)?), (k(233), list(vec![]))])?;
let _ = m_append(chk(&v_chains)?, rd(&v_ch)?)?;
}
if !is_none(chk(&v_ch)?) {
let a2583 = rd(&v_n)?;
{ let __vv = a2583.clone(); setitem_s(chk(&v_ch)?, "last", __vv)?; }
let _ = m_append(&(getitem_s(chk(&v_ch)?, "items")?), tup(vec![rd(&v_i)?, rd(&v_b)?]))?;
}
} }
{ let mut it2584 = mkiter(&rd(&v_chains)?)?; while let Some(x2585) = it2584.next() {
v_ch = x2585;
if lt(&(P::Int(len(&(getitem_s(chk(&v_ch)?, "items")?))?)), &(P::Int(3)))? {
continue;
}
v_good = list(vec![]);
{ let mut it2586 = mkiter(&getitem_s(chk(&v_ch)?, "items")?)?; while let Some(x2587) = it2586.next() {
let u2588 = unpack(&x2587, 2)?;
v_i = u2588[0].clone();
v_b = u2588[1].clone();
v_one = m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(chk(&v_b)?, "text", Some(k(1)))?, None)?), 3)?;
v_mk = m_strip(&({ let b2589x0 = m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "marker", None)?; if !truthy(&b2589x0) { k(1) } else { b2589x0 } }), 3)?;
if (truthy(chk(&v_mk)?) && truthy(&(m_startswith(chk(&v_one)?, &rd(&v_mk)?, true)?))) {
v_one = m_strip(&(slice(chk(&v_one)?, &P::Int(len(chk(&v_mk)?)?), &P::None)?), 3)?;
}
v_nx = f__next_content(cget(&c_seq)?, rd(&v_i)?)?;
v_ok = { let b2590x0 = P::Bool({ let c2591 = P::Int(0); let c2592 = P::Int(len(chk(&v_one)?)?); if lt(&c2591, &c2592)? { let c2593 = P::Int(60); le(&c2592, &c2593)? } else { false } }); if truthy(&b2590x0) { let b2590x1 = P::Bool(!(truthy(&(m_rx(glr(249), 1, &rd(&v_one)?)?)))); if truthy(&b2590x1) { let b2590x2 = P::Bool(!(truthy(&(m_rx(glr(182), 1, &rd(&v_one)?)?)))); if truthy(&b2590x2) { let b2590x3 = P::Bool(!contains(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &(k(5)))?); if truthy(&b2590x3) { let b2590x4 = P::Bool(!is_none(chk(&v_nx)?)); if truthy(&b2590x4) { let b2590x5 = P::Bool(eq(&(getitem_s(chk(&v_nx)?, "t")?), &(k(6)))?); if truthy(&b2590x5) { let b2590x6 = P::Bool(!(truthy(&(m_get_s(chk(&v_nx)?, "list", None)?)))); if truthy(&b2590x6) { let b2590x7 = P::Bool(!(truthy(&(m_get_s(chk(&v_nx)?, "outline", None)?)))); if truthy(&b2590x7) { let b2590x8 = P::Bool(ge(&(P::Int(len(&(m_strip(&({ let b2594x0 = m_get_s(chk(&v_nx)?, "text", None)?; if !truthy(&b2594x0) { k(1) } else { b2594x0 } }), 3)?))?)), &(P::Int(20)))?); if truthy(&b2590x8) { let b2590x9 = P::Bool(!(truthy(&(meth(&(slice(&(m_strip(&(getitem_s(chk(&v_nx)?, "text")?), 3)?), &P::None, &P::Int(1))?), "islower", &[], &[])?)))); if truthy(&b2590x9) { let b2590x10 = P::Bool(!(truthy(&(m_rx(glr(185), 0, &rd(&v_one)?)?)))); if truthy(&b2590x10) { let b2590x11 = P::Bool(!(truthy(&(m_rx(glr(186), 1, &m_strip(&(getitem_s(chk(&v_nx)?, "text")?), 3)?)?)))); if truthy(&b2590x11) { P::Bool(ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2595: {
{ let mut it2596 = mkiter(&getitem_s(chk(&v_nx)?, "text")?)?; while let Some(x2597) = it2596.next() {
v_c__c469 = x2597;
__o.push(meth(chk(&v_c__c469)?, "isalpha", &[], &[])?);
} }
}
__o }, None)?), &(mul(&(P::Float(f64::from_bits(0x3fe0000000000000))), &(P::Int(len(&(m_strip(&(getitem_s(chk(&v_nx)?, "text")?), 3)?))?)))?))?) } else { b2590x11 } } else { b2590x10 } } else { b2590x9 } } else { b2590x8 } } else { b2590x7 } } else { b2590x6 } } else { b2590x5 } } else { b2590x4 } } else { b2590x3 } } else { b2590x2 } } else { b2590x1 } } else { b2590x0 } };
let _ = m_append(chk(&v_good)?, tup(vec![rd(&v_b)?, rd(&v_one)?, rd(&v_ok)?]))?;
} }
if ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2598: {
{ let mut it2599 = mkiter(&rd(&v_good)?)?; while let Some(x2600) = it2599.next() {
v_g__c470 = x2600;
if truthy(&(getitem(chk(&v_g__c470)?, &P::Int(2))?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(b_minmax(vec![P::Int(3), mul(&(P::Float(f64::from_bits(0x3fe999999999999a))), &(P::Int(len(chk(&v_good)?)?)))?], None, None, true)?))? {
{ let mut it2601 = mkiter(&rd(&v_good)?)?; while let Some(x2602) = it2601.next() {
let u2603 = unpack(&x2602, 3)?;
v_b = u2603[0].clone();
v_one = u2603[1].clone();
v_ok = u2603[2].clone();
if truthy(chk(&v_ok)?) {
let _ = m_append(chk(&v_numhead)?, tup(vec![rd(&v_b)?, rd(&v_one)?, m_strip(&({ let b2604x0 = m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "marker", None)?; if !truthy(&b2604x0) { k(1) } else { b2604x0 } }), 3)?]))?;
}
} }
}
} }
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "inhhead")?))) && eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(19)))?) {
v_grp = dict_from(vec![])?;
{ let mut it2605 = mkiter(&rd(&v_paras)?)?; while let Some(x2606) = it2605.next() {
v_b = x2606;
if (truthy(&(m_get_s(chk(&v_b)?, "inh_outline", None)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?)))) {
let _ = m_append(&(meth(chk(&v_grp)?, "setdefault", &[m_get_s(&({ let b2607x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b2607x0) { dict_from(vec![])? } else { b2607x0 } }), "style_name", None)?, list(vec![])], &[])?), rd(&v_b)?)?;
}
} }
{ let en2610 = dict_entries(chk(&v_grp)?)?; for (e2611k, e2611v) in en2610.into_iter() {
v_sn = e2611k;
v_bs = e2611v;
v__okl = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_one = P::Unb;
v_one = m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(&v_b, "text", Some(k(1)))?, None)?), 3)?;
return Ok({ let b2612x0 = P::Bool({ let c2613 = P::Int(0); let c2614 = P::Int(len(chk(&v_one)?)?); if lt(&c2613, &c2614)? { let c2615 = P::Int(100); le(&c2614, &c2615)? } else { false } }); if truthy(&b2612x0) { let b2612x1 = P::Bool(!contains(&(m_strip(&(m_get_s(&v_b, "text", Some(k(1)))?), 3)?), &(k(5)))?); if truthy(&b2612x1) { let b2612x2 = P::Bool(!(truthy(&(m_rx(glr(187), 1, &rd(&v_one)?)?)))); if truthy(&b2612x2) { P::Bool(!(truthy(&(m_rx(glr(188), 1, &rd(&v_one)?)?)))) } else { b2612x2 } } else { b2612x1 } } else { b2612x0 } });
Ok(P::None)
})) };
if (ge(&(P::Int(len(chk(&v_bs)?)?)), &(P::Int(2)))? && ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2616: {
{ let mut it2617 = mkiter(&rd(&v_bs)?)?; while let Some(x2618) = it2617.next() {
v_b__c471 = x2618;
if truthy(&(call(&rd(&v__okl)?, &[rd(&v_b__c471)?])?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(mul(&(P::Float(f64::from_bits(0x3fe999999999999a))), &(P::Int(len(chk(&v_bs)?)?)))?))?) {
{ let mut it2619 = mkiter(&rd(&v_bs)?)?; while let Some(x2620) = it2619.next() {
v_b = x2620;
if truthy(&(call(&rd(&v__okl)?, &[rd(&v_b)?])?)) {
let _ = m_append(chk(&v_inhhead)?, tup(vec![rd(&v_b)?, getitem_s(chk(&v_b)?, "inh_outline")?, m_strip(&(rx_sub(glr(57), &k(0), &getitem_s(chk(&v_b)?, "text")?, None)?), 3)?]))?;
}
} }
}
} }
}
v_explicit = { let mut __o: Vec<P> = Vec::new();
'l2621: {
{ let mut it2622 = mkiter(&rd(&v_paras)?)?; while let Some(x2623) = it2622.next() {
v_b__c472 = x2623;
if truthy(&(m_get_s(chk(&v_b__c472)?, "outline", None)?)) {
__o.push(rd(&v_b__c472)?);
}
} }
}
list(__o) };
cset(&c__cued, { let c_body_bold = c_body_bold.clone(); let c_body_sz = c_body_sz.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_st = P::Unb;
v_st = { let b2624x0 = m_get_s(&v_b, "style", None)?; if !truthy(&b2624x0) { dict_from(vec![])? } else { b2624x0 } };
return Ok({ let b2625x0 = m_get_s(&v_b, "mail_head", None)?; if !truthy(&b2625x0) { let b2625x1 = m_get_s(&v_b, "lead_label", None)?; if !truthy(&b2625x1) { let b2625x2 = P::Bool(ge(&(m_get_s(chk(&v_st)?, "size", Some(cget(&c_body_sz)?))?), &(mul(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3ff0cccccccccccd))))?))?); if !truthy(&b2625x2) { { let b2626x0 = P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?))); if truthy(&b2626x0) { P::Bool(!(truthy(&(cget(&c_body_bold)?)))) } else { b2626x0 } } } else { b2625x2 } } else { b2625x1 } } else { b2625x0 } });
Ok(P::None)
})) });
v__odthk_ok = { let c_seq = c_seq.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v__j = P::Unb;
let mut v__n = P::Unb;
let mut v__t = P::Unb;
let mut v_j__c473 = P::Unb;
let mut v_x__c473 = P::Unb;
v__t = m_strip(&({ let b2627x0 = m_get_s(&v_b, "text", None)?; if !truthy(&b2627x0) { k(1) } else { b2627x0 } }), 3)?;
if truthy(&(m_rx(glr(189), 1, &rd(&v__t)?)?)) {
return Ok(P::Bool(false));
}
v__j = { let mut __r: Option<P> = None;
'l2628: {
{ let mut it2629 = mkiter(&cget(&c_seq)?)?; let mut cn2631: i64 = 0; while let Some(x2630) = it2629.next() {
v_j__c473 = P::Int(cn2631);
v_x__c473 = x2630;
cn2631 += 1;
if is(chk(&v_x__c473)?, &v_b) {
{ __r = Some(rd(&v_j__c473)?); break 'l2628; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if is_none(chk(&v__j)?) {
return Ok(P::Bool(false));
}
v__n = f__next_content(cget(&c_seq)?, rd(&v__j)?)?;
return Ok({ let b2632x0 = P::Bool(!is_none(chk(&v__n)?)); if truthy(&b2632x0) { let b2632x1 = P::Bool(eq(&(getitem_s(chk(&v__n)?, "t")?), &(k(6)))?); if truthy(&b2632x1) { let b2632x2 = P::Bool(!(truthy(&(m_get_s(chk(&v__n)?, "outline", None)?)))); if truthy(&b2632x2) { let b2632x3 = P::Bool(!(truthy(&(m_get_s(chk(&v__n)?, "inh_outline", None)?)))); if truthy(&b2632x3) { let b2632x4 = P::Bool(!(truthy(&(m_get_s(chk(&v__n)?, "list", None)?)))); if truthy(&b2632x4) { P::Bool(gt(&(P::Int(len(&(m_strip(&({ let b2633x0 = m_get_s(chk(&v__n)?, "text", None)?; if !truthy(&b2633x0) { k(1) } else { b2633x0 } }), 3)?))?)), &(P::Int(len(chk(&v__t)?)?)))?) } else { b2632x4 } } else { b2632x3 } } else { b2632x2 } } else { b2632x1 } } else { b2632x0 } });
Ok(P::None)
})) };
if (truthy(chk(&v_explicit)?) && !(truthy(&(m_get_s(&(cget(&c_cfg)?), "semantic_outline", None)?))) && truthy(&({ let mut __r = false;
'l2634: {
{ let mut it2635 = mkiter(&rd(&v_explicit)?)?; while let Some(x2636) = it2635.next() {
v_b__c474 = x2636;
if truthy(&(call(&cget(&c__cued)?, &[rd(&v_b__c474)?])?)) { __r = true; break 'l2634; }
} }
}
P::Bool(__r) }))) {
v__kcl = { let mut __o: Vec<P> = Vec::new();
'l2637: {
{ let mut it2638 = mkiter(&rd(&v_explicit)?)?; while let Some(x2639) = it2638.next() {
v_x__c475 = x2639;
if truthy(&(call(&cget(&c__cued)?, &[rd(&v_x__c475)?])?)) {
__o.push({ let b2640x0 = m_get_s(chk(&v_x__c475)?, "outline", None)?; if !truthy(&b2640x0) { P::Int(9) } else { b2640x0 } });
}
} }
}
list(__o) };
{ let mut it2641 = mkiter(&rd(&v_explicit)?)?; while let Some(x2642) = it2641.next() {
v_b = x2642;
if (((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hstylekeep")?))) && contains(&(k(120)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) || (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "odthkeep")?))) && eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(19)))?)) && !(truthy(&(call(&cget(&c__cued)?, &[rd(&v_b)?])?))) && (truthy(&(m_rx(glr(190), 0, &{ let b2643x0 = m_get_s(&({ let b2644x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b2644x0) { dict_from(vec![])? } else { b2644x0 } }), "style_name", None)?; if !truthy(&b2643x0) { k(1) } else { b2643x0 } })?)) || (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(19)))? && truthy(&(m_get_s(chk(&v_b)?, "_authlv", None)?)) && truthy(&(call(&rd(&v__odthk_ok)?, &[rd(&v_b)?])?)))) && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && { let c2645 = P::Int(2); let c2646 = P::Int(len(&(m_strip(&({ let b2647x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b2647x0) { k(1) } else { b2647x0 } }), 3)?))?); if le(&c2645, &c2646)? { let c2648 = P::Int(60); le(&c2646, &c2648)? } else { false } } && !contains(&(m_strip(&({ let b2649x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b2649x0) { k(1) } else { b2649x0 } }), 3)?), &(k(5)))? && !(truthy(&(m_rx(glr(249), 1, &m_strip(&({ let b2650x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b2650x0) { k(1) } else { b2650x0 } }), 3)?)?))) && !(truthy(&(m_startswith(&(m_strip(&({ let b2651x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b2651x0) { k(1) } else { b2651x0 } }), 3)?), &k(9), false)?))) && truthy(chk(&v__kcl)?) && gt(&({ let b2652x0 = m_get_s(chk(&v_b)?, "outline", None)?; if !truthy(&b2652x0) { P::Int(0) } else { b2652x0 } }), &(b_minmax(items(chk(&v__kcl)?)?, None, None, false)?))?) {
let _ = k(234);
let _ = slice(&({ let b2653x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b2653x0) { k(1) } else { b2653x0 } }), &P::None, &P::Int(60))?;
continue;
}
if (!(truthy(&(call(&cget(&c__cued)?, &[rd(&v_b)?])?))) && !((truthy(&(m_get_s(&(cget(&c_cfg)?), "slides", None)?)) && contains(&(k(235)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && truthy(&(m_get_s(chk(&v_b)?, "slide_title", None)?)) && (!(truthy(&(m_get_s(chk(&v_b)?, "implicit_title", None)?))) || truthy(&(m_get_s(chk(&v_b)?, "_slottl", None)?))) && !contains(&(meth(&(env_get(as_s(&k(236))?, k(1))?), "split", &[k(237)], &[])?), &(k(238)))?))) {
let _ = meth(chk(&v_b)?, "pop", &[k(16), P::None], &[])?;
}
} }
v_explicit = { let mut __o: Vec<P> = Vec::new();
'l2654: {
{ let mut it2655 = mkiter(&rd(&v_explicit)?)?; while let Some(x2656) = it2655.next() {
v_b__c476 = x2656;
if truthy(&(m_get_s(chk(&v_b__c476)?, "outline", None)?)) {
__o.push(rd(&v_b__c476)?);
}
} }
}
list(__o) };
}
v__tph = P::Bool(hconv(&(cget(&c_cfg)?), "titleph")?);
v__eauth = { let b2657x0 = P::Bool(hconv(&(cget(&c_cfg)?), "epubauth")?); if truthy(&b2657x0) { P::Bool(eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(122)))?) } else { b2657x0 } };
v__hauth = { let b2658x0 = P::Bool(hconv(&(cget(&c_cfg)?), "htmlauth")?); if truthy(&b2658x0) { P::Bool(eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(121)))?) } else { b2658x0 } };
v__snm = { let c_cfg = c_cfg.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v__t = P::Unb;
v__t = m_strip(&({ let b2659x0 = m_get_s(&v_b, "text", None)?; if !truthy(&b2659x0) { k(1) } else { b2659x0 } }), 3)?;
return Ok(P::Bool((truthy(&(m_get_s(&v_b, "sheet_name", None)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "sheetnumname")?))) && contains(&(k(239)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && truthy(chk(&v__t)?) && le(&(P::Int(len(chk(&v__t)?)?)), &(P::Int(60)))? && truthy(&(m_rx(glr(110), 1, &rd(&v__t)?)?)))));
Ok(P::None)
})) };
v_expl_ok = { let b2660x0 = P::Bool(truthy(chk(&v_explicit)?)); if truthy(&b2660x0) { { let b2661x0 = rd(&v__eauth)?; if !truthy(&b2661x0) { let b2661x1 = rd(&v__hauth)?; if !truthy(&b2661x1) { P::Bool(ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2662: {
{ let mut it2663 = mkiter(&rd(&v_explicit)?)?; while let Some(x2664) = it2663.next() {
v_b__c477 = x2664;
if (truthy(&(m_get_s(chk(&v_b__c477)?, "mail_head", None)?)) || truthy(&(call(&rd(&v__snm)?, &[rd(&v_b__c477)?])?)) || truthy(&(f__is_heading_text(rx_sub(glr(57), &k(0), &getitem_s(chk(&v_b__c477)?, "text")?, None)?, P::Int(150), call(&cget(&c__cued)?, &[rd(&v_b__c477)?])?)?)) || (truthy(chk(&v__tph)?) && truthy(&(f__tph_ok(rd(&v_b__c477)?, rx_sub(glr(57), &k(0), &getitem_s(chk(&v_b__c477)?, "text")?, None)?)?))) || (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "outkv2")?))) && truthy(&(call(&cget(&c__cued)?, &[rd(&v_b__c477)?])?)) && truthy(&(f__outkv2_ok(rx_sub(glr(57), &k(0), &getitem_s(chk(&v_b__c477)?, "text")?, None)?)?)))) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(mul(&(P::Float(f64::from_bits(0x3fe6666666666666))), &(P::Int(len(chk(&v_explicit)?)?)))?))?) } else { b2661x1 } } else { b2661x0 } } } else { b2660x0 } };
cset(&c__lh_n, dict_from(vec![])?);
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "odtlongh")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(19)))?) {
{ let mut it2665 = mkiter(&rd(&v_explicit)?)?; while let Some(x2666) = it2665.next() {
v_b = x2666;
v__t = m_strip(&(rx_sub(glr(57), &k(0), &getitem_s(chk(&v_b)?, "text")?, None)?), 3)?;
v__f = tup(vec![m_get_s(&({ let b2667x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b2667x0) { dict_from(vec![])? } else { b2667x0 } }), "size", None)?, P::Bool(truthy(&(m_get_s(&({ let b2668x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b2668x0) { dict_from(vec![])? } else { b2668x0 } }), "bold", None)?)))]);
v__c = meth(&(cget(&c__lh_n)?), "setdefault", &[rd(&v__f)?, list(vec![P::Int(0), P::Int(0)])], &[])?;
if truthy(&(f__is_heading_text(rd(&v__t)?, P::Int(150), call(&cget(&c__cued)?, &[rd(&v_b)?])?)?)) {
{ let o2669 = rd(&v__c)?; let k2670 = P::Int(0); let __cur = getitem(&o2669, &k2670)?; let __n = iadd(&__cur, &P::Int(1))?; setitem(&o2669, &k2670, __n)?; }
} else {
if { let c2671 = P::Int(150); let c2672 = P::Int(len(chk(&v__t)?)?); if lt(&c2671, &c2672)? { let c2673 = P::Int(400); le(&c2672, &c2673)? } else { false } } {
{ let o2674 = rd(&v__c)?; let k2675 = P::Int(1); let __cur = getitem(&o2674, &k2675)?; let __n = iadd(&__cur, &P::Int(1))?; setitem(&o2674, &k2675, __n)?; }
}
}
} }
}
v__longh_ok = { let c__cued = c__cued.clone(); let c__lh_n = c__lh_n.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v__c = P::Unb;
let mut v__f = P::Unb;
let mut v__t = P::Unb;
v__t = m_strip(&(rx_sub(glr(57), &k(0), &getitem_s(&v_b, "text")?, None)?), 3)?;
v__f = tup(vec![m_get_s(&({ let b2676x0 = m_get_s(&v_b, "style", None)?; if !truthy(&b2676x0) { dict_from(vec![])? } else { b2676x0 } }), "size", None)?, P::Bool(truthy(&(m_get_s(&({ let b2677x0 = m_get_s(&v_b, "style", None)?; if !truthy(&b2677x0) { dict_from(vec![])? } else { b2677x0 } }), "bold", None)?)))]);
v__c = m_get(&(cget(&c__lh_n)?), &rd(&v__f)?, None)?;
return Ok({ let b2678x0 = P::Bool(truthy(chk(&v__c)?)); if truthy(&b2678x0) { let b2678x1 = call(&cget(&c__cued)?, &[v_b.clone()])?; if truthy(&b2678x1) { let b2678x2 = P::Bool({ let c2679 = P::Int(150); let c2680 = P::Int(len(chk(&v__t)?)?); if lt(&c2679, &c2680)? { let c2681 = P::Int(400); le(&c2680, &c2681)? } else { false } }); if truthy(&b2678x2) { let b2678x3 = P::Bool(ge(&(getitem(chk(&v__c)?, &P::Int(0))?), &(P::Int(2)))?); if truthy(&b2678x3) { let b2678x4 = P::Bool(le(&(getitem(chk(&v__c)?, &P::Int(1))?), &(getitem(chk(&v__c)?, &P::Int(0))?))?); if truthy(&b2678x4) { f__is_heading_text(rd(&v__t)?, P::Int(400), P::Bool(true))? } else { b2678x4 } } else { b2678x3 } } else { b2678x2 } } else { b2678x1 } } else { b2678x0 } });
Ok(P::None)
})) };
v_first_p = { let mut __r: Option<P> = None;
'l2682: {
{ let mut it2683 = mkiter(&rd(&v_paras)?)?; while let Some(x2684) = it2683.next() {
v_x__c478 = x2684;
if (eq(&(m_get_s(chk(&v_x__c478)?, "role", Some(k(23)))?), &(k(23)))? && truthy(&(m_strip(&(m_get_s(chk(&v_x__c478)?, "text", Some(k(1)))?), 3)?)) && !(truthy(&(m_get_s(chk(&v_x__c478)?, "_mast", None)?)))) {
{ __r = Some(rd(&v_x__c478)?); break 'l2682; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
v_title_p = P::None;
if !is_none(chk(&v_first_p)?) {
v_fs = { let b2685x0 = m_get_s(chk(&v_first_p)?, "style", None)?; if !truthy(&b2685x0) { dict_from(vec![])? } else { b2685x0 } };
v_mx = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l2686: {
{ let mut it2687 = mkiter(&rd(&v_paras)?)?; while let Some(x2688) = it2687.next() {
v_x__c479 = x2688;
if eq(&(m_get_s(chk(&v_x__c479)?, "role", Some(k(23)))?), &(k(23)))? {
__o.push(m_get_s(&({ let b2689x0 = m_get_s(chk(&v_x__c479)?, "style", None)?; if !truthy(&b2689x0) { dict_from(vec![])? } else { b2689x0 } }), "size", Some(P::Int(0)))?);
}
} }
}
__o }, None, Some(&P::Int(0)), true)?;
if (ge(&(m_get_s(chk(&v_fs)?, "size", Some(P::Int(0)))?), &(mul(glr(338), &(cget(&c_body_sz)?))?))? && ge(&(m_get_s(chk(&v_fs)?, "size", Some(P::Int(0)))?), &(sub(chk(&v_mx)?, &(P::Float(f64::from_bits(0x3f847ae147ae147b))))?))? && (truthy(&(m_get_s(chk(&v_fs)?, "bold", None)?)) || eq(&(m_get_s(&({ let b2690x0 = m_get_s(chk(&v_first_p)?, "pinfo", None)?; if !truthy(&b2690x0) { dict_from(vec![])? } else { b2690x0 } }), "align", None)?), &(k(79)))?)) {
v_title_p = rd(&v_first_p)?;
} else {
if (truthy(&(getitem(glr(318), &P::Int(0))?)) && contains(&(k(114)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && !(truthy(&(m_get_s(chk(&v_first_p)?, "list", None)?))) && ge(&(m_get_s(chk(&v_fs)?, "size", Some(P::Int(0)))?), &(mul(&(P::Float(f64::from_bits(0x3ff199999999999a))), &(cget(&c_body_sz)?))?))? && ge(&(m_get_s(chk(&v_fs)?, "size", Some(P::Int(0)))?), &(add(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3ff8000000000000))))?))? && ge(&(m_get_s(chk(&v_fs)?, "size", Some(P::Int(0)))?), &(sub(chk(&v_mx)?, &(P::Float(f64::from_bits(0x3f847ae147ae147b))))?))? && ge(&(P::Int(len(chk(&v_paras)?)?)), &(P::Int(5)))? && le(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2691: {
{ let mut it2692 = mkiter(&rd(&v_paras)?)?; while let Some(x2693) = it2692.next() {
v_x__c480 = x2693;
if (ge(&(m_get_s(&({ let b2694x0 = m_get_s(chk(&v_x__c480)?, "style", None)?; if !truthy(&b2694x0) { dict_from(vec![])? } else { b2694x0 } }), "size", Some(P::Int(0)))?), &(sub(&(m_get_s(chk(&v_fs)?, "size", Some(P::Int(0)))?), &(P::Float(f64::from_bits(0x3fd3333333333333))))?))? && truthy(&(m_strip(&(m_get_s(chk(&v_x__c480)?, "text", Some(k(1)))?), 3)?))) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(2)))?) {
v_title_p = rd(&v_first_p)?;
let a2695 = P::Bool(true);
{ let __vv = a2695.clone(); setitem_s(chk(&v_title_p)?, "_tsz", __vv)?; }
let _ = k(240);
let _ = slice(&(getitem_s(chk(&v_first_p)?, "text")?), &P::None, &P::Int(60))?;
}
}
}
if (is_none(chk(&v_title_p)?) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwptitletab")?)))) {
v_title_p = { let mut __r: Option<P> = None;
'l2696: {
{ let mut it2697 = mkiter(&rd(&v_paras)?)?; while let Some(x2698) = it2697.next() {
v_x__c481 = x2698;
if (truthy(&(m_get_s(chk(&v_x__c481)?, "_tabtitle", None)?)) && truthy(&(m_strip(&(m_get_s(chk(&v_x__c481)?, "text", Some(k(1)))?), 3)?))) {
{ __r = Some(rd(&v_x__c481)?); break 'l2696; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if !is_none(chk(&v_title_p)?) {
let _ = k(241);
let _ = slice(&(getitem_s(chk(&v_title_p)?, "text")?), &P::None, &P::Int(60))?;
}
}
let a2701 = tup(vec![{ let b2699x0 = P::Bool(hconv(&(cget(&c_cfg)?), "boxtitle")?); if truthy(&b2699x0) { P::Bool(!(truthy(&(m_get_s(&(cget(&c_cfg)?), "slides", None)?)))) } else { b2699x0 } }, { let b2700x0 = P::Bool(hconv(&(cget(&c_cfg)?), "boxhead")?); if truthy(&b2700x0) { P::Bool(!(truthy(&(m_get_s(&(cget(&c_cfg)?), "slides", None)?)))) } else { b2700x0 } }]);
let u2702 = unpack(&a2701.clone(), 2)?;
cset(&c_hc_boxtitle, u2702[0].clone());
cset(&c_hc_boxhead, u2702[1].clone());
v_hnum_fams = add(glr(272), &(if truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "circfont")?))) { k(242) } else { tup(vec![]) }))?;
cset(&c_box_of, dict_from(vec![])?);
cset(&c__boxes, { let c__boxes = c__boxes.clone(); let c_box_of = c_box_of.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_bl = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_box = match a.get(1) { Some(x) => x.clone(), None => P::None };
let mut v_x = P::Unb;
{ let mut it2703 = mkiter(&v_bl.clone())?; while let Some(x2704) = it2703.next() {
v_x = x2704;
if eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(20)))? {
let _ = call(&cget(&c__boxes)?, &[getitem_s(chk(&v_x)?, "kids")?, rd(&v_x)?])?;
} else {
if (eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? && !is_none(&v_box)) {
let a2705 = v_box.clone();
{ let __vv = a2705.clone(); setitem(&(cget(&c_box_of)?), &id_of(chk(&v_x)?)?, __vv)?; }
}
}
} }
Ok(P::None)
})) });
let _ = call(&cget(&c__boxes)?, &[v_blocks.clone()])?;
v__box_title = { let c_body_sz = c_body_sz.clone(); let c_box_of = c_box_of.clone(); let c_hc_boxhead = c_hc_boxhead.clone(); let c_hc_boxtitle = c_hc_boxtitle.clone(); let c_seq = c_seq.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_i = a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_one = a.get(2).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_st = a.get(3).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_box = P::Unb;
let mut v_k__c482 = P::Unb;
let mut v_kids = P::Unb;
let mut v_ns = P::Unb;
let mut v_nsz = P::Unb;
let mut v_nx = P::Unb;
let mut v_sz = P::Unb;
v_box = m_get(&(cget(&c_box_of)?), &id_of(&v_b)?, None)?;
if (is_none(chk(&v_box)?) || gt(&(P::Int(len(&v_one)?)), &(P::Int(80)))? || truthy(&(m_rx(glr(249), 1, &v_one.clone())?)) || truthy(&(m_rx(glr(270), 0, &v_one.clone())?)) || truthy(&(m_rx(glr(255), 0, &v_one.clone())?)) || truthy(&(f__arrow_led(v_one.clone())?)) || truthy(&(m_rx(glr(308), 0, &v_one.clone())?)) || truthy(&(m_rx(glr(191), 1, &v_one.clone())?)) || truthy(&(m_get_s(&v_b, "banner", None)?))) {
return Ok(P::None);
}
v_kids = { let mut __o: Vec<P> = Vec::new();
'l2706: {
{ let mut it2707 = mkiter(&getitem_s(chk(&v_box)?, "kids")?)?; while let Some(x2708) = it2707.next() {
v_k__c482 = x2708;
if !((eq(&(getitem_s(chk(&v_k__c482)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_k__c482)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_k__c482)?);
}
} }
}
list(__o) };
if (!(truthy(chk(&v_kids)?)) || !is(&(getitem(chk(&v_kids)?, &P::Int(0))?), &v_b)) {
return Ok(P::None);
}
v_sz = m_get_s(&v_st, "size", Some(cget(&c_body_sz)?))?;
if eq(&(P::Int(len(chk(&v_kids)?)?)), &(P::Int(1)))? {
v_nx = f__next_content(cget(&c_seq)?, v_i.clone())?;
if (truthy(&(cget(&c_hc_boxtitle)?)) && eq(&(m_get_s(chk(&v_box)?, "from", None)?), &(k(243)))? && !is_none(chk(&v_nx)?) && contains(&(k(231)), &(getitem_s(chk(&v_nx)?, "t")?))? && ge(chk(&v_sz)?, &(sub(&(cget(&c_body_sz)?), &(P::Int(1)))?))? && !((eq(&(getitem_s(chk(&v_nx)?, "t")?), &(k(6)))? && !is_none(&(m_get(&(cget(&c_box_of)?), &id_of(chk(&v_nx)?)?, None)?)) && eq(&(m_get_s(&(getitem(&(cget(&c_box_of)?), &id_of(chk(&v_nx)?)?)?), "from", None)?), &(k(243)))? && eq(&(P::Int(len(&(getitem_s(&(getitem(&(cget(&c_box_of)?), &id_of(chk(&v_nx)?)?)?), "kids")?))?)), &(P::Int(1)))?))) {
return Ok(k(244));
}
return Ok(P::None);
}
v_nx = getitem(chk(&v_kids)?, &P::Int(1))?;
if (!(truthy(&(cget(&c_hc_boxhead)?))) || !eq(&(getitem_s(chk(&v_nx)?, "t")?), &(k(6)))? || gt(&(P::Int(len(&(rx_sub(glr(31), &k(1), &v_one.clone(), None)?))?)), &(P::Int(30)))?) {
return Ok(P::None);
}
v_ns = { let b2709x0 = m_get_s(chk(&v_nx)?, "style", None)?; if !truthy(&b2709x0) { dict_from(vec![])? } else { b2709x0 } };
v_nsz = m_get_s(chk(&v_ns)?, "size", Some(cget(&c_body_sz)?))?;
if (((truthy(&(m_get_s(&v_st, "bold", None)?)) && !(truthy(&(m_get_s(chk(&v_ns)?, "bold", None)?))) && ge(chk(&v_sz)?, &(sub(chk(&v_nsz)?, &(P::Float(f64::from_bits(0x3fd0000000000000))))?))?) || ge(chk(&v_sz)?, &(add(chk(&v_nsz)?, &(P::Float(f64::from_bits(0x3feccccccccccccd))))?))?) && gt(&(P::Int(len(&(m_get_s(chk(&v_nx)?, "text", Some(k(1)))?))?)), &(P::Int(len(&v_one)?)))?) {
return Ok(k(245));
}
return Ok(P::None);
Ok(P::None)
})) };
v__faq_q = { let c_body_bold = c_body_bold.clone(); let c_body_sz = c_body_sz.clone(); let c_seq = c_seq.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_i = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_b = a.get(1).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_nx = P::Unb;
let mut v_st = P::Unb;
let mut v_t = P::Unb;
v_st = { let b2710x0 = m_get_s(&v_b, "style", None)?; if !truthy(&b2710x0) { dict_from(vec![])? } else { b2710x0 } };
v_t = m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(&v_b, "text", Some(k(1)))?, None)?), 3)?;
v_nx = f__next_content(cget(&c_seq)?, v_i.clone())?;
return Ok({ let b2711x0 = P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?))); if truthy(&b2711x0) { let b2711x1 = P::Bool(!(truthy(&(cget(&c_body_bold)?)))); if truthy(&b2711x1) { let b2711x2 = P::Bool(!is_none(chk(&v_nx)?)); if truthy(&b2711x2) { let b2711x3 = P::Bool(eq(&(getitem_s(chk(&v_nx)?, "t")?), &(k(6)))?); if truthy(&b2711x3) { let b2711x4 = P::Bool(ge(&(m_get_s(chk(&v_st)?, "size", Some(cget(&c_body_sz)?))?), &(sub(&(m_get_s(&({ let b2712x0 = m_get_s(chk(&v_nx)?, "style", None)?; if !truthy(&b2712x0) { dict_from(vec![])? } else { b2712x0 } }), "size", Some(cget(&c_body_sz)?))?), &(P::Float(f64::from_bits(0x3fd0000000000000))))?))?); if truthy(&b2711x4) { let b2711x5 = P::Bool({ let c2713 = P::Int(8); let c2714 = P::Int(len(chk(&v_t)?)?); if le(&c2713, &c2714)? { let c2715 = P::Int(200); le(&c2714, &c2715)? } else { false } }); if truthy(&b2711x5) { let b2711x6 = P::Bool(!is_none(&(m_rx(glr(192), 1, &rd(&v_t)?)?))); if truthy(&b2711x6) { let b2711x7 = P::Bool(!(truthy(&(m_get_s(&v_b, "list", None)?)))); if truthy(&b2711x7) { let b2711x8 = P::Bool(!(truthy(&(m_get_s(&v_b, "in_cell", None)?)))); if truthy(&b2711x8) { let b2711x9 = P::Bool(!(truthy(&(m_get_s(&({ let b2716x0 = m_get_s(chk(&v_nx)?, "style", None)?; if !truthy(&b2716x0) { dict_from(vec![])? } else { b2716x0 } }), "bold", None)?)))); if truthy(&b2711x9) { P::Bool(!(gt(&(m_get_s(&({ let b2717x0 = m_get_s(chk(&v_nx)?, "style", None)?; if !truthy(&b2717x0) { dict_from(vec![])? } else { b2717x0 } }), "size", Some(P::Int(0)))?), &(add(&(m_get_s(chk(&v_st)?, "size", Some(cget(&c_body_sz)?))?), &(P::Float(f64::from_bits(0x3fd0000000000000))))?))?)) } else { b2711x9 } } else { b2711x8 } } else { b2711x7 } } else { b2711x6 } } else { b2711x5 } } else { b2711x4 } } else { b2711x3 } } else { b2711x2 } } else { b2711x1 } } else { b2711x0 } });
Ok(P::None)
})) };
v_faq_ids = { let mut __o: Vec<P> = Vec::new();
'l2718: {
{ let mut it2719 = mkiter(&cget(&c_seq)?)?; let mut cn2721: i64 = 0; while let Some(x2720) = it2719.next() {
v_i__c483 = P::Int(cn2721);
v_b__c483 = x2720;
cn2721 += 1;
if (eq(&(getitem_s(chk(&v_b__c483)?, "t")?), &(k(6)))? && truthy(&(call(&rd(&v__faq_q)?, &[rd(&v_i__c483)?, rd(&v_b__c483)?])?))) {
__o.push(id_of(chk(&v_b__c483)?)?);
}
} }
}
set_from(__o)? };
v__epauth = P::Bool(false);
v__epfirst = P::Int(0);
if (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(122)))? && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "epubplainsz")?)))) {
v__na = b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2722: {
{ let mut it2723 = mkiter(&cget(&c_seq)?)?; while let Some(x2724) = it2723.next() {
v_x__c484 = x2724;
if (eq(&(m_get_s(chk(&v_x__c484)?, "t", None)?), &(k(6)))? && truthy(&(m_get_s(chk(&v_x__c484)?, "outline", None)?))) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?;
v__np = b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2725: {
{ let mut it2726 = mkiter(&cget(&c_seq)?)?; while let Some(x2727) = it2726.next() {
v_x__c485 = x2727;
if (eq(&(m_get_s(chk(&v_x__c485)?, "t", None)?), &(k(6)))? && !(truthy(&(m_get_s(chk(&v_x__c485)?, "outline", None)?))) && !(truthy(&(m_get_s(&({ let b2728x0 = m_get_s(chk(&v_x__c485)?, "style", None)?; if !truthy(&b2728x0) { dict_from(vec![])? } else { b2728x0 } }), "bold", None)?))) && !(truthy(&(m_get_s(chk(&v_x__c485)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_x__c485)?, "in_cell", None)?))) && ge(&(m_get_s(&({ let b2729x0 = m_get_s(chk(&v_x__c485)?, "style", None)?; if !truthy(&b2729x0) { dict_from(vec![])? } else { b2729x0 } }), "size", Some(cget(&c_body_sz)?))?), &(mul(&(cget(&c_body_sz)?), &(m_get_s(&(cget(&c_cfg)?), "size_ratio", Some(P::Float(f64::from_bits(0x3ff2666666666666))))?))?))? && truthy(&(m_strip(&(m_get_s(chk(&v_x__c485)?, "text", Some(k(1)))?), 3)?)) && le(&(P::Int(len(&(m_get_s(chk(&v_x__c485)?, "text", Some(k(1)))?))?)), &(P::Int(160)))?) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?;
v__epauth = { let b2730x0 = P::Bool(ge(chk(&v__na)?, &(P::Int(3)))?); if truthy(&b2730x0) { P::Bool(le(chk(&v__np)?, chk(&v__na)?)?) } else { b2730x0 } };
v__epfirst = { let mut __r: Option<P> = None;
'l2731: {
{ let mut it2732 = mkiter(&cget(&c_seq)?)?; let mut cn2734: i64 = 0; while let Some(x2733) = it2732.next() {
v_j__c486 = P::Int(cn2734);
v_x__c486 = x2733;
cn2734 += 1;
if (eq(&(m_get_s(chk(&v_x__c486)?, "t", None)?), &(k(6)))? && truthy(&(m_get_s(chk(&v_x__c486)?, "outline", None)?))) {
{ __r = Some(rd(&v_j__c486)?); break 'l2731; }
}
} }
}
match __r { Some(x) => x, None => P::Int(0) } };
}
if (lt(&(P::Int(len(chk(&v_faq_ids)?)?)), &(P::Int(3)))? || !(truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "boldfaq")?)))) || !contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v_faq_ids = set_from(vec![])?;
}
let a2735 = P::Bool(truthy(chk(&v_faq_ids)?));
{ let __vv = a2735.clone(); setitem(glr(262), &P::Int(0), __vv)?; }
{ let mut it2736 = mkiter(&cget(&c_seq)?)?; let mut cn2738: i64 = 0; while let Some(x2737) = it2736.next() {
v_i = P::Int(cn2738);
v_b = x2737;
cn2738 += 1;
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? || (!eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? && !((eq(&(m_get_s(chk(&v_b)?, "role", None)?), &(k(138)))? && truthy(&(m_rx(glr(253), 0, &m_get_s(chk(&v_b)?, "text", Some(k(1)))?)?)) && truthy(&(f__next_is_table(cget(&c_seq)?, rd(&v_i)?)?)))))) {
continue;
}
if (truthy(&(m_get_s(chk(&v_b)?, "_cover", None)?)) || truthy(&(m_get_s(chk(&v_b)?, "_mast", None)?)) || (truthy(&(m_get_s(chk(&v_b)?, "_fwrow", None)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwfullrowblk")?))))) {
continue;
}
if (truthy(&(m_get_s(chk(&v_b)?, "_formtitle", None)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)))) {
v__ft = m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(chk(&v_b)?, "text", Some(k(1)))?, None)?), 3)?;
let a2739 = rd(&v__ft)?;
{ let __vv = a2739.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2740 = dict_from(vec![(k(174), k(69)), (k(175), P::None)])?;
{ let __vv = a2740.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
continue;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "r153Bfigcap")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?))) && truthy(&(m_rx(glr(253), 0, &m_get_s(chk(&v_b)?, "text", Some(k(1)))?)?)) && !contains(&(m_strip(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), 3)?), &(k(5)))?) {
v__pv = { let mut __r: Option<P> = None;
'l2741: {
{ let mut it2742 = mkiter(&list({ let mut v = items(&(slice(&(cget(&c_seq)?), &P::None, &rd(&v_i)?)?))?; v.reverse(); v }))?; while let Some(x2743) = it2742.next() {
v_x__c487 = x2743;
if !((eq(&(getitem_s(chk(&v_x__c487)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x__c487)?, "text", Some(k(1)))?), 3)?))))) {
{ __r = Some(rd(&v_x__c487)?); break 'l2741; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
v__nx = f__next_content(cget(&c_seq)?, rd(&v_i)?)?;
v__n2 = slice(&({ let mut __o: Vec<P> = Vec::new();
'l2744: {
{ let mut it2745 = mkiter(&slice(&(cget(&c_seq)?), &add(chk(&v_i)?, &(P::Int(1)))?, &P::None)?)?; while let Some(x2746) = it2745.next() {
v_x__c488 = x2746;
if !((eq(&(getitem_s(chk(&v_x__c488)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x__c488)?, "text", Some(k(1)))?), 3)?))))) {
__o.push(rd(&v_x__c488)?);
}
} }
}
list(__o) }), &P::None, &P::Int(2))?;
v__nt = if (!is_none(chk(&v__nx)?) && eq(&(getitem_s(chk(&v__nx)?, "t")?), &(k(6)))?) { m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v__nx)?, "text", Some(k(1)))?, None)?), 3)? } else { k(1) };
v__body = P::Bool((!is_none(chk(&v__nx)?) && eq(&(getitem_s(chk(&v__nx)?, "t")?), &(k(6)))? && (truthy(&(m_get_s(chk(&v__nx)?, "list", None)?)) || truthy(&(m_rx(glr(255), 0, &{ let b2747x0 = m_get_s(chk(&v__nx)?, "text", Some(k(1)))?; if !truthy(&b2747x0) { k(1) } else { b2747x0 } })?)) || ge(&(P::Int(len(chk(&v__nt)?)?)), &(P::Int(30)))? || truthy(&(m_rx(glr(249), 1, &rd(&v__nt)?)?)))));
if (!is_none(chk(&v__pv)?) && eq(&(getitem_s(chk(&v__pv)?, "t")?), &(k(32)))? && truthy(chk(&v__body)?) && !(truthy(&({ let mut __r = false;
'l2748: {
{ let mut it2749 = mkiter(&rd(&v__n2)?)?; while let Some(x2750) = it2749.next() {
v_x__c489 = x2750;
if contains(&(k(246)), &(getitem_s(chk(&v_x__c489)?, "t")?))? { __r = true; break 'l2748; }
} }
}
P::Bool(__r) }))) && !(truthy(&(m_rx(glr(253), 0, &m_get_s(chk(&v__nx)?, "text", Some(k(1)))?)?))) && (is_none(&(m_get_s(chk(&v__pv)?, "page", None)?)) || is_none(&(m_get_s(chk(&v_b)?, "page", None)?)) || eq(&(m_get_s(chk(&v__pv)?, "page", None)?), &(m_get_s(chk(&v_b)?, "page", None)?))?)) {
let _ = k(247);
let _ = slice(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &P::None, &P::Int(60))?;
continue;
}
}
if (truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "bfaceh")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?)))) {
v__bs = { let b2751x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b2751x0) { dict_from(vec![])? } else { b2751x0 } };
if (!(truthy(&(m_get_s(chk(&v__bs)?, "bold", None)?))) && !(truthy(&(cget(&c_body_bold)?))) && truthy(chk(&v_explicit)?) && !is(&(getitem(chk(&v_explicit)?, &P::Int(0))?), chk(&v_b)?)) {
v__fc = { let c_body_sz = c_body_sz.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(tup(vec![b_round(&(m_get_s(&({ let b2752x0 = m_get_s(&v_x, "style", None)?; if !truthy(&b2752x0) { dict_from(vec![])? } else { b2752x0 } }), "size", Some(cget(&c_body_sz)?))?), Some(&P::Int(1)))?, P::Bool(truthy(&(m_get_s(&({ let b2753x0 = m_get_s(&v_x, "style", None)?; if !truthy(&b2753x0) { dict_from(vec![])? } else { b2753x0 } }), "bold", None)?)))]))
})) };
v__f0 = call(&rd(&v__fc)?, &[rd(&v_b)?])?;
v__oth = { let mut __o: Vec<P> = Vec::new();
'l2754: {
{ let mut it2755 = mkiter(&rd(&v_explicit)?)?; while let Some(x2756) = it2755.next() {
v_x__c490 = x2756;
if !is(chk(&v_x__c490)?, chk(&v_b)?) {
__o.push(rd(&v_x__c490)?);
}
} }
}
list(__o) };
if (!(truthy(&({ let mut __r = false;
'l2757: {
{ let mut it2758 = mkiter(&rd(&v__oth)?)?; while let Some(x2759) = it2758.next() {
v_x__c491 = x2759;
if eq(&(call(&rd(&v__fc)?, &[rd(&v_x__c491)?])?), chk(&v__f0)?)? { __r = true; break 'l2757; }
} }
}
P::Bool(__r) }))) && ge(&(P::Int(len(chk(&v__oth)?)?)), &(P::Int(2)))? && truthy(&({ let mut __r = true;
'l2760: {
{ let mut it2761 = mkiter(&rd(&v__oth)?)?; while let Some(x2762) = it2761.next() {
v_x__c492 = x2762;
if !((truthy(&(getitem(&(call(&rd(&v__fc)?, &[rd(&v_x__c492)?])?), &P::Int(1))?)) || gt(&(getitem(&(call(&rd(&v__fc)?, &[rd(&v_x__c492)?])?), &P::Int(0))?), &(add(&(getitem(chk(&v__f0)?, &P::Int(0))?), &(P::Float(f64::from_bits(0x3fd0000000000000))))?))?)) { __r = false; break 'l2760; }
} }
}
P::Bool(__r) }))) {
let _ = k(248);
let _ = slice(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &P::None, &P::Int(60))?;
let _ = rd(&v__f0)?;
continue;
}
}
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "headfrag")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v__ft = m_strip(&(rx_sub(glr(29), &k(0), &m_get_s(chk(&v_b)?, "text", Some(k(1)))?, None)?), 3)?;
if (truthy(&(meth(&(slice(chk(&v__ft)?, &P::None, &P::Int(1))?), "islower", &[], &[])?)) && le(&(P::Int(len(&(meth(chk(&v__ft)?, "split", &[], &[])?))?)), &(P::Int(2)))? && truthy(&(m_startswith(chk(&v__ft)?, &k(199), false)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?)))) {
v__pv = { let mut __r: Option<P> = None;
'l2763: {
{ let mut it2764 = mkiter(&list({ let mut v = items(&(slice(&(cget(&c_seq)?), &P::None, &rd(&v_i)?)?))?; v.reverse(); v }))?; while let Some(x2765) = it2764.next() {
v_x__c493 = x2765;
if !((eq(&(getitem_s(chk(&v_x__c493)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x__c493)?, "text", Some(k(1)))?), 3)?))))) {
{ __r = Some(rd(&v_x__c493)?); break 'l2763; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (!is_none(chk(&v__pv)?) && eq(&(getitem_s(chk(&v__pv)?, "t")?), &(k(6)))? && truthy(&(m_strip(&(m_get_s(chk(&v__pv)?, "text", Some(k(1)))?), 3)?)) && !(truthy(&(m_rx(glr(193), 1, &m_strip(&(getitem_s(chk(&v__pv)?, "text")?), 3)?)?)))) {
let _ = k(249);
let _ = rd(&v__ft)?;
continue;
}
}
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "odtcols")?))) && eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(19)))? && ge(&(P::Int(len(&({ let b2766x0 = m_get_s(chk(&v_b)?, "cols", None)?; if !truthy(&b2766x0) { list(vec![]) } else { b2766x0 } }))?)), &(P::Int(2)))? && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "inh_outline", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?))) && !(truthy(&(m_rx(glr(194), 0, &m_strip(&({ let b2767x0 = getitem(&(getitem_s(chk(&v_b)?, "cols")?), &P::Int(0))?; if !truthy(&b2767x0) { k(1) } else { b2767x0 } }), 3)?)?))) && !(truthy(&(m_rx(glr(149), 1, &{ let b2768x0 = getitem(&(getitem_s(chk(&v_b)?, "cols")?), &P::Int(0))?; if !truthy(&b2768x0) { k(1) } else { b2768x0 } })?))) && !(truthy(&(m_rx(glr(195), 2, &{ let b2769x0 = getitem(&(getitem_s(chk(&v_b)?, "cols")?), &P::Int(-1))?; if !truthy(&b2769x0) { k(1) } else { b2769x0 } })?)))) {
let _ = k(250);
let _ = slice(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &P::None, &P::Int(60))?;
continue;
}
if (truthy(&(m_get_s(chk(&v_b)?, "_toctab", None)?)) || (truthy(&(m_rx(glr(196), 1, &m_get_s(chk(&v_b)?, "text", Some(k(1)))?)?)) && truthy(&({ let mut __r = false;
'l2770: {
{ let mut it2771 = mkiter(&tup(vec![sub(chk(&v_i)?, &(P::Int(1)))?, add(chk(&v_i)?, &(P::Int(1)))?]))?; while let Some(x2772) = it2771.next() {
v_j__c494 = x2772;
if ({ let c2773 = P::Int(0); let c2774 = rd(&v_j__c494)?; if le(&c2773, &c2774)? { let c2775 = P::Int(len(&(cget(&c_seq)?))?); lt(&c2774, &c2775)? } else { false } } && truthy(&(m_get_s(&(getitem(&(cget(&c_seq)?), &rd(&v_j__c494)?)?), "_toctab", None)?))) { __r = true; break 'l2770; }
} }
}
P::Bool(__r) })))) {
continue;
}
v_st = { let b2776x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b2776x0) { dict_from(vec![])? } else { b2776x0 } };
v_sz = m_get_s(chk(&v_st)?, "size", Some(cget(&c_body_sz)?))?;
v_txt = getitem_s(chk(&v_b)?, "text")?;
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwpamend")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && truthy(&(m_rx(glr(259), 0, &m_strip(chk(&v_txt)?, 3)?)?))) {
let _ = k(251);
let _ = slice(&(m_strip(chk(&v_txt)?, 3)?), &P::None, &P::Int(60))?;
continue;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwpcapnum")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && truthy(&(m_rx(glr(260), 0, &m_strip(chk(&v_txt)?, 3)?)?))) {
let _ = k(252);
let _ = slice(&(m_strip(chk(&v_txt)?, 3)?), &P::None, &P::Int(60))?;
continue;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "anglecap")?))) && !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "angleh")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?)) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && truthy(&(m_rx(glr(261), 0, &m_strip(chk(&v_txt)?, 3)?)?)) && (truthy(&(f__next_is_table(cget(&c_seq)?, rd(&v_i)?)?)) || (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "anglecap2")?))) && truthy(&(m_rx(glr(264), 0, &m_strip(chk(&v_txt)?, 3)?)?)) && !(truthy(&(m_rx(glr(305), 0, &m_strip(chk(&v_txt)?, 3)?)?)))))) {
continue;
}
if truthy(&(m_get_s(chk(&v_b)?, "_art", None)?)) {
let a2777 = dict_from(vec![(k(174), k(169)), (k(175), k(253))])?;
{ let __vv = a2777.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = k(254);
let _ = slice(&(m_strip(chk(&v_txt)?, 3)?), &P::None, &P::Int(60))?;
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
continue;
}
if truthy(&(m_get_s(chk(&v_b)?, "_tocref", None)?)) {
v_one0 = m_strip(&(rx_sub(glr(57), &k(0), &rd(&v_txt)?, None)?), 3)?;
let a2778 = rd(&v_one0)?;
{ let __vv = a2778.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2779 = dict_from(vec![(k(174), k(169)), (k(175), f_num_family(rd(&v_one0)?)?)])?;
{ let __vv = a2779.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = k(255);
let _ = slice(chk(&v_one0)?, &P::None, &P::Int(60))?;
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
continue;
}
if (truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)) && truthy(chk(&v_expl_ok)?) && (truthy(&(m_get_s(chk(&v_b)?, "mail_head", None)?)) || truthy(&(call(&rd(&v__snm)?, &[rd(&v_b)?])?)) || (truthy(chk(&v__eauth)?) && truthy(&(f__auth_ok(rd(&v_txt)?)?))) || (truthy(chk(&v__hauth)?) && truthy(&(f__auth_ok(rd(&v_txt)?)?)) && !(truthy(&(m_rx(glr(197), 2, &m_strip(chk(&v_txt)?, 3)?)?)))) || truthy(&(f__is_heading_text(rx_sub(glr(57), &k(0), &rd(&v_txt)?, None)?, P::Int(150), call(&cget(&c__cued)?, &[rd(&v_b)?])?)?)) || (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "outkv")?))) && truthy(&(call(&cget(&c__cued)?, &[rd(&v_b)?])?)) && truthy(&(m_rx(glr(198), 0, &rx_sub(glr(57), &k(0), &rd(&v_txt)?, None)?)?)) && truthy(&(f__is_heading_text(meth(&(meth(&(rx_sub(glr(57), &k(0), &rd(&v_txt)?, None)?), "replace", &[k(142), k(143), P::Int(1)], &[])?), "replace", &[k(144), k(143), P::Int(1)], &[])?, P::Int(150), P::Bool(true))?))) || (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "outkv2")?))) && truthy(&(call(&cget(&c__cued)?, &[rd(&v_b)?])?)) && truthy(&(f__outkv2_ok(rx_sub(glr(57), &k(0), &rd(&v_txt)?, None)?)?))) || (truthy(chk(&v__tph)?) && truthy(&(f__tph_ok(rd(&v_b)?, rx_sub(glr(57), &k(0), &rd(&v_txt)?, None)?)?))) || (truthy(&(cget(&c__lh_n)?)) && truthy(&(call(&rd(&v__longh_ok)?, &[rd(&v_b)?])?))))) {
let a2780 = rx_sub(glr(57), &k(0), &rd(&v_txt)?, None)?;
{ let __vv = a2780.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2781 = dict_from(vec![(k(174), k(16)), (k(44), getitem_s(chk(&v_b)?, "outline")?)])?;
{ let __vv = a2781.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
continue;
}
if is(&(m_get_s(&(cget(&c_cfg)?), "implicit_headings", None)?), &(P::Bool(false))) {
continue;
}
if (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(122)))? && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && truthy(&(m_get_s(chk(&v_b)?, "_toclink", None)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "epubtoclink")?)))) {
let _ = k(256);
let _ = slice(chk(&v_txt)?, &P::None, &P::Int(60))?;
continue;
}
if (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(122)))? && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "epubcap")?))) && truthy(&(f__epub_nothead(m_strip(&(rx_sub(glr(57), &k(0), &rd(&v_txt)?, None)?), 3)?)?))) {
let _ = k(257);
let _ = slice(chk(&v_txt)?, &P::None, &P::Int(60))?;
continue;
}
if truthy(&(m_get_s(&(m_get_s(chk(&v_b)?, "list", Some(dict_from(vec![])?))?), "explicit", None)?)) {
v_one0 = rx_sub(glr(57), &k(0), &rd(&v_txt)?, None)?;
v_li = getitem_s(chk(&v_b)?, "list")?;
v_nx = f__next_content(cget(&c_seq)?, rd(&v_i)?)?;
if (eq(&(m_get_s(chk(&v_li)?, "level", None)?), &(P::Int(0)))? && truthy(&(m_get_s(chk(&v_li)?, "ordered", None)?)) && truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)) && !(truthy(&(cget(&c_body_bold)?))) && ge(chk(&v_sz)?, &(sub(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3fd0000000000000))))?))? && le(&(P::Int(len(chk(&v_one0)?)?)), &(P::Int(80)))? && truthy(&(f__is_heading_text(rd(&v_one0)?, P::Int(80), P::Bool(false))?)) && !is_none(chk(&v_nx)?) && !(truthy(&(f__bold_run(cget(&c_seq)?, rd(&v_i)?, cget(&c_body_bold)?, cget(&c_body_sz)?)?)))) {
let a2782 = rd(&v_one0)?;
{ let __vv = a2782.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2783 = dict_from(vec![(k(174), k(169)), (k(175), f_num_family(rd(&v_one0)?)?)])?;
{ let __vv = a2783.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
continue;
}
if !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "bheadlist")?))) && eq(&(m_get_s(chk(&v_li)?, "level", None)?), &(P::Int(0)))? && !(truthy(&(m_get_s(chk(&v_li)?, "ordered", None)?))) && contains(glr(306), &(slice(&({ let b2784x0 = m_get_s(chk(&v_li)?, "marker", None)?; if !truthy(&b2784x0) { k(1) } else { b2784x0 } }), &P::None, &P::Int(1))?))? && truthy(&(m_rx(glr(255), 0, &rd(&v_one0)?)?)))) {
continue;
}
}
v_one = rx_sub(glr(57), &k(0), &rd(&v_txt)?, None)?;
v_big = { let b2785x0 = P::Bool(ge(chk(&v_sz)?, &(mul(&(cget(&c_body_sz)?), chk(&v_SZ)?)?))?); if !truthy(&b2785x0) { P::Bool(truthy(&(m_get_s(chk(&v_b)?, "_tsz", None)?))) } else { b2785x0 } };
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "tocitem")?))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && truthy(&(m_rx(glr(252), 0, &rd(&v_one)?)?)) && !(truthy(&(m_startswith(chk(&v_one)?, &k(151), true)?))) && truthy(&(f__toc_group(cget(&c_seq)?, rd(&v_i)?)?))) {
let _ = k(258);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(80))?;
let a2786 = add(&(k(151)), chk(&v_one)?)?;
{ let __vv = a2786.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2787 = dict_from(vec![(k(44), P::Int(0)), (k(45), P::Bool(false)), (k(46), k(59)), (k(259), P::Bool(false)), (k(47), P::Bool(true)), (k(8), P::Bool(true)), (k(260), P::Bool(true))])?;
{ let __vv = a2787.clone(); setitem_s(chk(&v_b)?, "list", __vv)?; }
continue;
}
if (!(truthy(&(cget(&c_cands)?))) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "titlelabel")?))) && truthy(&(m_rx(glr(311), 0, &rd(&v_one)?)?)) && le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(200)))? && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?)))) {
let a2788 = rd(&v_one)?;
{ let __vv = a2788.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2789 = dict_from(vec![(k(174), k(69)), (k(175), P::None), (k(261), P::Bool(true))])?;
{ let __vv = a2789.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = k(262);
let _ = rd(&v_one)?;
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
continue;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "msent")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && !is(chk(&v_b)?, chk(&v_title_p)?) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_rx(glr(305), 0, &rd(&v_one)?)?))) && lt(chk(&v_sz)?, &(mul(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3ff0cccccccccccd))))?))?) {
v_mm = m_rx(glr(307), 0, &rd(&v_one)?)?;
if (truthy(chk(&v_mm)?) && (ge(&(P::Int(len(&(m_group1(chk(&v_mm)?, Some(&P::Int(1)))?))?)), &(P::Int(50)))? || truthy(&(m_rx(glr(199), 1, &m_group1(chk(&v_mm)?, Some(&P::Int(1)))?)?)))) {
let _ = k(263);
let _ = rd(&v_one)?;
let a2790 = P::Bool(true);
{ let __vv = a2790.clone(); setitem_s(chk(&v_b)?, "_msent", __vv)?; }
continue;
}
}
if !(truthy(&(f__is_heading_text(rd(&v_one)?, if is(chk(&v_b)?, chk(&v_title_p)?) { P::Int(200) } else { if (truthy(&(m_get_s(chk(&v_b)?, "_banner", None)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "tabpart")?)))) { P::Int(150) } else { if truthy(&(m_get_s(chk(&v_b)?, "merged_lines", None)?)) { P::Int(100) } else { if contains(chk(&v_faq_ids)?, &(id_of(chk(&v_b)?)?))? { P::Int(200) } else { if (truthy(chk(&v_big)?) && eq(&(m_get_s(&({ let b2791x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b2791x0) { dict_from(vec![])? } else { b2791x0 } }), "align", None)?), &(k(79)))?) { P::Int(120) } else { if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "ulsub")?))) && truthy(&(f__ulsub_ok(rd(&v_b)?, rd(&v_one)?)?))) { P::Int(150) } else { P::Int(80) } } } } } }, { let b2792x0 = P::Bool(contains(chk(&v_faq_ids)?, &(id_of(chk(&v_b)?)?))?); if !truthy(&b2792x0) { let b2792x1 = m_get_s(chk(&v_b)?, "_bnd", None)?; if !truthy(&b2792x1) { let b2792x2 = { let b2793x0 = getitem(glr(318), &P::Int(0))?; if truthy(&b2793x0) { P::Bool(is(chk(&v_b)?, chk(&v_title_p)?)) } else { b2793x0 } }; if !truthy(&b2792x2) { { let b2794x0 = rd(&v_big)?; if truthy(&b2794x0) { { let b2795x0 = P::Bool(!(truthy(&(m_rx(glr(98), 1, &rd(&v_one)?)?)))); if !truthy(&b2795x0) { { let b2796x0 = P::Bool(ge(chk(&v_sz)?, &(mul(&(P::Float(f64::from_bits(0x3ff8000000000000))), &(cget(&c_body_sz)?))?))?); if truthy(&b2796x0) { let b2796x1 = P::Bool(le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(60)))?); if truthy(&b2796x1) { P::Bool(!contains(chk(&v_one)?, &(k(264)))?) } else { b2796x1 } } else { b2796x0 } } } else { b2795x0 } } } else { b2794x0 } } } else { b2792x2 } } else { b2792x1 } } else { b2792x0 } })?))) {
if (truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)) && !(truthy(&(cget(&c_body_bold)?))) && gt(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(30)))? && truthy(&(m_rx(glr(251), 1, &rd(&v_one)?)?)) && truthy(&(f_num_family(rd(&v_one)?)?))) {
let a2797 = P::Bool(true);
{ let __vv = a2797.clone(); setitem_s(chk(&v_b)?, "plain_line", __vv)?; }
}
continue;
}
v_fam = f_num_family(rd(&v_one)?)?;
if (!(truthy(chk(&v_fam)?)) && le(&(P::Int(len(&(rx_sub(glr(130), &k(1), &rd(&v_one)?, None)?))?)), &(P::Int(12)))? && !(truthy(chk(&v_big)?)) && !(truthy(&({ let mut __r = false;
'l2798: {
{ let mut it2799 = mkiter(&rd(&v_one)?)?; while let Some(x2800) = it2799.next() {
v_ch__c495 = x2800;
if (truthy(&(meth(chk(&v_ch__c495)?, "isalpha", &[], &[])?)) && eq(&(meth(chk(&v_ch__c495)?, "lower", &[], &[])?), &(meth(chk(&v_ch__c495)?, "upper", &[], &[])?))?) { __r = true; break 'l2798; }
} }
}
P::Bool(__r) }))) && ge(&(f__count_norm(rd(&v_paras)?, meth(&(rx_sub(glr(130), &k(1), &rd(&v_one)?, None)?), "lower", &[], &[])?, P::Int(2))?), &(P::Int(2)))?) {
continue;
}
v_boldish = { let b2801x0 = P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?))); if truthy(&b2801x0) { let b2801x1 = P::Bool(!(truthy(&(cget(&c_body_bold)?)))); if truthy(&b2801x1) { { let b2802x0 = P::Bool(ge(chk(&v_sz)?, &(sub(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3fd0000000000000))))?))?); if !truthy(&b2802x0) { { let b2803x0 = P::Bool(contains(glr(272), chk(&v_fam)?)?); if truthy(&b2803x0) { P::Bool(ge(chk(&v_sz)?, &(mul(&(P::Float(f64::from_bits(0x3feccccccccccccd))), &(cget(&c_body_sz)?))?))?) } else { b2803x0 } } } else { b2802x0 } } } else { b2801x1 } } else { b2801x0 } };
if (!(truthy(chk(&v_boldish)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "bandhead")?))) && truthy(&(m_get_s(chk(&v_b)?, "_banner", None)?)) && truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)) && !(truthy(&(cget(&c_body_bold)?))) && ge(chk(&v_sz)?, &(mul(&(P::Float(f64::from_bits(0x3fe999999999999a))), &(cget(&c_body_sz)?))?))?) {
v_boldish = P::Bool(true);
}
v__bandbb = { let b2804x0 = P::Bool(hconv(&(cget(&c_cfg)?), "bandbb")?); if truthy(&b2804x0) { let b2804x1 = m_get_s(chk(&v_b)?, "_degband", None)?; if truthy(&b2804x1) { let b2804x2 = m_get_s(chk(&v_st)?, "bold", None)?; if truthy(&b2804x2) { let b2804x3 = P::Bool(ge(chk(&v_sz)?, &(mul(&(P::Float(f64::from_bits(0x3fe999999999999a))), &(cget(&c_body_sz)?))?))?); if truthy(&b2804x3) { let b2804x4 = P::Bool(!(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?)))); if truthy(&b2804x4) { P::Bool(contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) } else { b2804x4 } } else { b2804x3 } } else { b2804x2 } } else { b2804x1 } } else { b2804x0 } };
if (!(truthy(chk(&v_boldish)?)) && truthy(chk(&v__bandbb)?)) {
v_boldish = P::Bool(true);
let _ = k(265);
let _ = rd(&v_one)?;
}
if (!(truthy(chk(&v_boldish)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "localbold")?))) && truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)) && !(truthy(&(cget(&c_body_bold)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v__nx = f__next_content(cget(&c_seq)?, rd(&v_i)?)?;
v__ns = { let b2805x0 = m_get_s(&({ let b2806x0 = rd(&v__nx)?; if !truthy(&b2806x0) { dict_from(vec![])? } else { b2806x0 } }), "style", None)?; if !truthy(&b2805x0) { dict_from(vec![])? } else { b2805x0 } };
if (!is_none(chk(&v__nx)?) && eq(&(getitem_s(chk(&v__nx)?, "t")?), &(k(6)))? && !(truthy(&(m_get_s(chk(&v__ns)?, "bold", None)?))) && gt(&(m_get_s(chk(&v__ns)?, "size", Some(P::Int(0)))?), &(P::Int(0)))? && ge(chk(&v_sz)?, &(sub(&(getitem_s(chk(&v__ns)?, "size")?), &(P::Float(f64::from_bits(0x3fd0000000000000))))?))? && ge(chk(&v_sz)?, &(mul(&(P::Float(f64::from_bits(0x3fe999999999999a))), &(cget(&c_body_sz)?))?))?) {
if !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "r13guards")?))) && truthy(&(m_rx(glr(200), 0, &rd(&v_one)?)?)))) {
v_boldish = P::Bool(true);
let _ = k(266);
let _ = rd(&v_one)?;
}
} else {
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "lbtable")?))) && !is_none(chk(&v__nx)?) && eq(&(getitem_s(chk(&v__nx)?, "t")?), &(k(21)))? && ge(chk(&v_sz)?, &(mul(&(P::Float(f64::from_bits(0x3fe3333333333333))), &(cget(&c_body_sz)?))?))? && le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(60)))? && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && !(truthy(&(m_rx(glr(249), 1, &rd(&v_one)?)?))) && truthy(&(f__tbl_sizes_le(rd(&v__nx)?, add(chk(&v_sz)?, &(P::Float(f64::from_bits(0x3fd0000000000000))))?)?))) {
v_boldish = P::Bool(true);
let _ = k(267);
let _ = rd(&v_one)?;
}
}
}
if (!(truthy(chk(&v_boldish)?)) && truthy(&(cget(&c_body_bold)?)) && truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "bbhead")?))) && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(80)))? && ge(chk(&v_sz)?, &(sub(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3fd0000000000000))))?))? && !(truthy(&(m_rx(glr(249), 1, &rd(&v_one)?)?)))) {
v__nx = f__next_content(cget(&c_seq)?, rd(&v_i)?)?;
if (!is_none(chk(&v__nx)?) && (contains(&(k(268)), &(getitem_s(chk(&v__nx)?, "t")?))? || (eq(&(getitem_s(chk(&v__nx)?, "t")?), &(k(6)))? && !(truthy(&(m_get_s(&({ let b2807x0 = m_get_s(chk(&v__nx)?, "style", None)?; if !truthy(&b2807x0) { dict_from(vec![])? } else { b2807x0 } }), "bold", None)?))))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && !(truthy(&(f__bold_run(cget(&c_seq)?, rd(&v_i)?, P::Bool(false), cget(&c_body_sz)?)?)))) {
v_boldish = P::Bool(true);
let _ = k(269);
let _ = rd(&v_one)?;
} else {
if (!is_none(chk(&v__nx)?) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "numboldrun")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && truthy(&(f__bold_run_numbered(cget(&c_seq)?, rd(&v_i)?, P::Bool(false), cget(&c_body_sz)?)?))) {
v_boldish = P::Bool(true);
let _ = k(270);
let _ = rd(&v_one)?;
}
}
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "htmlsty")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(121)))? && (truthy(chk(&v_big)?) || truthy(chk(&v_boldish)?)) && !(truthy(chk(&v_fam)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "banner", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "_banner", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "_tsz", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "_cover", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "_mast", None)?))) && !is(chk(&v_b)?, chk(&v_title_p)?)) {
v__hs_first = { let mut __r: Option<P> = None;
'l2808: {
{ let mut it2809 = mkiter(&cget(&c_seq)?)?; while let Some(x2810) = it2809.next() {
v_x__c496 = x2810;
if (eq(&(getitem_s(chk(&v_x__c496)?, "t")?), &(k(6)))? && !(truthy(&(m_get_s(chk(&v_x__c496)?, "outline", None)?))) && truthy(&(m_strip(&({ let b2811x0 = m_get_s(chk(&v_x__c496)?, "text", None)?; if !truthy(&b2811x0) { k(1) } else { b2811x0 } }), 3)?))) {
{ __r = Some(rd(&v_x__c496)?); break 'l2808; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
v__hs_l = { let b2812x0 = m_get_s(&({ let b2813x0 = rd(&v__hs_first)?; if !truthy(&b2813x0) { dict_from(vec![])? } else { b2813x0 } }), "links", None)?; if !truthy(&b2812x0) { list(vec![]) } else { b2812x0 } };
if (!is_none(chk(&v__hs_first)?) && ge(&(P::Int(len(chk(&v__hs_l)?)?)), &(P::Int(2)))? && ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2814: {
{ let mut it2815 = mkiter(&rd(&v__hs_l)?)?; while let Some(x2816) = it2815.next() {
v_y__c497 = x2816;
__o.push(P::Int(len(&(getitem(chk(&v_y__c497)?, &P::Int(0))?))?));
} }
}
__o }, None)?), &(mul(&(P::Float(f64::from_bits(0x3fe6666666666666))), &(P::Int(len(&(rx_sub(glr(29), &k(1), &{ let b2817x0 = m_get_s(chk(&v__hs_first)?, "text", None)?; if !truthy(&b2817x0) { k(1) } else { b2817x0 } }, None)?))?)))?))?) {
v__hs_first = P::None;
}
if !is(chk(&v_b)?, chk(&v__hs_first)?) {
let _ = k(271);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(60))?;
continue;
}
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "lstparent")?))) && (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(230)))? || (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(272)))? && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "dllstparent")?))))) && eq(chk(&v_fam)?, &(k(273)))? && !(truthy(chk(&v_big)?)) && (truthy(chk(&v_boldish)?) || (truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)) && !(truthy(&(cget(&c_body_bold)?))))) && truthy(&(f__lstparent_dec(cget(&c_seq)?, rd(&v_i)?, rd(&v_one)?, rd(&v_b)?)?))) {
let a2818 = P::Bool(true);
{ let __vv = a2818.clone(); setitem_s(chk(&v_b)?, "_lp", __vv)?; }
let _ = k(274);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(60))?;
continue;
}
v_bm = m_rx(glr(255), 0, &rd(&v_one)?)?;
if (truthy(chk(&v_bm)?) && truthy(&(m_rx(glr(201), 0, &m_group1(chk(&v_bm)?, Some(&P::Int(1)))?)?)) && (truthy(chk(&v_big)?) || truthy(chk(&v_boldish)?))) {
v_bm = P::None;
}
v_attach = { let b2819x0 = P::Bool(!is_none(&(m_rx(glr(305), 0, &rd(&v_one)?)?))); if truthy(&b2819x0) { let b2819x1 = P::Bool(!(truthy(&(m_rx(glr(98), 1, &rd(&v_one)?)?)))); if truthy(&b2819x1) { P::Bool(lt(&(P::Int(len(&(meth(glr(202), "findall", &[rd(&v_one)?], &[])?))?)), &(P::Int(2)))?) } else { b2819x1 } } else { b2819x0 } };
if (truthy(chk(&v_attach)?) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "attdiv")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && truthy(&(f__att_divider(cget(&c_seq)?, rd(&v_i)?, rd(&v_one)?)?))) {
let _ = k(275);
let _ = rd(&v_one)?;
continue;
}
v_att_br = { let b2820x0 = rd(&v_attach)?; if truthy(&b2820x0) { let b2820x1 = P::Bool(!is_none(&(m_rx(glr(203), 0, &rd(&v_one)?)?))); if truthy(&b2820x1) { P::Bool(!is_none(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?))) } else { b2820x1 } } else { b2820x0 } };
if (truthy(chk(&v_attach)?) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "attmark")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && truthy(&(m_rx(glr(304), 0, &rd(&v_one)?)?)) && !is_none(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?))) {
let a2821 = P::Bool(true);
{ let __vv = a2821.clone(); setitem_s(chk(&v_b)?, "_attmark", __vv)?; }
let _ = k(276);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(60))?;
continue;
}
if ((truthy(chk(&v_big)?) || truthy(chk(&v_boldish)?) || truthy(&(m_get_s(chk(&v_b)?, "banner", None)?)) || truthy(chk(&v_att_br)?) || (truthy(chk(&v_attach)?) && truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)))) && truthy(chk(&v_attach)?)) {
let a2822 = rd(&v_one)?;
{ let __vv = a2822.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2823 = dict_from(vec![(k(174), k(277)), (k(175), P::None)])?;
{ let __vv = a2823.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (contains(chk(&v_hnum_fams)?, chk(&v_fam)?)? && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && ((eq(chk(&v_fam)?, &(k(278)))? && ge(chk(&v_sz)?, &(sub(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3fd0000000000000))))?))?) || (ge(chk(&v_sz)?, &(add(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3fe8000000000000))))?))? && ge(chk(&v_sz)?, &(mul(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3ff0cccccccccccd))))?))?) || (truthy(chk(&v_body_font)?) && truthy(&(m_get_s(chk(&v_st)?, "font", None)?)) && !eq(&(getitem_s(chk(&v_st)?, "font")?), chk(&v_body_font)?)? && (ge(chk(&v_sz)?, &(cget(&c_body_sz)?))? || (truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?)) && ge(chk(&v_sz)?, &(mul(&(P::Float(f64::from_bits(0x3feccccccccccccd))), &(cget(&c_body_sz)?))?))?)))) && le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(45)))? && !(truthy(&(m_rx(glr(249), 1, &rd(&v_one)?)?))) && !is_none(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?)) && !(truthy(chk(&v_big)?)) && !(truthy(&(m_rx(glr(204), 0, &rd(&v_one)?)?))) && !(truthy(&(m_rx(glr(205), 1, &rd(&v_one)?)?)))) {
let a2824 = rd(&v_one)?;
{ let __vv = a2824.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2825 = dict_from(vec![(k(174), k(69)), (k(175), rd(&v_fam)?)])?;
{ let __vv = a2825.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "attdiv")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(f__att_listcont(cget(&c_seq)?, rd(&v_i)?, rd(&v_one)?)?))) {
let a2826 = P::Bool(true);
{ let __vv = a2826.clone(); setitem_s(chk(&v_b)?, "_attcont", __vv)?; }
}
let _ = k(279);
let _ = rd(&v_one)?;
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (truthy(chk(&v_big)?) && !(truthy(chk(&v_bm)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "bigplain")?))) && (contains(&(k(280)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? || (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(19)))? && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "bigplo25")?))) && !(truthy(&(m_get_s(chk(&v_b)?, "inh_outline", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "title_style", None)?))) && truthy(&({ let mut __r = false;
'l2827: {
{ let mut it2828 = mkiter(&slice(&(cget(&c_seq)?), &P::None, &rd(&v_i)?)?)?; while let Some(x2829) = it2828.next() {
v_x__c498 = x2829;
if (eq(&(getitem_s(chk(&v_x__c498)?, "t")?), &(k(6)))? && truthy(&(m_strip(&({ let b2830x0 = m_get_s(chk(&v_x__c498)?, "text", None)?; if !truthy(&b2830x0) { k(1) } else { b2830x0 } }), 3)?))) { __r = true; break 'l2827; }
} }
}
P::Bool(__r) })) && !(truthy(&(m_rx(glr(206), 0, &rd(&v_one)?)?))))) && !(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "_tsz", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "banner", None)?))) && !contains(chk(&v_faq_ids)?, &(id_of(chk(&v_b)?)?))? && lt(chk(&v_sz)?, &(mul(&(P::Float(f64::from_bits(0x3ff3333333333333))), &(cget(&c_body_sz)?))?))?) {
let _ = k(281);
let _ = rd(&v_one)?;
let _ = rd(&v_sz)?;
let _ = cget(&c_body_sz)?;
if eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(19)))? {
let a2831 = P::Bool(true);
{ let __vv = a2831.clone(); setitem_s(chk(&v_b)?, "_italicsub", __vv)?; }
}
continue;
} else {
if (truthy(chk(&v_big)?) && !(truthy(chk(&v_bm)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "italicsub")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && truthy(&(m_get_s(chk(&v_st)?, "italic", None)?)) && !(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "banner", None)?))) && !(truthy(chk(&v_fam)?)) && contains(&(k(208)), &(m_get_s(&({ let b2832x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b2832x0) { dict_from(vec![])? } else { b2832x0 } }), "align", None)?))? && ge(&(P::Int(len(&(meth(chk(&v_one)?, "split", &[], &[])?))?)), &(P::Int(4)))?) {
let _ = k(282);
let _ = rd(&v_one)?;
let a2833 = P::Bool(true);
{ let __vv = a2833.clone(); setitem_s(chk(&v_b)?, "_italicsub", __vv)?; }
continue;
} else {
if (truthy(chk(&v_big)?) && !(truthy(chk(&v_bm)?)) && truthy(chk(&v__epauth)?) && lt(chk(&v_i)?, chk(&v__epfirst)?)? && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)))) {
let _ = k(283);
let _ = rd(&v_one)?;
continue;
} else {
if (truthy(chk(&v_big)?) && !(truthy(chk(&v_bm)?))) {
let a2834 = rd(&v_one)?;
{ let __vv = a2834.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2835 = dict_from(vec![(k(174), k(69)), (k(175), rd(&v_fam)?)])?;
{ let __vv = a2835.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (contains(chk(&v_faq_ids)?, &(id_of(chk(&v_b)?)?))? && !(truthy(chk(&v_bm)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "banner", None)?)))) {
let _ = k(284);
let _ = rd(&v_one)?;
let a2836 = dict_from(vec![(k(174), k(169)), (k(175), rd(&v_fam)?)])?;
{ let __vv = a2836.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (truthy(chk(&v_boldish)?) && !(truthy(chk(&v_fam)?)) && truthy(&(m_startswith(&(m_strip(chk(&v_one)?, 2)?), &k(9), false)?)) && !(truthy(chk(&v_big)?)) && truthy(&(m_get_s(&({ let b2837x0 = f__next_content(cget(&c_seq)?, rd(&v_i)?)?; if !truthy(&b2837x0) { dict_from(vec![])? } else { b2837x0 } }), "list", None)?)) && !(eq(&(m_get_s(&({ let b2838x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b2838x0) { dict_from(vec![])? } else { b2838x0 } }), "align", None)?), &(k(79)))?) && !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hintro0")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && !(truthy(&(m_rx(glr(207), 0, &{ let b2839x0 = m_get_s(&({ let b2840x0 = f__next_content(cget(&c_seq)?, rd(&v_i)?)?; if !truthy(&b2840x0) { dict_from(vec![])? } else { b2840x0 } }), "text", None)?; if !truthy(&b2839x0) { k(1) } else { b2839x0 } })?)))))) {
let _ = k(285);
let _ = rd(&v_one)?;
continue;
} else {
if (truthy(chk(&v_boldish)?) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "lblrun")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && !(truthy(chk(&v_fam)?)) && !(truthy(chk(&v_bm)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "_banner", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "banner", None)?))) && eq(&(f__lbl_run(cget(&c_seq)?, rd(&v_i)?, cget(&c_body_bold)?, cget(&c_body_sz)?)?), &(k(167)))? && is_none(&({ let _ = k(286); let _ = rd(&v_one)?;  P::None }))) {
let a2841 = P::Bool(true);
{ let __vv = a2841.clone(); setitem_s(chk(&v_b)?, "_italicsub", __vv)?; }
continue;
} else {
if (truthy(chk(&v_boldish)?) && (truthy(chk(&v_fam)?) || le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(80)))?) && !(truthy(chk(&v_bm)?)) && !(truthy(&(f__arrow_led(rd(&v_one)?)?))) && (!(truthy(&(f__bold_run(cget(&c_seq)?, rd(&v_i)?, cget(&c_body_bold)?, cget(&c_body_sz)?)?))) || truthy(chk(&v__bandbb)?) || (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "lblrun")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && !(truthy(chk(&v_fam)?)) && eq(&(f__lbl_run(cget(&c_seq)?, rd(&v_i)?, cget(&c_body_bold)?, cget(&c_body_sz)?)?), &(k(166)))? && is_none(&({ let _ = k(287); let _ = rd(&v_one)?;  P::None }))) || (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "numboldrun")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && truthy(&(f__bold_run_numbered(cget(&c_seq)?, rd(&v_i)?, cget(&c_body_bold)?, cget(&c_body_sz)?)?)) && is_none(&({ let _ = k(270); let _ = rd(&v_one)?;  P::None }))))) {
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "fieldlbl")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && !(truthy(chk(&v_fam)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "_banner", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "banner", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(40)))? && !(truthy(chk(&v_big)?)) && truthy(&(f__empty_after(cget(&c_seq)?, rd(&v_i)?)?))) {
let _ = k(288);
let _ = rd(&v_one)?;
continue;
}
let a2842 = dict_from(vec![(k(174), k(169)), (k(175), rd(&v_fam)?)])?;
{ let __vv = a2842.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (truthy(&(m_get_s(chk(&v_st)?, "underline", None)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "links", None)?))) && !(truthy(chk(&v_bm)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && (le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(80)))? || (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "ulsub")?))) && le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(150)))? && truthy(&(f__ulsub_ok(rd(&v_b)?, rd(&v_one)?)?)))) && !(truthy(&(m_rx(glr(249), 1, &rd(&v_one)?)?))) && (truthy(chk(&v_fam)?) || ge(&(P::Int(len(&(rx_sub(glr(130), &k(1), &rd(&v_one)?, None)?))?)), &(P::Int(4)))?) && !(truthy(&(f__arrow_led(rd(&v_one)?)?))) && !is_none(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?)) && le(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2843: {
{ let mut it2844 = mkiter(&rd(&v_paras)?)?; while let Some(x2845) = it2844.next() {
v_x__c499 = x2845;
if truthy(&(m_get_s(&({ let b2846x0 = m_get_s(chk(&v_x__c499)?, "style", None)?; if !truthy(&b2846x0) { dict_from(vec![])? } else { b2846x0 } }), "underline", None)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(b_minmax(vec![P::Int(6), floordiv(&(P::Int(len(chk(&v_paras)?)?)), &(P::Int(10)))?], None, None, true)?))? && !(truthy(&(if (truthy(chk(&v_i)?) && eq(&(getitem_s(&(getitem(&(cget(&c_seq)?), &sub(chk(&v_i)?, &(P::Int(1)))?)?), "t")?), &(k(6)))?) { { let b2847x0 = m_get_s(&({ let b2848x0 = m_get_s(&(getitem(&(cget(&c_seq)?), &sub(chk(&v_i)?, &(P::Int(1)))?)?), "style", None)?; if !truthy(&b2848x0) { dict_from(vec![])? } else { b2848x0 } }), "underline", None)?; if truthy(&b2847x0) { P::Bool(!((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "mirrorhead")?))) && truthy(&(f__script_flip(m_get_s(&(getitem(&(cget(&c_seq)?), &sub(chk(&v_i)?, &(P::Int(1)))?)?), "text", Some(k(1)))?, rd(&v_one)?)?))))) } else { b2847x0 } } } else { P::Bool(false) })))) {
let a2849 = dict_from(vec![(k(174), k(169)), (k(175), rd(&v_fam)?)])?;
{ let __vv = a2849.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (truthy(&(m_get_s(chk(&v_b)?, "banner", None)?)) && ge(chk(&v_sz)?, &(mul(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3ff0cccccccccccd))))?))? && le(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(45)))? && !(truthy(&(m_rx(glr(249), 1, &rd(&v_one)?)?))) && !(truthy(chk(&v_bm)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && !is_none(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?)) && !(truthy(&(m_rx(glr(163), 2, &rd(&v_one)?)?)))) {
let a2850 = dict_from(vec![(k(174), k(69)), (k(175), rd(&v_fam)?)])?;
{ let __vv = a2850.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "angletag")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(m_rx(glr(252), 0, &rd(&v_one)?)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && truthy(&(f__angle_tag(cget(&c_seq)?, rd(&v_i)?, rd(&v_sz)?, cget(&c_body_sz)?)?))) {
let _ = k(289);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(80))?;
let a2851 = P::Bool(true);
{ let __vv = a2851.clone(); setitem_s(chk(&v_b)?, "_angletag", __vv)?; }
} else {
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "angleh")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(m_rx(glr(252), 0, &rd(&v_one)?)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && !(truthy(&(m_rx(glr(208), 1, &rd(&v_one)?)?))) && !is_none(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?))) {
let a2852 = dict_from(vec![(k(174), k(290)), (k(175), P::None)])?;
{ let __vv = a2852.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = k(291);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(80))?;
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "brkhead")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(m_rx(glr(313), 0, &rd(&v_one)?)?)) && !(truthy(&(m_rx(glr(315), 0, &rd(&v_one)?)?))) && !contains(&(m_strip(&(getitem_s(chk(&v_b)?, "text")?), 3)?), &(k(5)))? && !(truthy(&(m_rx(glr(314), 1, &rd(&v_one)?)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) && !(truthy(&(m_rx(glr(249), 1, &rd(&v_one)?)?))) && !is_none(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?)) && contains(&(k(231)), &(getitem_s(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?), "t")?))?) {
let a2853 = dict_from(vec![(k(174), k(290)), (k(175), P::None)])?;
{ let __vv = a2853.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = k(292);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(80))?;
let _ = P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)));
let _ = rd(&v_sz)?;
let _ = cget(&c_body_sz)?;
let _ = P::Int(len(chk(&v_one)?)?);
let _ = P::Bool(!is_none(&(m_get(&(cget(&c_box_of)?), &id_of(chk(&v_b)?)?, None)?)));
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (truthy(&(m_rx(glr(253), 0, &rd(&v_one)?)?)) && (truthy(chk(&v_big)?) || truthy(chk(&v_boldish)?) || truthy(&(m_get_s(chk(&v_b)?, "banner", None)?)) || truthy(&({ let mut __r = false;
'l2854: {
{ let mut it2855 = mkiter(&rd(&v_one)?)?; while let Some(x2856) = it2855.next() {
v_ch__c500 = x2856;
if (truthy(&(meth(chk(&v_ch__c500)?, "isalpha", &[], &[])?)) && eq(&(meth(chk(&v_ch__c500)?, "lower", &[], &[])?), &(meth(chk(&v_ch__c500)?, "upper", &[], &[])?))?) { __r = true; break 'l2854; }
} }
}
P::Bool(__r) }))) && !(truthy(&(m_rx(glr(310), 0, &meth(chk(&v_one)?, "strip", &[k(293)], &[])?)?))) && !((ge(&(P::Int(len(&(meth(glr(149), "findall", &[rd(&v_one)?], &[])?))?)), &(P::Int(3)))? && le(&(P::Int(len(&(meth(glr(209), "findall", &[rd(&v_one)?], &[])?))?)), &(P::Int(4)))?)) && !(truthy(&(m_rx(glr(271), 0, &meth(chk(&v_one)?, "strip", &[k(294)], &[])?)?))) && !(truthy(&(m_rx(glr(210), 2, &meth(chk(&v_one)?, "strip", &[k(294)], &[])?)?))) && !is_none(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?)) && !((eq(&(getitem_s(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?), "t")?), &(k(6)))? && truthy(&(m_rx(glr(253), 0, &m_get_s(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?), "text", Some(k(1)))?)?))))) {
let a2857 = dict_from(vec![(k(174), k(290)), (k(175), P::None)])?;
{ let __vv = a2857.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (truthy(chk(&v_bm)?) && contains(glr(306), &(m_group1(chk(&v_bm)?, Some(&P::Int(1)))?))? && truthy(&(m_rx(glr(305), 0, &slice(chk(&v_one)?, &P::Int(len(&(m_group1(chk(&v_bm)?, Some(&P::Int(0)))?))?), &P::None)?)?)) && gt(chk(&v_sz)?, &(cget(&c_body_sz)?))?) {
let a2858 = dict_from(vec![(k(174), k(277)), (k(175), P::None)])?;
{ let __vv = a2858.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
} else {
if (truthy(chk(&v_bm)?) && !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "floatbelow")?))) && truthy(&(m_rx(glr(211), 2, &slice(chk(&v_one)?, &P::Int(len(&(m_group1(chk(&v_bm)?, Some(&P::Int(0)))?))?), &P::None)?)?)) && gt(chk(&v_i)?, &(P::Int(0)))? && truthy(&(m_rx(glr(212), 0, &{ let b2859x0 = m_get_s(&(getitem(&(cget(&c_seq)?), &sub(chk(&v_i)?, &(P::Int(1)))?)?), "text", None)?; if !truthy(&b2859x0) { k(1) } else { b2859x0 } })?)))) && truthy(chk(&v_bm)?) && contains(glr(306), &(m_group1(chk(&v_bm)?, Some(&P::Int(1)))?))? && !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "notebox")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(f__in_note_block(cget(&c_seq)?, rd(&v_i)?)?)))) && le(&(f__blen(rd(&v_one)?, rd(&v_bm)?, cget(&c_cfg)?, m_get_s(chk(&v_st)?, "bold", None)?, { let b2860x0 = P::Bool(ge(chk(&v_sz)?, &(add(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3fe0000000000000))))?))?); if !truthy(&b2860x0) { f__kv_nested(slice(chk(&v_one)?, &P::Int(len(&(m_group1(chk(&v_bm)?, Some(&P::Int(0)))?))?), &P::None)?, cget(&c_cfg)?)? } else { b2860x0 } })?), &(if truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)) { P::Int(60) } else { if (ge(chk(&v_sz)?, &(add(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3fe0000000000000))))?))? || truthy(&(f__kv_nested(slice(chk(&v_one)?, &P::Int(len(&(m_group1(chk(&v_bm)?, Some(&P::Int(0)))?))?), &P::None)?, cget(&c_cfg)?)?))) { P::Int(45) } else { P::Int(24) } }))? && !(truthy(&(m_rx(glr(249), 1, &rd(&v_one)?)?))) && !(truthy(&(m_rx(glr(250), 1, &rd(&v_one)?)?))) && !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "enclbul3")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(f__label_colon(slice(chk(&v_one)?, &P::Int(len(&(m_group1(chk(&v_bm)?, Some(&P::Int(0)))?))?), &P::None)?)?)))) && (!(truthy(&(f__bhead_kv(slice(chk(&v_one)?, &P::Int(len(&(m_group1(chk(&v_bm)?, Some(&P::Int(0)))?))?), &P::None)?, cget(&c_cfg)?)?))) || (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "attkv2")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && !(truthy(&(m_rx(glr(213), 1, &rd(&v_one)?)?))) && truthy(&(m_rx(glr(119), 0, &slice(chk(&v_one)?, &P::Int(len(&(m_group1(chk(&v_bm)?, Some(&P::Int(0)))?))?), &P::None)?)?)) && contains(&(k(268)), &(m_get_s(&({ let b2861x0 = f__next_content(cget(&c_seq)?, rd(&v_i)?)?; if !truthy(&b2861x0) { dict_from(vec![])? } else { b2861x0 } }), "t", None)?))? && truthy(&({ let mut __r = false;
'l2862: {
{ let mut it2863 = mkiter(&cget(&c_cands)?)?; while let Some(x2864) = it2863.next() {
v_c__c501 = x2864;
if eq(&(m_get_s(&(getitem_s(chk(&v_c__c501)?, "hinfo")?), "src", None)?), &(k(277)))? { __r = true; break 'l2862; }
} }
}
P::Bool(__r) })))) && truthy(&(f__bhead_style_ok(rd(&v_b)?, cget(&c_seq)?, rd(&v_i)?, cget(&c_branks)?)?))) {
v_nxt = { let mut __r: Option<P> = None;
'l2865: {
{ let mut it2866 = mkiter(&slice(&(cget(&c_seq)?), &add(chk(&v_i)?, &(P::Int(1)))?, &P::None)?)?; while let Some(x2867) = it2866.next() {
v_x__c502 = x2867;
if !((eq(&(getitem_s(chk(&v_x__c502)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x__c502)?, "text", Some(k(1)))?), 3)?))))) {
{ __r = Some(rd(&v_x__c502)?); break 'l2865; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
v_sib = { let b2868x0 = P::Bool(!is_none(chk(&v_nxt)?)); if truthy(&b2868x0) { let b2868x1 = P::Bool(eq(&(getitem_s(chk(&v_nxt)?, "t")?), &(k(6)))?); if truthy(&b2868x1) { let b2868x2 = m_rx(glr(255), 0, &m_get_s(chk(&v_nxt)?, "text", Some(k(1)))?)?; if truthy(&b2868x2) { P::Bool(eq(&(m_group1(&(m_rx(glr(255), 0, &getitem_s(chk(&v_nxt)?, "text")?)?), Some(&P::Int(1)))?), &(m_group1(chk(&v_bm)?, Some(&P::Int(1)))?))?) } else { b2868x2 } } else { b2868x1 } } else { b2868x0 } };
if (!is_none(chk(&v_nxt)?) && !(truthy(chk(&v_sib)?)) && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "sumbox")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(f__sumbox_run(cget(&c_seq)?, rd(&v_i)?, m_group1(chk(&v_bm)?, Some(&P::Int(1)))?, cget(&c_cands)?)?))) {
let _ = k(295);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(60))?;
v_nxt = P::None;
}
if (!is_none(chk(&v_nxt)?) && !(truthy(chk(&v_sib)?))) {
let a2871 = tup(vec![{ let b2869x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b2869x0) { dict_from(vec![])? } else { b2869x0 } }, if eq(&(getitem_s(chk(&v_nxt)?, "t")?), &(k(6)))? { { let b2870x0 = m_get_s(chk(&v_nxt)?, "style", None)?; if !truthy(&b2870x0) { dict_from(vec![])? } else { b2870x0 } } } else { dict_from(vec![])? }]);
let u2872 = unpack(&a2871.clone(), 2)?;
v_a_st = u2872[0].clone();
v_n_st = u2872[1].clone();
v_plain = { let b2873x0 = P::Bool(eq(&(getitem_s(chk(&v_nxt)?, "t")?), &(k(6)))?); if truthy(&b2873x0) { let b2873x1 = P::Bool(le(&(m_get_s(chk(&v_a_st)?, "size", Some(P::Int(0)))?), &(m_get_s(chk(&v_n_st)?, "size", Some(P::Int(0)))?))?); if truthy(&b2873x1) { let b2873x2 = P::Bool(eq(&(P::Bool(truthy(&(m_get_s(chk(&v_a_st)?, "bold", None)?)))), &(P::Bool(truthy(&(m_get_s(chk(&v_n_st)?, "bold", None)?)))))?); if truthy(&b2873x2) { P::Bool(eq(&(m_get_s(chk(&v_a_st)?, "font", None)?), &(m_get_s(chk(&v_n_st)?, "font", None)?))?) } else { b2873x2 } } else { b2873x1 } } else { b2873x0 } };
let a2874 = dict_from(vec![(k(174), k(173)), (k(175), P::None), (k(176), rd(&v_plain)?)])?;
{ let __vv = a2874.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
}
} else {
if ((truthy(&(cget(&c_hc_boxtitle)?)) || truthy(&(cget(&c_hc_boxhead)?))) && truthy(&(call(&rd(&v__box_title)?, &[rd(&v_b)?, rd(&v_i)?, rd(&v_one)?, rd(&v_st)?])?))) {
v_rid = call(&rd(&v__box_title)?, &[rd(&v_b)?, rd(&v_i)?, rd(&v_one)?, rd(&v_st)?])?;
let a2875 = rd(&v_one)?;
{ let __vv = a2875.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2876 = dict_from(vec![(k(174), k(20)), (k(175), rd(&v_fam)?)])?;
{ let __vv = a2876.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = rd(&v_rid)?;
let _ = rd(&v_one)?;
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
}
}
}
}
}
}
}
}
}
}
}
}
}
}
}
}
}
}
}
} }
if truthy(chk(&v_numsib)?) {
v_have = { let mut __o: Vec<P> = Vec::new();
'l2877: {
{ let mut it2878 = mkiter(&cget(&c_cands)?)?; while let Some(x2879) = it2878.next() {
v_c__c503 = x2879;
__o.push(id_of(chk(&v_c__c503)?)?);
} }
}
set_from(__o)? };
{ let mut it2880 = mkiter(&rd(&v_numsib)?)?; while let Some(x2881) = it2880.next() {
let u2882 = unpack(&x2881, 3)?;
v_b = u2882[0].clone();
v_lv = u2882[1].clone();
v_one = u2882[2].clone();
if !contains(chk(&v_have)?, &(id_of(chk(&v_b)?)?))? {
let _ = meth(chk(&v_b)?, "pop", &[k(15), P::None], &[])?;
let a2883 = rd(&v_one)?;
{ let __vv = a2883.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2884 = rd(&v_lv)?;
{ let __vv = a2884.clone(); setitem_s(chk(&v_b)?, "outline", __vv)?; }
let a2885 = dict_from(vec![(k(174), k(16)), (k(44), rd(&v_lv)?)])?;
{ let __vv = a2885.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
let _ = k(296);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(60))?;
}
} }
cset(&c_order, { let mut __o: Vec<(P, P)> = Vec::new();
'l2886: {
{ let mut it2887 = mkiter(&cget(&c_seq)?)?; let mut cn2889: i64 = 0; while let Some(x2888) = it2887.next() {
v_n__c504 = P::Int(cn2889);
v_x__c504 = x2888;
cn2889 += 1;
{ let __k = id_of(chk(&v_x__c504)?)?; let __v = rd(&v_n__c504)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? });
let _ = meth(&(cget(&c_cands)?), "sort", &[], &[("key", { let c_order = c_order.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(m_get(&(cget(&c_order)?), &id_of(&v_c)?, Some(P::Int(0)))?)
})) })])?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "numface")?))) && (contains(&(k(297)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? || (contains(&(k(298)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "rtfnumface")?))))) && truthy(&(cget(&c_cands)?))) {
v__nshape = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_t = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_m = P::Unb;
v_m = m_rx(glr(214), 0, &v_t.clone())?;
return Ok(if !(truthy(chk(&v_m)?)) { P::None } else { tup(vec![rx_sub(glr(215), &k(299), &m_group1(chk(&v_m)?, Some(&P::Int(1)))?, None)?, P::Bool(truthy(&(m_group1(chk(&v_m)?, Some(&P::Int(2)))?))), m_group1(chk(&v_m)?, Some(&P::Int(3)))?]) });
Ok(P::None)
})) };
v__nface = { let c_body_sz = c_body_sz.clone(); let c_cfg = c_cfg.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_s_ = P::Unb;
v_s_ = { let b2890x0 = m_get_s(&v_b, "style", None)?; if !truthy(&b2890x0) { dict_from(vec![])? } else { b2890x0 } };
if truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "numfaceul")?))) {
return Ok(tup(vec![P::Bool(truthy(&(m_get_s(chk(&v_s_)?, "bold", None)?))), div(&(b_round(&(mul(&(m_get_s(chk(&v_s_)?, "size", Some(cget(&c_body_sz)?))?), &(P::Int(2)))?), None)?), &(P::Float(f64::from_bits(0x4000000000000000))))?, m_get_s(chk(&v_s_)?, "font", None)?, P::Bool(truthy(&(m_get_s(chk(&v_s_)?, "underline", None)?)))]));
}
return Ok(tup(vec![P::Bool(truthy(&(m_get_s(chk(&v_s_)?, "bold", None)?))), div(&(b_round(&(mul(&(m_get_s(chk(&v_s_)?, "size", Some(cget(&c_body_sz)?))?), &(P::Int(2)))?), None)?), &(P::Float(f64::from_bits(0x4000000000000000))))?, m_get_s(chk(&v_s_)?, "font", None)?]));
Ok(P::None)
})) };
v_grp = dict_from(vec![])?;
{ let mut it2891 = mkiter(&cget(&c_cands)?)?; while let Some(x2892) = it2891.next() {
v_c = x2892;
if (!eq(&(getitem_s(chk(&v_c)?, "t")?), &(k(6)))? || truthy(&(m_get_s(chk(&v_c)?, "in_cell", None)?)) || truthy(&(m_get_s(chk(&v_c)?, "list", None)?))) {
continue;
}
v_one_c = m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(chk(&v_c)?, "text", Some(k(1)))?, None)?), 3)?;
v_sh = call(&rd(&v__nshape)?, &[rd(&v_one_c)?])?;
if truthy(chk(&v_sh)?) {
let _ = m_append(&(meth(chk(&v_grp)?, "setdefault", &[tup(vec![rd(&v_sh)?, call(&rd(&v__nface)?, &[rd(&v_c)?])?]), list(vec![])], &[])?), rd(&v_c)?)?;
}
} }
v_grp = { let mut __o: Vec<(P, P)> = Vec::new();
'l2893: {
{ let en2896 = dict_entries(chk(&v_grp)?)?; for (e2897k, e2897v) in en2896.into_iter() {
v_k__c505 = e2897k;
v_v__c505 = e2897v;
if (ge(&(P::Int(len(chk(&v_v__c505)?)?)), &(P::Int(2)))? && ge(&(P::Int(len(&({ let mut __o: Vec<P> = Vec::new();
'l2898: {
{ let mut it2899 = mkiter(&rd(&v_v__c505)?)?; while let Some(x2900) = it2899.next() {
v_x__c506 = x2900;
__o.push(m_group1(&(m_rx(glr(216), 0, &m_strip(&(rx_sub(glr(57), &k(0), &getitem_s(chk(&v_x__c506)?, "text")?, None)?), 3)?)?), Some(&P::Int(0)))?);
} }
}
set_from(__o)? }))?)), &(P::Int(2)))?) {
{ let __k = rd(&v_k__c505)?; let __v = rd(&v_v__c505)?; __o.push((__k, __v)); }
}
} }
}
dict_from(__o)? };
if truthy(chk(&v_grp)?) {
v_have = { let mut __o: Vec<P> = Vec::new();
'l2901: {
{ let mut it2902 = mkiter(&cget(&c_cands)?)?; while let Some(x2903) = it2902.next() {
v_c__c507 = x2903;
__o.push(id_of(chk(&v_c__c507)?)?);
} }
}
set_from(__o)? };
cset(&c_order, { let mut __o: Vec<(P, P)> = Vec::new();
'l2904: {
{ let mut it2905 = mkiter(&cget(&c_seq)?)?; let mut cn2907: i64 = 0; while let Some(x2906) = it2905.next() {
v_n__c508 = P::Int(cn2907);
v_x__c508 = x2906;
cn2907 += 1;
{ let __k = id_of(chk(&v_x__c508)?)?; let __v = rd(&v_n__c508)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? });
v_add = list(vec![]);
{ let mut it2908 = mkiter(&cget(&c_seq)?)?; let mut cn2910: i64 = 0; while let Some(x2909) = it2908.next() {
v_i = P::Int(cn2910);
v_b = x2909;
cn2910 += 1;
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? || contains(chk(&v_have)?, &(id_of(chk(&v_b)?)?))? || !eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? || truthy(&(m_get_s(chk(&v_b)?, "list", None)?)) || truthy(&(m_get_s(chk(&v_b)?, "in_cell", None)?)) || truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) {
continue;
}
v_one = m_strip(&(rx_sub(glr(57), &k(0), &m_get_s(chk(&v_b)?, "text", Some(k(1)))?, None)?), 3)?;
v_sh = call(&rd(&v__nshape)?, &[rd(&v_one)?])?;
if (!(truthy(chk(&v_sh)?)) || contains(&(m_strip(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), 3)?), &(k(5)))? || gt(&(P::Int(len(chk(&v_one)?)?)), &(P::Int(260)))? || !(truthy(&(m_rx(glr(70), 1, &rd(&v_one)?)?)))) {
continue;
}
v_v = m_get(chk(&v_grp)?, &tup(vec![rd(&v_sh)?, call(&rd(&v__nface)?, &[rd(&v_b)?])?]), None)?;
if (!(truthy(chk(&v_v)?)) || is_none(&(f__next_content(cget(&c_seq)?, rd(&v_i)?)?))) {
continue;
}
v_prev = { let mut __o: Vec<P> = Vec::new();
'l2911: {
{ let mut it2912 = mkiter(&rd(&v_v)?)?; while let Some(x2913) = it2912.next() {
v_c__c509 = x2913;
if lt(&(m_get(&(cget(&c_order)?), &id_of(chk(&v_c__c509)?)?, Some(P::Int(0)))?), chk(&v_i)?)? {
__o.push(rd(&v_c__c509)?);
}
} }
}
list(__o) };
v_src = getitem(&({ let b2914x0 = rd(&v_prev)?; if !truthy(&b2914x0) { rd(&v_v)? } else { b2914x0 } }), &if truthy(chk(&v_prev)?) { P::Int(-1) } else { P::Int(0) })?;
let a2915 = rd(&v_one)?;
{ let __vv = a2915.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2916 = b_dict_copy(&(getitem_s(chk(&v_src)?, "hinfo")?))?;
{ let __vv = a2916.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(chk(&v_add)?, rd(&v_b)?)?;
let _ = k(300);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(60))?;
} }
if truthy(chk(&v_add)?) {
let _ = meth(&(cget(&c_cands)?), "extend", &[rd(&v_add)?], &[])?;
let _ = meth(&(cget(&c_cands)?), "sort", &[], &[("key", { let c_order = c_order.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(m_get(&(cget(&c_order)?), &id_of(&v_c)?, Some(P::Int(0)))?)
})) })])?;
}
}
}
if (truthy(chk(&v_numhead)?) || truthy(chk(&v_inhhead)?)) {
v_have = { let mut __o: Vec<P> = Vec::new();
'l2917: {
{ let mut it2918 = mkiter(&cget(&c_cands)?)?; while let Some(x2919) = it2918.next() {
v_c__c510 = x2919;
__o.push(id_of(chk(&v_c__c510)?)?);
} }
}
set_from(__o)? };
{ let mut it2920 = mkiter(&rd(&v_numhead)?)?; while let Some(x2921) = it2920.next() {
let u2922 = unpack(&x2921, 3)?;
v_b = u2922[0].clone();
v_one = u2922[1].clone();
v_mk = u2922[2].clone();
if !contains(chk(&v_have)?, &(id_of(chk(&v_b)?)?))? {
let _ = meth(chk(&v_b)?, "pop", &[k(15), P::None], &[])?;
let a2923 = if truthy(chk(&v_mk)?) { add(&(add(chk(&v_mk)?, &(k(0)))?), chk(&v_one)?)? } else { rd(&v_one)? };
{ let __vv = a2923.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2924 = dict_from(vec![(k(174), k(173)), (k(175), P::None), (k(176), P::Bool(false)), (k(301), P::Bool(true))])?;
{ let __vv = a2924.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
let _ = k(302);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(60))?;
}
} }
{ let mut it2925 = mkiter(&rd(&v_inhhead)?)?; while let Some(x2926) = it2925.next() {
let u2927 = unpack(&x2926, 3)?;
v_b = u2927[0].clone();
v_lv = u2927[1].clone();
v_one = u2927[2].clone();
let _ = meth(chk(&v_b)?, "pop", &[k(15), P::None], &[])?;
let a2928 = rd(&v_one)?;
{ let __vv = a2928.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a2929 = rd(&v_lv)?;
{ let __vv = a2929.clone(); setitem_s(chk(&v_b)?, "outline", __vv)?; }
let a2930 = dict_from(vec![(k(174), k(16)), (k(44), rd(&v_lv)?), (k(303), P::Bool(true))])?;
{ let __vv = a2930.clone(); setitem_s(chk(&v_b)?, "hinfo", __vv)?; }
if !contains(chk(&v_have)?, &(id_of(chk(&v_b)?)?))? {
let _ = m_append(&(cget(&c_cands)?), rd(&v_b)?)?;
}
let _ = k(304);
let _ = slice(chk(&v_one)?, &P::None, &P::Int(60))?;
} }
cset(&c_order, { let mut __o: Vec<(P, P)> = Vec::new();
'l2931: {
{ let mut it2932 = mkiter(&cget(&c_seq)?)?; let mut cn2934: i64 = 0; while let Some(x2933) = it2932.next() {
v_n__c511 = P::Int(cn2934);
v_x__c511 = x2933;
cn2934 += 1;
{ let __k = id_of(chk(&v_x__c511)?)?; let __v = rd(&v_n__c511)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? });
let _ = meth(&(cget(&c_cands)?), "sort", &[], &[("key", { let c_order = c_order.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(m_get(&(cget(&c_order)?), &id_of(&v_c)?, Some(P::Int(0)))?)
})) })])?;
}
if ((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "sigblock")?))) || truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "addrbold")?)))) && truthy(&(cget(&c_cands)?)) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
cset(&c_cands, f__letter_filter(cget(&c_cands)?, cget(&c_seq)?, cget(&c_cfg)?)?);
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "bpeer")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(cget(&c_cands)?))) {
cset(&c_cands, f__bhead_peers(cget(&c_seq)?, cget(&c_cands)?, cget(&c_cfg)?, cget(&c_branks)?, cget(&c_body_sz)?)?);
}
if ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2935: {
{ let mut it2936 = mkiter(&cget(&c_cands)?)?; while let Some(x2937) = it2936.next() {
v_c__c512 = x2937;
if truthy(&(m_get_s(&(getitem_s(chk(&v_c__c512)?, "hinfo")?), "plain", None)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(5)))? {
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "tlhead")?))) && contains(&(k(29)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v__kid_run = { let c_branks = c_branks.clone(); let c_seq = c_seq.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_m1 = P::Unb;
let mut v_m2 = P::Unb;
let mut v_n = P::Unb;
v_n = if contains(&(cget(&c_seq)?), &v_c)? { f__next_content(cget(&c_seq)?, meth(&(cget(&c_seq)?), "index", &[v_c.clone()], &[])?)? } else { P::None };
if is_none(chk(&v_n)?) {
return Ok(P::Bool(false));
}
if contains(&(k(268)), &(getitem_s(chk(&v_n)?, "t")?))? {
return Ok(P::Bool(true));
}
let a2939 = tup(vec![m_rx(glr(255), 0, &m_get_s(&v_c, "text", Some(k(1)))?)?, m_rx(glr(255), 0, &{ let b2938x0 = m_get_s(chk(&v_n)?, "text", Some(k(1)))?; if !truthy(&b2938x0) { k(1) } else { b2938x0 } })?]);
let u2940 = unpack(&a2939.clone(), 2)?;
v_m1 = u2940[0].clone();
v_m2 = u2940[1].clone();
if (truthy(chk(&v_m1)?) && truthy(chk(&v_m2)?) && !eq(&(m_group1(chk(&v_m1)?, Some(&P::Int(1)))?), &(m_group1(chk(&v_m2)?, Some(&P::Int(1)))?))?) {
return Ok({ let b2941x0 = P::Bool(gt(&(m_get(&({ let b2942x0 = cget(&c_branks)?; if !truthy(&b2942x0) { dict_from(vec![])? } else { b2942x0 } }), &m_group1(chk(&v_m2)?, Some(&P::Int(1)))?, Some(P::Int(0)))?), &(m_get(&({ let b2943x0 = cget(&c_branks)?; if !truthy(&b2943x0) { dict_from(vec![])? } else { b2943x0 } }), &m_group1(chk(&v_m1)?, Some(&P::Int(1)))?, Some(P::Int(0)))?))?); if !truthy(&b2941x0) { P::Bool(gt(&(m_get_s(&({ let b2944x0 = m_get_s(chk(&v_n)?, "pinfo", None)?; if !truthy(&b2944x0) { dict_from(vec![])? } else { b2944x0 } }), "left", Some(P::Int(0)))?), &(m_get_s(&({ let b2945x0 = m_get_s(&v_c, "pinfo", None)?; if !truthy(&b2945x0) { dict_from(vec![])? } else { b2945x0 } }), "left", Some(P::Int(0)))?))?) } else { b2941x0 } });
}
return Ok(P::Bool((truthy(chk(&v_m1)?) && !(truthy(chk(&v_m2)?)) && truthy(&(m_rx(glr(331), 0, &{ let b2946x0 = m_get_s(chk(&v_n)?, "text", Some(k(1)))?; if !truthy(&b2946x0) { k(1) } else { b2946x0 } })?)))));
Ok(P::None)
})) };
cset(&c_cands, { let mut __o: Vec<P> = Vec::new();
'l2947: {
{ let mut it2948 = mkiter(&cget(&c_cands)?)?; while let Some(x2949) = it2948.next() {
v_c__c513 = x2949;
if (!(truthy(&(m_get_s(&(getitem_s(chk(&v_c__c513)?, "hinfo")?), "plain", None)?))) || (truthy(&(call(&rd(&v__kid_run)?, &[rd(&v_c__c513)?])?)) && !(truthy(&(m_rx(glr(332), 1, &slice(&({ let b2954x0 = m_get_s(chk(&v_c__c513)?, "text", None)?; if !truthy(&b2954x0) { k(1) } else { b2954x0 } }), &meth(&({ let b2952x0 = m_rx(glr(255), 0, &{ let b2953x0 = m_get_s(chk(&v_c__c513)?, "text", None)?; if !truthy(&b2953x0) { k(1) } else { b2953x0 } })?; if !truthy(&b2952x0) { m_rx(glr(217), 0, &k(1))? } else { b2952x0 } }), "end", &[], &[])?, &P::None)?)?))))) {
__o.push(rd(&v_c__c513)?);
}
} }
}
list(__o) });
} else {
cset(&c_cands, { let mut __o: Vec<P> = Vec::new();
'l2955: {
{ let mut it2956 = mkiter(&cget(&c_cands)?)?; while let Some(x2957) = it2956.next() {
v_c__c514 = x2957;
if !(truthy(&(m_get_s(&(getitem_s(chk(&v_c__c514)?, "hinfo")?), "plain", None)?))) {
__o.push(rd(&v_c__c514)?);
}
} }
}
list(__o) });
}
}
v__xf = { let c_body_bold = c_body_bold.clone(); let c_body_sz = c_body_sz.clone(); let c_cfg = c_cfg.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_stc = P::Unb;
if !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "explface")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?)) {
return Ok(P::Bool(false));
}
if (!eq(&(getitem_s(&v_c, "t")?), &(k(6)))? || truthy(&(m_get_s(&v_c, "list", None)?)) || !((truthy(&(m_get_s(&v_c, "outline", None)?)) || truthy(&(m_get_s(&v_c, "inh_outline", None)?)) || truthy(&(m_get_s(&v_c, "xf_outline", None)?))))) {
return Ok(P::Bool(false));
}
v_stc = { let b2958x0 = m_get_s(&v_c, "style", None)?; if !truthy(&b2958x0) { dict_from(vec![])? } else { b2958x0 } };
return Ok({ let b2959x0 = { let b2960x0 = P::Bool(truthy(&(m_get_s(chk(&v_stc)?, "bold", None)?))); if truthy(&b2960x0) { P::Bool(!(truthy(&(cget(&c_body_bold)?)))) } else { b2960x0 } }; if !truthy(&b2959x0) { P::Bool(ge(&(m_get_s(chk(&v_stc)?, "size", Some(cget(&c_body_sz)?))?), &(add(&(cget(&c_body_sz)?), &(P::Float(f64::from_bits(0x3fe0000000000000))))?))?) } else { b2959x0 } });
Ok(P::None)
})) };
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "leadsent")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v__lead = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_t = P::Unb;
v_t = m_strip(&(getitem_s(&v_c, "text")?), 3)?;
return Ok({ let b2961x0 = m_startswith(chk(&v_t)?, &k(142), false)?; if truthy(&b2961x0) { let b2961x1 = P::Bool(ge(&(P::Int(len(&(meth(chk(&v_t)?, "split", &[], &[])?))?)), &(P::Int(8)))?); if truthy(&b2961x1) { let b2961x2 = P::Bool(!(truthy(&(m_rx(glr(218), 0, &rd(&v_t)?)?)))); if truthy(&b2961x2) { P::Bool(!((eq(&(meth(chk(&v_t)?, "count", &[k(142)], &[])?), &(P::Int(1)))? && truthy(&(m_rx(glr(219), 0, &rd(&v_t)?)?))))) } else { b2961x2 } } else { b2961x1 } } else { b2961x0 } });
Ok(P::None)
})) };
v__ld = { let mut __o: Vec<P> = Vec::new();
'l2962: {
{ let mut it2963 = mkiter(&cget(&c_cands)?)?; while let Some(x2964) = it2963.next() {
v_c__c515 = x2964;
if (truthy(&(call(&rd(&v__lead)?, &[rd(&v_c__c515)?])?)) && !((truthy(&(call(&rd(&v__xf)?, &[rd(&v_c__c515)?])?)) && (eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(19)))? || truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "explface25")?)))) && eq(&(meth(&(getitem_s(chk(&v_c__c515)?, "text")?), "count", &[k(142)], &[])?), &(P::Int(1)))?))) {
__o.push(rd(&v_c__c515)?);
}
} }
}
list(__o) };
if truthy(chk(&v__ld)?) {
{ let mut it2965 = mkiter(&rd(&v__ld)?)?; while let Some(x2966) = it2965.next() {
v_c = x2966;
let _ = k(305);
let _ = getitem_s(chk(&v_c)?, "text")?;
} }
v__li = { let mut __o: Vec<P> = Vec::new();
'l2967: {
{ let mut it2968 = mkiter(&rd(&v__ld)?)?; while let Some(x2969) = it2968.next() {
v_c__c516 = x2969;
__o.push(id_of(chk(&v_c__c516)?)?);
} }
}
set_from(__o)? };
cset(&c_cands, { let mut __o: Vec<P> = Vec::new();
'l2970: {
{ let mut it2971 = mkiter(&cget(&c_cands)?)?; while let Some(x2972) = it2971.next() {
v_c__c517 = x2972;
if !contains(chk(&v__li)?, &(id_of(chk(&v_c__c517)?)?))? {
__o.push(rd(&v_c__c517)?);
}
} }
}
list(__o) });
}
}
if ((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "pleasep")?))) || truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "brkph")?)))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))?) {
v__pp = { let c_cands = c_cands.clone(); let c_cfg = c_cfg.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_expl = P::Unb;
let mut v_t = P::Unb;
v_t = m_strip(&(getitem_s(&v_c, "text")?), 3)?;
if (!eq(&(getitem_s(&v_c, "t")?), &(k(6)))? || truthy(&(m_get_s(&v_c, "in_cell", None)?)) || truthy(&(m_get_s(&v_c, "_banner", None)?)) || truthy(&(m_get_s(&v_c, "list", None)?))) {
return Ok(P::Bool(false));
}
v_expl = P::Bool(eq(&(m_get_s(&({ let b2973x0 = m_get_s(&v_c, "hinfo", None)?; if !truthy(&b2973x0) { dict_from(vec![])? } else { b2973x0 } }), "src", None)?), &(k(16)))?);
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "pleasep")?))) && truthy(&(m_rx(glr(220), 0, &rd(&v_t)?)?)) && !(truthy(&(m_startswith(chk(&v_t)?, &k(306), false)?)))) {
return Ok({ let b2974x0 = P::Bool(!(truthy(chk(&v_expl)?))); if !truthy(&b2974x0) { m_startswith(chk(&v_t)?, &k(199), false)? } else { b2974x0 } });
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "brkph")?))) && truthy(&(m_startswith(chk(&v_t)?, &k(307), true)?)) && !(truthy(chk(&v_expl)?)) && !is(&v_c, &(getitem(&(cget(&c_cands)?), &P::Int(0))?)) && !(truthy(&(m_rx(glr(221), 1, &rd(&v_t)?)?)))) {
return Ok(P::Bool(true));
}
return Ok(P::Bool(false));
Ok(P::None)
})) };
v__pd = { let mut __o: Vec<P> = Vec::new();
'l2975: {
{ let mut it2976 = mkiter(&cget(&c_cands)?)?; while let Some(x2977) = it2976.next() {
v_c__c518 = x2977;
if (truthy(&(call(&rd(&v__pp)?, &[rd(&v_c__c518)?])?)) && !(truthy(&(call(&rd(&v__xf)?, &[rd(&v_c__c518)?])?)))) {
__o.push(rd(&v_c__c518)?);
}
} }
}
list(__o) };
if truthy(chk(&v__pd)?) {
{ let mut it2978 = mkiter(&rd(&v__pd)?)?; while let Some(x2979) = it2978.next() {
v_c = x2979;
let _ = k(308);
let _ = getitem_s(chk(&v_c)?, "text")?;
} }
v__pi = { let mut __o: Vec<P> = Vec::new();
'l2980: {
{ let mut it2981 = mkiter(&rd(&v__pd)?)?; while let Some(x2982) = it2981.next() {
v_c__c519 = x2982;
__o.push(id_of(chk(&v_c__c519)?)?);
} }
}
set_from(__o)? };
cset(&c_cands, { let mut __o: Vec<P> = Vec::new();
'l2983: {
{ let mut it2984 = mkiter(&cget(&c_cands)?)?; while let Some(x2985) = it2984.next() {
v_c__c520 = x2985;
if !contains(chk(&v__pi)?, &(id_of(chk(&v_c__c520)?)?))? {
__o.push(rd(&v_c__c520)?);
}
} }
}
list(__o) });
}
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "mastlbl")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && ge(&(P::Int(len(&(cget(&c_cands)?))?)), &(P::Int(2)))?) {
v__ix = { let mut __o: Vec<(P, P)> = Vec::new();
'l2986: {
{ let mut it2987 = mkiter(&cget(&c_seq)?)?; let mut cn2989: i64 = 0; while let Some(x2988) = it2987.next() {
v_n__c521 = P::Int(cn2989);
v_x__c521 = x2988;
cn2989 += 1;
{ let __k = id_of(chk(&v_x__c521)?)?; let __v = rd(&v_n__c521)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? };
v__numre = gl(222);
v__keep = list(vec![]);
{ let mut it2990 = mkiter(&cget(&c_cands)?)?; let mut cn2992: i64 = 0; while let Some(x2991) = it2990.next() {
v_k = P::Int(cn2992);
v_c = x2991;
cn2992 += 1;
if (lt(&(add(chk(&v_k)?, &(P::Int(1)))?), &(P::Int(len(&(cget(&c_cands)?))?)))? && eq(&(getitem_s(chk(&v_c)?, "t")?), &(k(6)))? && !(truthy(&(m_get_s(chk(&v_c)?, "in_cell", None)?))) && !(truthy(&(m_get_s(chk(&v_c)?, "_banner", None)?))) && !(truthy(&(m_get_s(&(getitem(&(cget(&c_cands)?), &add(chk(&v_k)?, &(P::Int(1)))?)?), "_banner", None)?))) && !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "mastxs")?))) && gt(chk(&v_k)?, &(P::Int(0)))? && (truthy(&(m_get_s(chk(&v_c)?, "outline", None)?)) || truthy(&(m_get_s(chk(&v_c)?, "inh_outline", None)?)) || truthy(&(m_get_s(chk(&v_c)?, "xf_outline", None)?))))) && contains(&(k(309)), &(getitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "src")?))? && !(truthy(&(m_get_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "fam", None)?))) && le(&(P::Int(len(&(m_strip(&(getitem_s(chk(&v_c)?, "text")?), 3)?))?)), &(P::Int(60)))? && !(truthy(&(m_get_s(chk(&v_c)?, "list", None)?))) && !(truthy(&(m_rx(chk(&v__numre)?, 0, &m_strip(&(getitem_s(chk(&v_c)?, "text")?), 3)?)?))) && lt(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l2993: {
{ let mut it2994 = mkiter(&cget(&c_cands)?)?; while let Some(x2995) = it2994.next() {
v_x__c522 = x2995;
if eq(&(m_strip(&(getitem_s(chk(&v_x__c522)?, "text")?), 3)?), &(m_strip(&(getitem_s(chk(&v_c)?, "text")?), 3)?))? {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(3)))?) {
v_n = getitem(&(cget(&c_cands)?), &add(chk(&v_k)?, &(P::Int(1)))?)?;
let a2996 = tup(vec![m_get(chk(&v__ix)?, &id_of(chk(&v_c)?)?, None)?, m_get(chk(&v__ix)?, &id_of(chk(&v_n)?)?, None)?]);
let u2997 = unpack(&a2996.clone(), 2)?;
v_ia = u2997[0].clone();
v_ib = u2997[1].clone();
v_sa = m_get_s(&({ let b2998x0 = m_get_s(chk(&v_c)?, "style", None)?; if !truthy(&b2998x0) { dict_from(vec![])? } else { b2998x0 } }), "size", Some(cget(&c_body_sz)?))?;
v_sb = m_get_s(&({ let b2999x0 = m_get_s(chk(&v_n)?, "style", None)?; if !truthy(&b2999x0) { dict_from(vec![])? } else { b2999x0 } }), "size", Some(cget(&c_body_sz)?))?;
if (!is_none(chk(&v_ia)?) && !is_none(chk(&v_ib)?) && gt(chk(&v_ib)?, chk(&v_ia)?)? && ge(&(sub(chk(&v_sb)?, chk(&v_sa)?)?), &(P::Float(f64::from_bits(0x4000000000000000))))? && truthy(&({ let mut __r = true;
'l3000: {
{ let mut it3001 = mkiter(&slice(&(cget(&c_seq)?), &add(chk(&v_ia)?, &(P::Int(1)))?, &rd(&v_ib)?)?)?; while let Some(x3002) = it3001.next() {
v_x__c523 = x3002;
if !((eq(&(getitem_s(chk(&v_x__c523)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x__c523)?, "text", Some(k(1)))?), 3)?))))) { __r = false; break 'l3000; }
} }
}
P::Bool(__r) }))) {
let _ = k(310);
let _ = slice(&(m_strip(&(rx_sub(glr(29), &k(0), &getitem_s(chk(&v_c)?, "text")?, None)?), 3)?), &P::None, &P::Int(60))?;
let _ = rd(&v_sa)?;
let _ = rd(&v_sb)?;
continue;
}
}
let _ = m_append(chk(&v__keep)?, rd(&v_c)?)?;
} }
cset(&c_cands, rd(&v__keep)?);
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "mastlbl25")?))) && contains(&(k(76)), &(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?))? && ge(&(P::Int(len(&(cget(&c_cands)?))?)), &(P::Int(2)))?) {
let a3003 = tup(vec![getitem(&(cget(&c_cands)?), &P::Int(0))?, getitem(&(cget(&c_cands)?), &P::Int(1))?]);
let u3004 = unpack(&a3003.clone(), 2)?;
v__c0 = u3004[0].clone();
v__c1 = u3004[1].clone();
let a3005 = tup(vec![m_strip(&(rx_sub(glr(29), &k(0), &getitem_s(chk(&v__c0)?, "text")?, None)?), 3)?, m_strip(&(rx_sub(glr(29), &k(0), &getitem_s(chk(&v__c1)?, "text")?, None)?), 3)?]);
let u3006 = unpack(&a3005.clone(), 2)?;
v__t0 = u3006[0].clone();
v__t1 = u3006[1].clone();
let a3009 = tup(vec![m_get_s(&({ let b3007x0 = m_get_s(chk(&v__c0)?, "style", None)?; if !truthy(&b3007x0) { dict_from(vec![])? } else { b3007x0 } }), "size", Some(cget(&c_body_sz)?))?, m_get_s(&({ let b3008x0 = m_get_s(chk(&v__c1)?, "style", None)?; if !truthy(&b3008x0) { dict_from(vec![])? } else { b3008x0 } }), "size", Some(cget(&c_body_sz)?))?]);
let u3010 = unpack(&a3009.clone(), 2)?;
v__s0 = u3010[0].clone();
v__s1 = u3010[1].clone();
v__i0 = { let mut __r: Option<P> = None;
'l3011: {
{ let mut it3012 = mkiter(&cget(&c_seq)?)?; let mut cn3014: i64 = 0; while let Some(x3013) = it3012.next() {
v_n__c524 = P::Int(cn3014);
v_x__c524 = x3013;
cn3014 += 1;
if is(chk(&v_x__c524)?, chk(&v__c0)?) {
{ __r = Some(rd(&v_n__c524)?); break 'l3011; }
}
} }
}
match __r { Some(x) => x, None => P::Int(99) } };
v__pre = b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l3015: {
{ let mut it3016 = mkiter(&slice(&(cget(&c_seq)?), &P::None, &rd(&v__i0)?)?)?; while let Some(x3017) = it3016.next() {
v_x__c525 = x3017;
if (eq(&(m_get_s(chk(&v_x__c525)?, "t", None)?), &(k(6)))? && truthy(&(m_strip(&({ let b3018x0 = m_get_s(chk(&v_x__c525)?, "text", None)?; if !truthy(&b3018x0) { k(1) } else { b3018x0 } }), 3)?))) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?;
v__ok = { let b3019x0 = P::Bool(le(chk(&v__pre)?, &(P::Int(2)))?); if truthy(&b3019x0) { let b3019x1 = P::Bool(eq(&(getitem_s(chk(&v__c0)?, "t")?), &(k(6)))?); if truthy(&b3019x1) { let b3019x2 = P::Bool(eq(&(getitem_s(chk(&v__c1)?, "t")?), &(k(6)))?); if truthy(&b3019x2) { let b3019x3 = P::Bool(!(truthy(&(m_get_s(chk(&v__c0)?, "in_cell_x", None)?)))); if truthy(&b3019x3) { let b3019x4 = P::Bool(!(truthy(&(m_get_s(chk(&v__c0)?, "list", None)?)))); if truthy(&b3019x4) { let b3019x5 = P::Bool(!(truthy(&(m_get_s(chk(&v__c0)?, "_banner", None)?)))); if truthy(&b3019x5) { let b3019x6 = P::Bool(!(truthy(&(m_get_s(chk(&v__c1)?, "_banner", None)?)))); if truthy(&b3019x6) { let b3019x7 = P::Bool(!(truthy(&(m_get_s(&(getitem_s(chk(&v__c0)?, "hinfo")?), "fam", None)?)))); if truthy(&b3019x7) { let b3019x8 = P::Bool(!(truthy(&(m_get_s(&(getitem_s(chk(&v__c1)?, "hinfo")?), "fam", None)?)))); if truthy(&b3019x8) { P::Bool(eq(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l3020: {
{ let mut it3021 = mkiter(&cget(&c_cands)?)?; while let Some(x3022) = it3021.next() {
v_x__c526 = x3022;
if eq(&(m_strip(&(getitem_s(chk(&v_x__c526)?, "text")?), 3)?), &(m_strip(&(getitem_s(chk(&v__c0)?, "text")?), 3)?))? {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(1)))?) } else { b3019x8 } } else { b3019x7 } } else { b3019x6 } } else { b3019x5 } } else { b3019x4 } } else { b3019x3 } } else { b3019x2 } } else { b3019x1 } } else { b3019x0 } };
if (truthy(chk(&v__ok)?) && truthy(&(m_startswith(chk(&v__t0)?, &k(142), false)?)) && !(truthy(&(m_startswith(chk(&v__t1)?, &k(142), false)?))) && le(&(P::Int(len(chk(&v__t0)?)?)), &(P::Int(40)))? && contains(&(k(309)), &(getitem_s(&(getitem_s(chk(&v__c0)?, "hinfo")?), "src")?))? && contains(&(k(309)), &(getitem_s(&(getitem_s(chk(&v__c1)?, "hinfo")?), "src")?))? && ge(chk(&v__s1)?, &(sub(chk(&v__s0)?, &(P::Float(f64::from_bits(0x3fd3333333333333))))?))? && gt(&(P::Int(len(chk(&v__t1)?)?)), &(P::Int(len(chk(&v__t0)?)?)))?) {
let _ = k(311);
let _ = slice(chk(&v__t0)?, &P::None, &P::Int(60))?;
let _ = k(312);
let _ = slice(chk(&v__t1)?, &P::None, &P::Int(30))?;
cset(&c_cands, slice(&(cget(&c_cands)?), &P::Int(1), &P::None)?);
} else {
if (truthy(chk(&v__ok)?) && truthy(&(m_get_s(chk(&v__c0)?, "hdrtitle", None)?)) && !(truthy(&(m_get_s(chk(&v__c1)?, "hdrtitle", None)?))) && contains(&(k(313)), &(getitem_s(&(getitem_s(chk(&v__c1)?, "hinfo")?), "src")?))? && ge(chk(&v__s1)?, &(sub(chk(&v__s0)?, &(P::Float(f64::from_bits(0x4004000000000000))))?))?) {
let _ = k(311);
let _ = slice(chk(&v__t0)?, &P::None, &P::Int(60))?;
let _ = k(314);
let _ = slice(chk(&v__t1)?, &P::None, &P::Int(30))?;
cset(&c_cands, slice(&(cget(&c_cands)?), &P::Int(1), &P::None)?);
}
}
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "attmark")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) {
v__pos = { let mut __o: Vec<(P, P)> = Vec::new();
'l3023: {
{ let mut it3024 = mkiter(&cget(&c_seq)?)?; let mut cn3026: i64 = 0; while let Some(x3025) = it3024.next() {
v_n__c527 = P::Int(cn3026);
v_x__c527 = x3025;
cn3026 += 1;
{ let __k = id_of(chk(&v_x__c527)?)?; let __v = rd(&v_n__c527)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? };
{ let mut it3027 = mkiter(&cget(&c_cands)?)?; while let Some(x3028) = it3027.next() {
v_c = x3028;
v_n = m_get(chk(&v__pos)?, &id_of(chk(&v_c)?)?, None)?;
if (is_none(chk(&v_n)?) || !contains(&(k(152)), &(getitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "src")?))? || truthy(&(m_get_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "fam", None)?))) {
continue;
}
v_pv = { let mut __r: Option<P> = None;
'l3029: {
{ let mut it3030 = mkiter(&list({ let mut v = items(&(slice(&(cget(&c_seq)?), &P::None, &rd(&v_n)?)?))?; v.reverse(); v }))?; while let Some(x3031) = it3030.next() {
v_x__c528 = x3031;
if !((eq(&(getitem_s(chk(&v_x__c528)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x__c528)?, "text", Some(k(1)))?), 3)?))))) {
{ __r = Some(rd(&v_x__c528)?); break 'l3029; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (!is_none(chk(&v_pv)?) && truthy(&(m_get_s(chk(&v_pv)?, "_attmark", None)?))) {
let a3032 = dict_from(vec![(k(174), k(277)), (k(175), P::None), (k(315), P::Bool(true))])?;
{ let __vv = a3032.clone(); setitem_s(chk(&v_c)?, "hinfo", __vv)?; }
}
} }
}
{ let ra3035 = as_i(&P::Int(1))?; let rb3036 = as_i(&P::Int(len(&(cget(&c_cands)?))?))?; let rc3037 = as_i(&P::Int(1))?; if rc3037 == 0 { return err("range step"); } let mut it3033 = ra3035 - rc3037;
loop { it3033 += rc3037; if (rc3037 > 0 && it3033 >= rb3036) || (rc3037 < 0 && it3033 <= rb3036) { break; }
v_k = P::Int(it3033);
let a3038 = tup(vec![getitem(&(cget(&c_cands)?), &sub(chk(&v_k)?, &(P::Int(1)))?)?, getitem(&(cget(&c_cands)?), &rd(&v_k)?)?]);
let u3039 = unpack(&a3038.clone(), 2)?;
v_a = u3039[0].clone();
v_c = u3039[1].clone();
if (eq(&(getitem_s(&(getitem_s(chk(&v_a)?, "hinfo")?), "src")?), &(k(277)))? && eq(&(getitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "src")?), &(k(69)))? && ge(&(m_get_s(&({ let b3040x0 = m_get_s(chk(&v_c)?, "style", None)?; if !truthy(&b3040x0) { dict_from(vec![])? } else { b3040x0 } }), "size", Some(P::Int(0)))?), &(m_get_s(&({ let b3041x0 = m_get_s(chk(&v_a)?, "style", None)?; if !truthy(&b3041x0) { dict_from(vec![])? } else { b3041x0 } }), "size", Some(P::Int(0)))?))? && !(truthy(&(m_get_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "fam", None)?)))) {
let a3042 = dict_from(vec![(k(174), k(277)), (k(175), P::None), (k(315), P::Bool(true))])?;
{ let __vv = a3042.clone(); setitem_s(chk(&v_c)?, "hinfo", __vv)?; }
}
} }
v_mast = P::None;
if (gt(&(P::Int(len(&(cget(&c_cands)?))?)), &(P::Int(1)))? && contains(&(k(152)), &(getitem_s(&(getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "hinfo")?), "src")?))? && le(&(P::Int(len(&(m_strip(&(getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "text")?), 3)?))?)), &(P::Int(20)))? && eq(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l3043: {
{ let mut it3044 = mkiter(&cget(&c_cands)?)?; while let Some(x3045) = it3044.next() {
v_c__c529 = x3045;
if eq(&(getitem_s(chk(&v_c__c529)?, "text")?), &(getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "text")?))? {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(1)))? && contains(&(k(152)), &(getitem_s(&(getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(1))?), "hinfo")?), "src")?))? && !(truthy(&(m_get_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "_formtitle", None)?))) && !(truthy(&(m_get_s(&(getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "hinfo")?), "fam", None)?))) && gt(&(P::Int(len(&(m_strip(&(getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(1))?), "text")?), 3)?))?)), &(add(&(P::Int(len(&(m_strip(&(getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "text")?), 3)?))?)), &(P::Int(8)))?))? && !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "title2p")?))) && !((truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "orgmast")?))) && truthy(&(f_org_line(getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "text")?, getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(1))?), "text")?)?)))) && eq(&(m_get_s(&(cget(&c_cfg)?), "_fmt", None)?), &(k(19)))? && truthy(&(f_t2p_ok(getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "text")?, getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(1))?), "text")?)?)) && is_none(&(m_get_s(&(getitem(&(cget(&c_cands)?), &P::Int(1))?), "outline", None)?)) && is_none(&(m_get_s(&(getitem(&(cget(&c_cands)?), &P::Int(1))?), "inh_outline", None)?)) && truthy(&(m_get_s(&({ let b3046x0 = m_get_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "style", None)?; if !truthy(&b3046x0) { dict_from(vec![])? } else { b3046x0 } }), "size", None)?)) && le(&(b_abs(&(sub(&(m_get_s(&({ let b3047x0 = m_get_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "style", None)?; if !truthy(&b3047x0) { dict_from(vec![])? } else { b3047x0 } }), "size", Some(P::Int(0)))?), &(m_get_s(&({ let b3048x0 = m_get_s(&(getitem(&(cget(&c_cands)?), &P::Int(1))?), "style", None)?; if !truthy(&b3048x0) { dict_from(vec![])? } else { b3048x0 } }), "size", Some(P::Int(0)))?))?))?), &(P::Float(f64::from_bits(0x3fd3333333333333))))? && eq(&(P::Bool(truthy(&(m_get_s(&({ let b3049x0 = m_get_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "style", None)?; if !truthy(&b3049x0) { dict_from(vec![])? } else { b3049x0 } }), "bold", None)?)))), &(P::Bool(truthy(&(m_get_s(&({ let b3050x0 = m_get_s(&(getitem(&(cget(&c_cands)?), &P::Int(1))?), "style", None)?; if !truthy(&b3050x0) { dict_from(vec![])? } else { b3050x0 } }), "bold", None)?)))))? && ge(&(m_get_s(&({ let b3051x0 = m_get_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "style", None)?; if !truthy(&b3051x0) { dict_from(vec![])? } else { b3051x0 } }), "size", Some(P::Int(0)))?), &(mul(&(P::Float(f64::from_bits(0x3ff6666666666666))), &(cget(&c_body_sz)?))?))?))) {
v_mast = getitem(&(cget(&c_cands)?), &P::Int(0))?;
let _ = k(316);
let _ = getitem_s(chk(&v_mast)?, "text")?;
cset(&c_cands, slice(&(cget(&c_cands)?), &P::Int(1), &P::None)?);
let a3054 = tup(vec![m_get_s(&({ let b3052x0 = m_get_s(chk(&v_mast)?, "style", None)?; if !truthy(&b3052x0) { dict_from(vec![])? } else { b3052x0 } }), "size", Some(P::Int(0)))?, m_get_s(&({ let b3053x0 = m_get_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "style", None)?; if !truthy(&b3053x0) { dict_from(vec![])? } else { b3053x0 } }), "size", Some(P::Int(0)))?]);
let u3055 = unpack(&a3054.clone(), 2)?;
v_msz = u3055[0].clone();
v_nsz = u3055[1].clone();
if (lt(chk(&v_msz)?, &(mul(&(P::Float(f64::from_bits(0x3ff6666666666666))), &(cget(&c_body_sz)?))?))? || le(chk(&v_msz)?, &(mul(&(P::Float(f64::from_bits(0x3ff199999999999a))), chk(&v_nsz)?)?))?) {
let _ = meth(chk(&v_mast)?, "pop", &[k(317), P::None], &[])?;
v_mast = P::None;
}
}
if truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "tocrem")?))) {
v__nk = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_t = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
return Ok(meth(&(rx_sub(glr(130), &k(1), &v_t.clone(), None)?), "lower", &[], &[])?);
Ok(P::None)
})) };
v_keys = { let mut __o: Vec<P> = Vec::new();
'l3056: {
{ let mut it3057 = mkiter(&cget(&c_cands)?)?; while let Some(x3058) = it3057.next() {
v_c__c530 = x3058;
__o.push(call(&rd(&v__nk)?, &[getitem_s(chk(&v_c__c530)?, "text")?])?);
} }
}
set_from(__o)? };
v_keep = list(vec![]);
{ let mut it3059 = mkiter(&cget(&c_cands)?)?; while let Some(x3060) = it3059.next() {
v_c = x3060;
v_m = m_rx(glr(223), 0, &m_strip(&(getitem_s(chk(&v_c)?, "text")?), 3)?)?;
v_prev = P::None;
if truthy(chk(&v_m)?) {
v_pi = { let mut __r: Option<P> = None;
'l3061: {
{ let mut it3062 = mkiter(&cget(&c_seq)?)?; let mut cn3064: i64 = 0; while let Some(x3063) = it3062.next() {
v_k__c531 = P::Int(cn3064);
v_x__c531 = x3063;
cn3064 += 1;
if is(chk(&v_x__c531)?, chk(&v_c)?) {
{ __r = Some(rd(&v_k__c531)?); break 'l3061; }
}
} }
}
match __r { Some(x) => x, None => P::Int(0) } };
v_prev = { let mut __r: Option<P> = None;
'l3065: {
{ let mut it3066 = mkiter(&list({ let mut v = items(&(slice(&(cget(&c_seq)?), &P::None, &rd(&v_pi)?)?))?; v.reverse(); v }))?; while let Some(x3067) = it3066.next() {
v_x__c532 = x3067;
if !((eq(&(getitem_s(chk(&v_x__c532)?, "t")?), &(k(6)))? && !(truthy(&(m_strip(&(m_get_s(chk(&v_x__c532)?, "text", Some(k(1)))?), 3)?))))) {
{ __r = Some(rd(&v_x__c532)?); break 'l3065; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
}
v_after_toc = { let b3068x0 = P::Bool(!is_none(chk(&v_prev)?)); if truthy(&b3068x0) { let b3068x1 = P::Bool(eq(&(getitem_s(chk(&v_prev)?, "t")?), &(k(21)))?); if truthy(&b3068x1) { P::Bool(eq(&(m_get_s(chk(&v_prev)?, "kind", None)?), &(k(73)))?) } else { b3068x1 } } else { b3068x0 } };
if (truthy(chk(&v_m)?) && contains(&(k(152)), &(getitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "src")?))? && ge(&(P::Int(len(&(call(&rd(&v__nk)?, &[m_group1(chk(&v_m)?, Some(&P::Int(1)))?])?))?)), &(P::Int(6)))? && (truthy(chk(&v_after_toc)?) || (contains(chk(&v_keys)?, &(call(&rd(&v__nk)?, &[m_group1(chk(&v_m)?, Some(&P::Int(1)))?])?))? && !eq(&(call(&rd(&v__nk)?, &[m_group1(chk(&v_m)?, Some(&P::Int(1)))?])?), &(call(&rd(&v__nk)?, &[getitem_s(chk(&v_c)?, "text")?])?))?))) {
let _ = k(318);
let _ = getitem_s(chk(&v_c)?, "text")?;
continue;
}
let _ = m_append(chk(&v_keep)?, rd(&v_c)?)?;
} }
cset(&c_cands, rd(&v_keep)?);
}
cset(&c_cands, { let mut __o: Vec<P> = Vec::new();
'l3069: {
{ let mut it3070 = mkiter(&cget(&c_cands)?)?; let mut cn3072: i64 = 0; while let Some(x3071) = it3070.next() {
v_k__c533 = P::Int(cn3072);
v_c__c533 = x3071;
cn3072 += 1;
if !((lt(&(add(chk(&v_k__c533)?, &(P::Int(1)))?), &(P::Int(len(&(cget(&c_cands)?))?)))? && eq(&(meth(&(rx_sub(glr(130), &k(1), &getitem_s(chk(&v_c__c533)?, "text")?, None)?), "lower", &[], &[])?), &(meth(&(rx_sub(glr(130), &k(1), &getitem_s(&(getitem(&(cget(&c_cands)?), &add(chk(&v_k__c533)?, &(P::Int(1)))?)?), "text")?, None)?), "lower", &[], &[])?))? && eq(&(getitem_s(&(getitem_s(&(getitem(&(cget(&c_cands)?), &add(chk(&v_k__c533)?, &(P::Int(1)))?)?), "hinfo")?), "src")?), &(k(16)))? && contains(&(k(152)), &(getitem_s(&(getitem_s(chk(&v_c__c533)?, "hinfo")?), "src")?))?)) {
__o.push(rd(&v_c__c533)?);
}
} }
}
list(__o) });
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "tiercollapse")?))) && contains(&(k(319)), &(getitem(glr(265), &P::Int(0))?))?) {
v__tol = if eq(&(getitem(glr(265), &P::Int(0))?), &(k(19)))? { P::Float(f64::from_bits(0x4000000000000000)) } else { P::Float(f64::from_bits(0x3fe0000000000000)) };
cset(&c__ol, { let mut __o: Vec<P> = Vec::new();
'l3073: {
{ let mut it3074 = mkiter(&cget(&c_cands)?)?; while let Some(x3075) = it3074.next() {
v_c__c534 = x3075;
if eq(&(getitem_s(&(getitem_s(chk(&v_c__c534)?, "hinfo")?), "src")?), &(k(16)))? {
__o.push(rd(&v_c__c534)?);
}
} }
}
list(__o) });
v__lv = list(b_sorted(items(&({ let mut __o: Vec<P> = Vec::new();
'l3076: {
{ let mut it3077 = mkiter(&cget(&c__ol)?)?; while let Some(x3078) = it3077.next() {
v_c__c535 = x3078;
__o.push(getitem_s(&(getitem_s(chk(&v_c__c535)?, "hinfo")?), "level")?);
} }
}
set_from(__o)? }))?, None, false)?);
v__fp = { let c__ol = c__ol.clone(); let c_body_sz = c_body_sz.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_l = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_bd = P::Unb;
let mut v_c__c536 = P::Unb;
let mut v_c__c537 = P::Unb;
let mut v_c__c538 = P::Unb;
let mut v_c__c539 = P::Unb;
let mut v_mem = P::Unb;
let mut v_sz = P::Unb;
v_mem = { let mut __o: Vec<P> = Vec::new();
'l3079: {
{ let mut it3080 = mkiter(&cget(&c__ol)?)?; while let Some(x3081) = it3080.next() {
v_c__c536 = x3081;
if eq(&(getitem_s(&(getitem_s(chk(&v_c__c536)?, "hinfo")?), "level")?), &v_l)? {
__o.push(rd(&v_c__c536)?);
}
} }
}
list(__o) };
v_sz = getitem(&(list(b_sorted({ let mut __o: Vec<P> = Vec::new();
'l3082: {
{ let mut it3083 = mkiter(&rd(&v_mem)?)?; while let Some(x3084) = it3083.next() {
v_c__c537 = x3084;
__o.push(m_get_s(&({ let b3085x0 = m_get_s(chk(&v_c__c537)?, "style", None)?; if !truthy(&b3085x0) { dict_from(vec![])? } else { b3085x0 } }), "size", Some(cget(&c_body_sz)?))?);
} }
}
__o }, None, false)?)), &floordiv(&(P::Int(len(chk(&v_mem)?)?)), &(P::Int(2)))?)?;
v_bd = P::Bool(gt(&(mul(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l3086: {
{ let mut it3087 = mkiter(&rd(&v_mem)?)?; while let Some(x3088) = it3087.next() {
v_c__c538 = x3088;
if truthy(&(m_get_s(&({ let b3089x0 = m_get_s(chk(&v_c__c538)?, "style", None)?; if !truthy(&b3089x0) { dict_from(vec![])? } else { b3089x0 } }), "bold", None)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(2)))?), &(P::Int(len(chk(&v_mem)?)?)))?);
return Ok(tup(vec![rd(&v_sz)?, rd(&v_bd)?, { let mut __o: Vec<P> = Vec::new();
'l3090: {
{ let mut it3091 = mkiter(&rd(&v_mem)?)?; while let Some(x3092) = it3091.next() {
v_c__c539 = x3092;
__o.push(f_num_family(getitem_s(chk(&v_c__c539)?, "text")?)?);
} }
}
set_from(__o)? }]));
Ok(P::None)
})) };
v__map = dict_from(vec![])?;
{ let mut it3093 = mkiter(&list(b_zip(vec![items(chk(&v__lv)?)?, items(&(slice(chk(&v__lv)?, &P::Int(1), &P::None)?))?])))?; while let Some(x3094) = it3093.next() {
let u3095 = unpack(&x3094, 2)?;
v_a = u3095[0].clone();
v_b2 = u3095[1].clone();
let a3096 = tup(vec![call(&rd(&v__fp)?, &[rd(&v_a)?])?, call(&rd(&v__fp)?, &[rd(&v_b2)?])?]);
let u3097 = unpack(&a3096.clone(), 2)?;
v_fa = u3097[0].clone();
v_fb = u3097[1].clone();
if (le(&(b_abs(&(sub(&(getitem(chk(&v_fa)?, &P::Int(0))?), &(getitem(chk(&v_fb)?, &P::Int(0))?))?))?), chk(&v__tol)?)? && eq(&(getitem(chk(&v_fa)?, &P::Int(1))?), &(getitem(chk(&v_fb)?, &P::Int(1))?))? && !((truthy(&(sub(&(getitem(chk(&v_fa)?, &P::Int(2))?), &(set_from(vec![P::None])?))?)) && truthy(&(sub(&(getitem(chk(&v_fb)?, &P::Int(2))?), &(set_from(vec![P::None])?))?)) && !eq(&(getitem(chk(&v_fa)?, &P::Int(2))?), &(getitem(chk(&v_fb)?, &P::Int(2))?))?))) {
let a3098 = m_get(chk(&v__map)?, &rd(&v_a)?, Some(rd(&v_a)?))?;
{ let __vv = a3098.clone(); setitem(chk(&v__map)?, &rd(&v_b2)?, __vv)?; }
}
} }
{ let mut it3099 = mkiter(&cget(&c__ol)?)?; while let Some(x3100) = it3099.next() {
v_c = x3100;
if contains(chk(&v__map)?, &(getitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "level")?))? {
let a3101 = getitem(chk(&v__map)?, &getitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "level")?)?;
{ let __vv = a3101.clone(); setitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "level", __vv)?; }
let _ = k(320);
let _ = getitem_s(chk(&v_c)?, "text")?;
}
} }
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "bheadsent")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) {
v__drop = { let mut __o: Vec<P> = Vec::new();
'l3102: {
{ let mut it3103 = mkiter(&cget(&c_cands)?)?; while let Some(x3104) = it3103.next() {
v_c__c540 = x3104;
if (eq(&(getitem_s(&(getitem_s(chk(&v_c__c540)?, "hinfo")?), "src")?), &(k(173)))? && truthy(&(f__sent_lead_bullet({ let b3105x0 = m_get_s(chk(&v_c__c540)?, "text", None)?; if !truthy(&b3105x0) { k(1) } else { b3105x0 } })?))) {
__o.push(rd(&v_c__c540)?);
}
} }
}
list(__o) };
{ let mut it3106 = mkiter(&rd(&v__drop)?)?; while let Some(x3107) = it3106.next() {
v_c = x3107;
let _ = k(321);
let _ = slice(&(getitem_s(chk(&v_c)?, "text")?), &P::None, &P::Int(60))?;
} }
cset(&c_cands, { let mut __o: Vec<P> = Vec::new();
'l3108: {
{ let mut it3109 = mkiter(&cget(&c_cands)?)?; while let Some(x3110) = it3109.next() {
v_c__c541 = x3110;
if !contains(chk(&v__drop)?, chk(&v_c__c541)?)? {
__o.push(rd(&v_c__c541)?);
}
} }
}
list(__o) });
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "hwclose")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(119)))?) {
v__drop = { let mut __o: Vec<P> = Vec::new();
'l3111: {
{ let mut it3112 = mkiter(&cget(&c_cands)?)?; while let Some(x3113) = it3112.next() {
v_c__c542 = x3113;
if (!eq(&(getitem_s(&(getitem_s(chk(&v_c__c542)?, "hinfo")?), "src")?), &(k(16)))? && truthy(&(f__hw_closing({ let b3114x0 = m_get_s(chk(&v_c__c542)?, "text", None)?; if !truthy(&b3114x0) { k(1) } else { b3114x0 } })?))) {
__o.push(rd(&v_c__c542)?);
}
} }
}
list(__o) };
{ let mut it3115 = mkiter(&rd(&v__drop)?)?; while let Some(x3116) = it3115.next() {
v_c = x3116;
let _ = k(322);
let _ = slice(&(getitem_s(chk(&v_c)?, "text")?), &P::None, &P::Int(60))?;
} }
cset(&c_cands, { let mut __o: Vec<P> = Vec::new();
'l3117: {
{ let mut it3118 = mkiter(&cget(&c_cands)?)?; while let Some(x3119) = it3118.next() {
v_c__c543 = x3119;
if !contains(chk(&v__drop)?, chk(&v_c__c543)?)? {
__o.push(rd(&v_c__c543)?);
}
} }
}
list(__o) });
}
let _ = f__assign_levels(cget(&c_cands)?, cget(&c_body_sz)?)?;
if (ge(&(P::Int(len(&(cget(&c_cands)?))?)), &(P::Int(3)))? && eq(&(P::Int(len(&({ let mut __o: Vec<P> = Vec::new();
'l3120: {
{ let mut it3121 = mkiter(&cget(&c_cands)?)?; while let Some(x3122) = it3121.next() {
v_c__c544 = x3122;
if !eq(&(getitem_s(&(getitem_s(chk(&v_c__c544)?, "hinfo")?), "src")?), &(k(20)))? {
__o.push(getitem_s(&(getitem_s(chk(&v_c__c544)?, "hinfo")?), "level")?);
}
} }
}
set_from(__o)? }))?)), &(P::Int(1)))? && truthy(&({ let mut __r = true;
'l3123: {
{ let mut it3124 = mkiter(&cget(&c_cands)?)?; while let Some(x3125) = it3124.next() {
v_c__c545 = x3125;
if !(!eq(&(getitem_s(&(getitem_s(chk(&v_c__c545)?, "hinfo")?), "src")?), &(k(16)))?) { __r = false; break 'l3123; }
} }
}
P::Bool(__r) }))) {
v_lead = P::Int(0);
{ let mut it3126 = mkiter(&cget(&c_seq)?)?; while let Some(x3127) = it3126.next() {
v_x = x3127;
if is(chk(&v_x)?, &(getitem(&(cget(&c_cands)?), &P::Int(0))?)) {
break;
}
if (eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? && eq(&(m_get_s(chk(&v_x)?, "role", Some(k(23)))?), &(k(23)))? && truthy(&(m_strip(&(m_get_s(chk(&v_x)?, "text", Some(k(1)))?), 3)?))) {
v_lead = iadd(&rd(&v_lead)?, &P::Int(1))?;
}
} }
if le(chk(&v_lead)?, &(P::Int(1)))? {
{ let mut it3128 = mkiter(&slice(&(cget(&c_cands)?), &P::Int(1), &P::None)?)?; while let Some(x3129) = it3128.next() {
v_c = x3129;
{ let o3130 = getitem_s(chk(&v_c)?, "hinfo")?; let k3131 = k(44); let __cur = getitem(&o3130, &k3131)?; let __n = iadd(&__cur, &P::Int(1))?; setitem(&o3130, &k3131, __n)?; }
} }
let _ = k(323);
let _ = getitem_s(&(getitem(&(cget(&c_cands)?), &P::Int(0))?), "text")?;
}
}
v_l1 = { let mut __o: Vec<P> = Vec::new();
'l3132: {
{ let mut it3133 = mkiter(&cget(&c_cands)?)?; while let Some(x3134) = it3133.next() {
v_c__c546 = x3134;
if eq(&(m_get_s(chk(&v_c__c546)?, "leadline", None)?), &(P::Int(1)))? {
__o.push(rd(&v_c__c546)?);
}
} }
}
list(__o) };
if (truthy(chk(&v_l1)?) && is_none(chk(&v_mast)?)) {
v_l2 = { let mut __o: Vec<P> = Vec::new();
'l3135: {
{ let mut it3136 = mkiter(&cget(&c_cands)?)?; while let Some(x3137) = it3136.next() {
v_c__c547 = x3137;
if eq(&(m_get_s(chk(&v_c__c547)?, "leadline", None)?), &(P::Int(2)))? {
__o.push(rd(&v_c__c547)?);
}
} }
}
list(__o) };
v_floor = if truthy(chk(&v_l2)?) { P::Int(3) } else { P::Int(2) };
{ let mut it3138 = mkiter(&cget(&c_cands)?)?; while let Some(x3139) = it3138.next() {
v_c = x3139;
if is(chk(&v_c)?, &(getitem(chk(&v_l1)?, &P::Int(0))?)) {
let a3140 = P::Int(1);
{ let __vv = a3140.clone(); setitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "level", __vv)?; }
} else {
if (truthy(chk(&v_l2)?) && is(chk(&v_c)?, &(getitem(chk(&v_l2)?, &P::Int(0))?))) {
let a3141 = P::Int(2);
{ let __vv = a3141.clone(); setitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "level", __vv)?; }
} else {
if !eq(&(getitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "src")?), &(k(16)))? {
let a3142 = b_minmax(vec![getitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "level")?, rd(&v_floor)?], None, None, true)?;
{ let __vv = a3142.clone(); setitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "level", __vv)?; }
}
}
}
} }
}
if !is_none(chk(&v_mast)?) {
let a3143 = P::Int(1);
{ let __vv = a3143.clone(); setitem_s(&(getitem_s(chk(&v_mast)?, "hinfo")?), "level", __vv)?; }
cset(&c_cands, add(&(list(vec![rd(&v_mast)?])), &(cget(&c_cands)?))?);
}
{ let mut it3144 = mkiter(&cget(&c_cands)?)?; while let Some(x3145) = it3144.next() {
v_b = x3145;
let a3146 = k(161);
{ let __vv = a3146.clone(); setitem_s(chk(&v_b)?, "role", __vv)?; }
let a3147 = getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level")?;
{ let __vv = a3147.clone(); setitem_s(chk(&v_b)?, "level", __vv)?; }
let _ = meth(chk(&v_b)?, "pop", &[k(15), P::None], &[])?;
let _ = getitem(&(dict_from(vec![(k(16), k(324)), (k(69), k(325)), (k(169), k(326)), (k(277), k(327)), (k(173), k(328)), (k(290), k(329)), (k(20), k(244))])?), &getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "src")?)?;
let _ = getitem_s(chk(&v_b)?, "text")?;
let _ = getitem_s(chk(&v_b)?, "level")?;
let _ = m_get_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "fam", None)?;
let _ = m_get_s(&({ let b3148x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b3148x0) { dict_from(vec![])? } else { b3148x0 } }), "size", None)?;
let _ = m_get_s(&({ let b3149x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b3149x0) { dict_from(vec![])? } else { b3149x0 } }), "bold", None)?;
} }
v_cleanup = extern_fn("headtree", "cleanup");
let _ = call(&rd(&v_cleanup)?, &[v_blocks.clone(), cget(&c_cfg)?])?;
if (eq(&(getitem(glr(265), &P::Int(0))?), &(k(118)))? && truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "rtfauth")?)))) {
v__flat = extern_fn("headtree", "_flat");
v_last = P::None;
{ let mut it3150 = mkiter(&call(&rd(&v__flat)?, &[v_blocks.clone()])?)?; while let Some(x3151) = it3150.next() {
v_b = x3151;
if (!eq(&(m_get_s(chk(&v_b)?, "role", None)?), &(k(161)))? || !(truthy(&(m_get_s(chk(&v_b)?, "level", None)?)))) {
continue;
}
if truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)) {
if !eq(&(getitem_s(chk(&v_b)?, "level")?), &(b_minmax(vec![P::Int(6), getitem_s(chk(&v_b)?, "outline")?], None, None, false)?))? {
let _ = k(330);
let _ = slice(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &P::None, &P::Int(60))?;
let _ = getitem_s(chk(&v_b)?, "level")?;
let _ = b_minmax(vec![P::Int(6), getitem_s(chk(&v_b)?, "outline")?], None, None, false)?;
}
let a3152 = b_minmax(vec![P::Int(6), getitem_s(chk(&v_b)?, "outline")?], None, None, false)?;
{ let __vv = a3152.clone(); setitem_s(chk(&v_b)?, "level", __vv)?; }
v_last = getitem_s(chk(&v_b)?, "level")?;
} else {
if !is_none(chk(&v_last)?) {
let a3153 = b_minmax(vec![P::Int(6), add(chk(&v_last)?, &(P::Int(1)))?], None, None, false)?;
{ let __vv = a3153.clone(); setitem_s(chk(&v_b)?, "level", __vv)?; }
}
}
} }
}
{ let mut it3154 = mkiter(&cget(&c_cands)?)?; while let Some(x3155) = it3154.next() {
v_b = x3155;
if truthy(&(meth(chk(&v_b)?, "pop", &[k(331), P::Bool(false)], &[])?)) {
let a3156 = k(23);
{ let __vv = a3156.clone(); setitem_s(chk(&v_b)?, "role", __vv)?; }
let _ = meth(chk(&v_b)?, "pop", &[k(44), P::None], &[])?;
let _ = k(332);
let _ = getitem_s(chk(&v_b)?, "text")?;
}
} }
let _ = f__lists(v_blocks.clone())?;
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "ladderdepth")?))) && contains(&(k(333)), &(getitem(glr(265), &P::Int(0))?))?) {
v_ladder_depth = extern_fn("ladder", "ladder_depth");
let _ = callkw(&rd(&v_ladder_depth)?, &[v_blocks.clone(), py_fire()], &[("flat", P::Bool(hconv(&(cget(&c_cfg)?), "ladderflat")?)), ("orph", P::Bool(false))])?;
}
if (truthy(&(P::Bool(hconv(&(cget(&c_cfg)?), "circsent")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) {
let _ = f__circsent_depth(v_blocks.clone(), py_fire())?;
if truthy(&(P::Bool(hconv(&(P::None), "r151Akid")?))) {
let _ = f__r151_kid(v_blocks.clone(), py_fire())?;
}
}
let _ = f__lone_arrows(v_blocks.clone())?;
let _ = f__captions(v_blocks.clone())?;
return Ok(v_blocks.clone());
Ok(P::None)
}

pub fn f__same_circ_series(mut v_a: P, mut v_b: P) -> R<P> {
let mut v__circ_fam = P::Unb;
v__circ_fam = extern_fn("headtree", "_circ_fam");
return Ok({ let b3157x0 = P::Bool(!is_none(&(m_rx(glr(343), 0, &v_a.clone())?))); if truthy(&b3157x0) { let b3157x1 = P::Bool(!is_none(&(m_rx(glr(343), 0, &v_b.clone())?))); if truthy(&b3157x1) { P::Bool(eq(&(call(&rd(&v__circ_fam)?, &[v_a.clone()])?), &(call(&rd(&v__circ_fam)?, &[v_b.clone()])?))?) } else { b3157x1 } } else { b3157x0 } });
Ok(P::None)
}

pub fn f__circsent_depth(mut v_blocks: P, mut v_fire: P) -> R<P> {
let mut v__t0 = P::Unb;
let mut v_b = P::Unb;
let mut v_c0 = P::Unb;
let mut v_d = P::Unb;
let mut v_delta = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c548 = P::Unb;
let mut v_ks = P::Unb;
let mut v_old = P::Unb;
let mut v_pv = P::Unb;
let mut v_runs = P::Unb;
let mut v_x = P::Unb;
let mut v_x__c549 = P::Unb;
let mut v_xl = P::Unb;
let mut v_xt = P::Unb;
{ let mut it3158 = mkiter(&v_blocks.clone())?; while let Some(x3159) = it3158.next() {
v_b = x3159;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let _ = f__circsent_depth(m_get_s(chk(&v_b)?, "kids", Some(list(vec![])))?, v_fire.clone())?;
}
} }
v_runs = dict_from(vec![])?;
if truthy(&(P::Bool(hconv(&(P::None), "circsent2")?))) {
{ let mut it3160 = mkiter(&v_blocks.clone())?; let mut cn3162: i64 = 0; while let Some(x3161) = it3160.next() {
v_k = P::Int(cn3162);
v_b = x3161;
cn3162 += 1;
if !((eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && !is_none(&(m_get_s(chk(&v_b)?, "list", None)?)) && truthy(&(m_get_s(chk(&v_b)?, "_csrun", None)?)))) {
continue;
}
v_c0 = P::None;
{ let mut it3163 = mkiter(&slice(&v_blocks, &add(chk(&v_k)?, &(P::Int(1)))?, &P::None)?)?; while let Some(x3164) = it3163.next() {
v_x = x3164;
if !eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? {
break;
}
if (!(truthy(&(m_strip(&({ let b3165x0 = m_get_s(chk(&v_x)?, "text", None)?; if !truthy(&b3165x0) { k(1) } else { b3165x0 } }), 3)?))) && is_none(&(m_get_s(chk(&v_x)?, "list", None)?))) {
continue;
}
if (is_none(&(m_get_s(chk(&v_x)?, "list", None)?)) || truthy(&(m_get_s(chk(&v_x)?, "_csrun", None)?)) || eq(&(m_get_s(chk(&v_x)?, "role", None)?), &(k(161)))?) {
break;
}
v_c0 = m_get_s(&(getitem_s(chk(&v_x)?, "list")?), "level", Some(P::Int(0)))?;
break;
} }
v_d = m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "level", Some(P::Int(0)))?;
if (eq(chk(&v_c0)?, &(P::Int(0)))? && gt(chk(&v_d)?, &(P::Int(0)))? && truthy(&(P::Bool(hconv(&(P::None), "r156Adep")?)))) {
let a3166 = P::Int(0);
{ let __vv = a3166.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "list")?), "level", __vv)?; }
{ let mut it3167 = mkiter(&slice(&v_blocks, &add(chk(&v_k)?, &(P::Int(1)))?, &P::None)?)?; while let Some(x3168) = it3167.next() {
v_x = x3168;
if !eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? {
break;
}
if (!(truthy(&(m_strip(&({ let b3169x0 = m_get_s(chk(&v_x)?, "text", None)?; if !truthy(&b3169x0) { k(1) } else { b3169x0 } }), 3)?))) && is_none(&(m_get_s(chk(&v_x)?, "list", None)?))) {
continue;
}
if (is_none(&(m_get_s(chk(&v_x)?, "list", None)?)) || truthy(&(m_get_s(chk(&v_x)?, "_csrun", None)?)) || eq(&(m_get_s(chk(&v_x)?, "role", None)?), &(k(161)))?) {
break;
}
let a3170 = b_minmax(vec![P::Int(5), add(&(m_get_s(&(getitem_s(chk(&v_x)?, "list")?), "level", Some(P::Int(0)))?), &(P::Int(1)))?], None, None, false)?;
{ let __vv = a3170.clone(); setitem_s(&(getitem_s(chk(&v_x)?, "list")?), "level", __vv)?; }
} }
let _ = k(334);
let _ = slice(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = rd(&v_d)?;
let _ = P::Int(0);
} else {
if (!is_none(chk(&v_c0)?) && { let c3171 = P::Int(1); let c3172 = rd(&v_c0)?; if le(&c3171, &c3172)? { let c3173 = rd(&v_d)?; le(&c3172, &c3173)? } else { false } }) {
let a3174 = sub(chk(&v_c0)?, &(P::Int(1)))?;
{ let __vv = a3174.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "list")?), "level", __vv)?; }
let _ = k(335);
let _ = slice(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = rd(&v_d)?;
let _ = sub(chk(&v_c0)?, &(P::Int(1)))?;
} else {
if (!is_none(chk(&v_c0)?) && gt(chk(&v_c0)?, &(add(chk(&v_d)?, &(P::Int(1)))?))?) {
{ let mut it3175 = mkiter(&slice(&v_blocks, &add(chk(&v_k)?, &(P::Int(1)))?, &P::None)?)?; while let Some(x3176) = it3175.next() {
v_x = x3176;
if !eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? {
break;
}
if (!(truthy(&(m_strip(&({ let b3177x0 = m_get_s(chk(&v_x)?, "text", None)?; if !truthy(&b3177x0) { k(1) } else { b3177x0 } }), 3)?))) && is_none(&(m_get_s(chk(&v_x)?, "list", None)?))) {
continue;
}
if (is_none(&(m_get_s(chk(&v_x)?, "list", None)?)) || truthy(&(m_get_s(chk(&v_x)?, "_csrun", None)?)) || eq(&(m_get_s(chk(&v_x)?, "role", None)?), &(k(161)))?) {
break;
}
if lt(&(m_get_s(&(getitem_s(chk(&v_x)?, "list")?), "level", Some(P::Int(0)))?), chk(&v_c0)?)? {
break;
}
let a3178 = sub(&(getitem_s(&(getitem_s(chk(&v_x)?, "list")?), "level")?), &(sub(&(sub(chk(&v_c0)?, chk(&v_d)?)?), &(P::Int(1)))?))?;
{ let __vv = a3178.clone(); setitem_s(&(getitem_s(chk(&v_x)?, "list")?), "level", __vv)?; }
} }
let _ = k(335);
let _ = slice(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = rd(&v_c0)?;
let _ = add(chk(&v_d)?, &(P::Int(1)))?;
}
}
}
} }
}
{ let mut it3179 = mkiter(&v_blocks.clone())?; let mut cn3181: i64 = 0; while let Some(x3180) = it3179.next() {
v_k = P::Int(cn3181);
v_b = x3180;
cn3181 += 1;
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && !is_none(&(m_get_s(chk(&v_b)?, "list", None)?)) && truthy(&(m_get_s(chk(&v_b)?, "_csrun", None)?))) {
let _ = m_append(&(meth(chk(&v_runs)?, "setdefault", &[getitem_s(chk(&v_b)?, "_csrun")?, list(vec![])], &[])?), rd(&v_k)?)?;
}
} }
{ let mut it3182 = mkiter(&meth(chk(&v_runs)?, "values", &[], &[])?)?; while let Some(x3183) = it3182.next() {
v_ks = x3183;
v_d = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l3184: {
{ let mut it3185 = mkiter(&rd(&v_ks)?)?; while let Some(x3186) = it3185.next() {
v_k__c548 = x3186;
__o.push(m_get_s(&(getitem_s(&(getitem(&v_blocks, &rd(&v_k__c548)?)?), "list")?), "level", Some(P::Int(0)))?);
} }
}
__o }, None, None, false)?;
if truthy(&(P::Bool(hconv(&(P::None), "r156Adep")?))) {
v__t0 = { let b3187x0 = m_get_s(&(getitem(&v_blocks, &getitem(chk(&v_ks)?, &P::Int(0))?)?), "text", None)?; if !truthy(&b3187x0) { k(1) } else { b3187x0 } };
{ let mut it3188 = mkiter(&list({ let mut v = items(&(slice(&v_blocks, &P::None, &getitem(chk(&v_ks)?, &P::Int(0))?)?))?; v.reverse(); v }))?; while let Some(x3189) = it3188.next() {
v_x = x3189;
if !eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? {
continue;
}
v_xt = { let b3190x0 = m_get_s(chk(&v_x)?, "text", None)?; if !truthy(&b3190x0) { k(1) } else { b3190x0 } };
if (truthy(&(slice(chk(&v__t0)?, &P::None, &P::Int(1))?)) && truthy(&(slice(chk(&v_xt)?, &P::None, &P::Int(1))?)) && truthy(&(f__same_circ_series(rd(&v__t0)?, rd(&v_xt)?)?))) {
if eq(&(m_get_s(chk(&v_x)?, "role", None)?), &(k(161)))? {
v_d = P::Int(0);
}
break;
}
if (eq(&(m_get_s(chk(&v_x)?, "role", None)?), &(k(161)))? && !(truthy(&(m_rx(glr(343), 0, &rd(&v_xt)?)?))) && !(truthy(&(m_rx(glr(225), 0, &rd(&v_xt)?)?)))) {
break;
}
} }
}
if truthy(&(P::Bool(hconv(&(P::None), "circsent2")?))) {
v_pv = { let mut __r: Option<P> = None;
'l3191: {
{ let mut it3192 = mkiter(&list({ let mut v = items(&(slice(&v_blocks, &P::None, &getitem(chk(&v_ks)?, &P::Int(0))?)?))?; v.reverse(); v }))?; while let Some(x3193) = it3192.next() {
v_x__c549 = x3193;
if (!eq(&(getitem_s(chk(&v_x__c549)?, "t")?), &(k(6)))? || truthy(&(m_strip(&({ let b3194x0 = m_get_s(chk(&v_x__c549)?, "text", None)?; if !truthy(&b3194x0) { k(1) } else { b3194x0 } }), 3)?)) || !is_none(&(m_get_s(chk(&v_x__c549)?, "list", None)?))) {
{ __r = Some(rd(&v_x__c549)?); break 'l3191; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (!is_none(chk(&v_pv)?) && eq(&(getitem_s(chk(&v_pv)?, "t")?), &(k(6)))? && eq(&(m_get_s(chk(&v_pv)?, "role", None)?), &(k(161)))?) {
v_d = P::Int(0);
}
}
{ let mut it3195 = mkiter(&rd(&v_ks)?)?; while let Some(x3196) = it3195.next() {
v_k = x3196;
v_old = m_get_s(&(getitem_s(&(getitem(&v_blocks, &rd(&v_k)?)?), "list")?), "level", Some(P::Int(0)))?;
if eq(chk(&v_old)?, chk(&v_d)?)? {
continue;
}
v_delta = sub(chk(&v_d)?, chk(&v_old)?)?;
let a3197 = rd(&v_d)?;
{ let __vv = a3197.clone(); setitem_s(&(getitem_s(&(getitem(&v_blocks, &rd(&v_k)?)?), "list")?), "level", __vv)?; }
let _ = k(336);
let _ = slice(&(m_get_s(&(getitem(&v_blocks, &rd(&v_k)?)?), "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = rd(&v_old)?;
let _ = rd(&v_d)?;
{ let mut it3198 = mkiter(&slice(&v_blocks, &add(chk(&v_k)?, &(P::Int(1)))?, &P::None)?)?; while let Some(x3199) = it3198.next() {
v_x = x3199;
if (!eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? || truthy(&(m_get_s(chk(&v_x)?, "_csrun", None)?))) {
break;
}
v_xl = m_get_s(chk(&v_x)?, "list", None)?;
if (is_none(chk(&v_xl)?) || le(&(m_get_s(chk(&v_xl)?, "level", Some(P::Int(0)))?), chk(&v_old)?)?) {
if (truthy(&(m_strip(&({ let b3200x0 = m_get_s(chk(&v_x)?, "text", None)?; if !truthy(&b3200x0) { k(1) } else { b3200x0 } }), 3)?)) || !is_none(chk(&v_xl)?)) {
break;
}
continue;
}
let a3201 = b_minmax(vec![add(chk(&v_d)?, &(P::Int(1)))?, b_minmax(vec![P::Int(5), add(&(m_get_s(chk(&v_xl)?, "level", Some(P::Int(0)))?), chk(&v_delta)?)?], None, None, false)?], None, None, true)?;
{ let __vv = a3201.clone(); setitem_s(chk(&v_xl)?, "level", __vv)?; }
} }
} }
} }
Ok(P::None)
}

pub fn f__r151_kid(mut v_blocks: P, mut v_fire: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_d = P::Unb;
let mut v_delta = P::Unb;
let mut v_j = P::Unb;
let mut v_k = P::Unb;
let mut v_lv = P::Unb;
let mut v_m = P::Unb;
let mut v_mk = P::Unb;
let mut v_n = P::Unb;
let mut v_rk = P::Unb;
let mut v_tx = P::Unb;
let mut v_x = P::Unb;
let mut v_xl = P::Unb;
let mut v_y = P::Unb;
let mut v_yl = P::Unb;
{ let mut it3202 = mkiter(&v_blocks.clone())?; while let Some(x3203) = it3202.next() {
v_b = x3203;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let _ = f__r151_kid(m_get_s(chk(&v_b)?, "kids", Some(list(vec![])))?, v_fire.clone())?;
}
} }
v_rk = P::None;
v_n = P::Int(len(&v_blocks)?);
{ let mut it3204 = mkiter(&v_blocks.clone())?; let mut cn3206: i64 = 0; while let Some(x3205) = it3204.next() {
v_k = P::Int(cn3206);
v_b = x3205;
cn3206 += 1;
if !((eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && !is_none(&(m_get_s(chk(&v_b)?, "list", None)?)) && truthy(&(m_get_s(chk(&v_b)?, "_csrun", None)?)))) {
continue;
}
v_d = m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "level", Some(P::Int(0)))?;
v_j = add(chk(&v_k)?, &(P::Int(1)))?;
while lt(chk(&v_j)?, chk(&v_n)?)? {
v_x = getitem(&v_blocks, &rd(&v_j)?)?;
if (!eq(&(getitem_s(chk(&v_x)?, "t")?), &(k(6)))? || eq(&(m_get_s(chk(&v_x)?, "role", None)?), &(k(161)))?) {
break;
}
v_xl = m_get_s(chk(&v_x)?, "list", None)?;
if is_none(chk(&v_xl)?) {
v_tx = m_strip(&({ let b3207x0 = m_get_s(chk(&v_x)?, "text", None)?; if !truthy(&b3207x0) { k(1) } else { b3207x0 } }), 3)?;
if (truthy(chk(&v_tx)?) && !(truthy(&(m_rx(glr(270), 0, &rd(&v_tx)?)?)))) {
break;
}
v_j = iadd(&rd(&v_j)?, &P::Int(1))?;
continue;
}
if truthy(&(m_get_s(chk(&v_x)?, "_csrun", None)?)) {
break;
}
if truthy(&(m_get_s(chk(&v_xl)?, "explicit", None)?)) {
v_j = iadd(&rd(&v_j)?, &P::Int(1))?;
continue;
}
v_lv = m_get_s(chk(&v_xl)?, "level", Some(P::Int(0)))?;
if (lt(chk(&v_lv)?, chk(&v_d)?)? && !(truthy(&(m_get_s(chk(&v_xl)?, "note", None)?)))) {
break;
}
if (eq(chk(&v_lv)?, chk(&v_d)?)? && !(truthy(&(m_get_s(chk(&v_xl)?, "note", None)?)))) {
if is_none(chk(&v_rk)?) {
v_rk = f__doc_bullet_ranks(v_blocks.clone())?;
}
v_mk = f__marker_kind(rd(&v_x)?)?;
if (truthy(&(m_startswith(chk(&v_mk)?, &k(337), true)?)) && eq(&(m_get(chk(&v_rk)?, &slice(chk(&v_mk)?, &P::Int(2), &P::None)?, None)?), &(P::Int(0)))?) {
break;
}
v_delta = sub(&(add(chk(&v_d)?, &(P::Int(1)))?), chk(&v_lv)?)?;
v_m = rd(&v_j)?;
while (lt(chk(&v_m)?, chk(&v_n)?)? && eq(&(getitem_s(&(getitem(&v_blocks, &rd(&v_m)?)?), "t")?), &(k(6)))?) {
v_y = getitem(&v_blocks, &rd(&v_m)?)?;
v_yl = m_get_s(chk(&v_y)?, "list", None)?;
if (gt(chk(&v_m)?, chk(&v_j)?)? && (is_none(chk(&v_yl)?) || le(&(m_get_s(chk(&v_yl)?, "level", Some(P::Int(0)))?), chk(&v_lv)?)? || truthy(&(m_get_s(chk(&v_y)?, "_csrun", None)?)))) {
if (is_none(chk(&v_yl)?) && !(truthy(&(m_strip(&({ let b3208x0 = m_get_s(chk(&v_y)?, "text", None)?; if !truthy(&b3208x0) { k(1) } else { b3208x0 } }), 3)?)))) {
v_m = iadd(&rd(&v_m)?, &P::Int(1))?;
continue;
}
if (is_none(chk(&v_yl)?) && truthy(&(m_rx(glr(270), 0, &m_strip(&({ let b3209x0 = m_get_s(chk(&v_y)?, "text", None)?; if !truthy(&b3209x0) { k(1) } else { b3209x0 } }), 3)?)?))) {
v_m = iadd(&rd(&v_m)?, &P::Int(1))?;
continue;
}
break;
}
if (!is_none(chk(&v_yl)?) && !(truthy(&(m_get_s(chk(&v_yl)?, "explicit", None)?)))) {
let a3210 = b_minmax(vec![P::Int(5), add(&(m_get_s(chk(&v_yl)?, "level", Some(P::Int(0)))?), chk(&v_delta)?)?], None, None, false)?;
{ let __vv = a3210.clone(); setitem_s(chk(&v_yl)?, "level", __vv)?; }
}
v_m = iadd(&rd(&v_m)?, &P::Int(1))?;
}
let _ = k(338);
let _ = slice(&(m_get_s(chk(&v_x)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = rd(&v_lv)?;
let _ = add(chk(&v_lv)?, chk(&v_delta)?)?;
v_j = rd(&v_m)?;
continue;
}
v_j = iadd(&rd(&v_j)?, &P::Int(1))?;
}
} }
Ok(P::None)
}

pub fn f__lone_arrows(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_is_arrow = P::Unb;
let mut v_j = P::Unb;
let mut v_k = P::Unb;
let mut v_nxt = P::Unb;
let mut v_par = P::Unb;
let mut v_prev = P::Unb;
let mut v_x = P::Unb;
let mut v_xl = P::Unb;
v_is_arrow = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_b = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
return Ok({ let b3211x0 = P::Bool(!is_none(&v_b)); if truthy(&b3211x0) { let b3211x1 = P::Bool(eq(&(getitem_s(&v_b, "t")?), &(k(6)))?); if truthy(&b3211x1) { let b3211x2 = P::Bool(contains(glr(344), &(slice(&(m_get_s(&({ let b3212x0 = m_get_s(&v_b, "list", None)?; if !truthy(&b3212x0) { dict_from(vec![])? } else { b3212x0 } }), "marker", Some(k(1)))?), &P::None, &P::Int(1))?))?); if truthy(&b3211x2) { m_get_s(&({ let b3213x0 = m_get_s(&v_b, "list", None)?; if !truthy(&b3213x0) { dict_from(vec![])? } else { b3213x0 } }), "marker", None)? } else { b3211x2 } } else { b3211x1 } } else { b3211x0 } });
Ok(P::None)
})) };
{ let mut it3214 = mkiter(&v_blocks.clone())?; let mut cn3216: i64 = 0; while let Some(x3215) = it3214.next() {
v_k = P::Int(cn3216);
v_b = x3215;
cn3216 += 1;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let _ = f__lone_arrows(m_get_s(chk(&v_b)?, "kids", Some(list(vec![])))?)?;
} else {
if truthy(&(call(&rd(&v_is_arrow)?, &[rd(&v_b)?])?)) {
v_prev = if truthy(chk(&v_k)?) { getitem(&v_blocks, &sub(chk(&v_k)?, &(P::Int(1)))?)? } else { P::None };
v_nxt = if lt(&(add(chk(&v_k)?, &(P::Int(1)))?), &(P::Int(len(&v_blocks)?)))? { getitem(&v_blocks, &add(chk(&v_k)?, &(P::Int(1)))?)? } else { P::None };
if (!((!is_none(chk(&v_prev)?) && eq(&(getitem_s(chk(&v_prev)?, "t")?), &(k(6)))? && truthy(&(m_get_s(chk(&v_prev)?, "list", None)?)))) && !((!is_none(chk(&v_nxt)?) && eq(&(getitem_s(chk(&v_nxt)?, "t")?), &(k(6)))? && truthy(&(m_get_s(chk(&v_nxt)?, "list", None)?))))) {
if (truthy(&(P::Bool(hconv(&(P::None), "arrownest")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) {
let a3217 = tup(vec![sub(chk(&v_k)?, &(P::Int(1)))?, P::None]);
let u3218 = unpack(&a3217.clone(), 2)?;
v_j = u3218[0].clone();
v_par = u3218[1].clone();
while (ge(chk(&v_j)?, &(P::Int(0)))? && le(&(sub(chk(&v_k)?, chk(&v_j)?)?), &(P::Int(4)))? && eq(&(getitem_s(&(getitem(&v_blocks, &rd(&v_j)?)?), "t")?), &(k(6)))?) {
v_x = getitem(&v_blocks, &rd(&v_j)?)?;
v_xl = m_get_s(chk(&v_x)?, "list", None)?;
if ((truthy(chk(&v_xl)?) && truthy(&(m_get_s(chk(&v_xl)?, "note", None)?))) || (!(truthy(chk(&v_xl)?)) && truthy(&(m_rx(glr(226), 0, &m_get_s(chk(&v_x)?, "text", Some(k(1)))?)?)))) {
v_j = sub(&rd(&v_j)?, &P::Int(1))?;
continue;
}
if (truthy(chk(&v_xl)?) && contains(&(k(339)), &({ let b3219x0 = m_get_s(chk(&v_xl)?, "marker", None)?; if !truthy(&b3219x0) { k(1) } else { b3219x0 } }))?) {
v_par = rd(&v_x)?;
}
break;
}
if !is_none(chk(&v_par)?) {
let a3220 = add(&(m_get_s(&(getitem_s(chk(&v_par)?, "list")?), "level", Some(P::Int(0)))?), &(P::Int(1)))?;
{ let __vv = a3220.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "list")?), "level", __vv)?; }
let _ = k(340);
let _ = m_get_s(chk(&v_b)?, "text", Some(k(1)))?;
continue;
}
}
let _ = meth(chk(&v_b)?, "pop", &[k(15), P::None], &[])?;
let _ = k(341);
let _ = m_get_s(chk(&v_b)?, "text", Some(k(1)))?;
}
}
}
} }
Ok(P::None)
}

pub fn f__epub_nothead(mut v_one: P) -> R<P> {
if truthy(&(m_rx(glr(271), 0, &v_one.clone())?)) {
return Ok(P::Bool(true));
}
if truthy(&(m_rx(glr(345), 0, &v_one.clone())?)) {
return Ok(P::Bool(true));
}
if truthy(&(m_rx(glr(346), 1, &v_one.clone())?)) {
return Ok(P::Bool(true));
}
if (ge(&(P::Int(len(&(meth(&v_one, "split", &[], &[])?))?)), &(P::Int(4)))? && truthy(&(m_rx(glr(231), 1, &v_one.clone())?))) {
return Ok(P::Bool(true));
}
if (truthy(&(m_rx(glr(347), 0, &v_one.clone())?)) && le(&(P::Int(len(&(meth(&v_one, "split", &[], &[])?))?)), &(P::Int(12)))? && !(truthy(&(m_rx(glr(232), 1, &v_one.clone())?)))) {
return Ok(P::Bool(true));
}
if truthy(&(m_rx(glr(348), 0, &v_one.clone())?)) {
return Ok(P::Bool(true));
}
return Ok(P::Bool(false));
Ok(P::None)
}

pub fn f__hw_closing(mut v_t: P) -> R<P> {
return Ok(P::Bool(truthy(&(m_rx(glr(349), 1, &m_strip(&v_t, 3)?)?))));
Ok(P::None)
}

pub fn f__demote_masthead(mut v_cands: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_b__c550 = P::Unb;
let mut v_b__c551 = P::Unb;
let mut v_first_top = P::Unb;
let mut v_i = P::Unb;
let mut v_i__c550 = P::Unb;
let mut v_out = P::Unb;
let mut v_texts = P::Unb;
v_first_top = { let mut __r: Option<P> = None;
'l3221: {
{ let mut it3222 = mkiter(&v_cands.clone())?; let mut cn3224: i64 = 0; while let Some(x3223) = it3222.next() {
v_i__c550 = P::Int(cn3224);
v_b__c550 = x3223;
cn3224 += 1;
if eq(&(getitem_s(&(getitem_s(chk(&v_b__c550)?, "hinfo")?), "level")?), &(P::Int(1)))? {
{ __r = Some(rd(&v_i__c550)?); break 'l3221; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if is_none(chk(&v_first_top)?) {
return Ok(v_cands.clone());
}
v_out = list(vec![]);
v_texts = { let mut __o: Vec<P> = Vec::new();
'l3225: {
{ let mut it3226 = mkiter(&v_cands.clone())?; while let Some(x3227) = it3226.next() {
v_b__c551 = x3227;
__o.push(getitem_s(chk(&v_b__c551)?, "text")?);
} }
}
list(__o) };
{ let mut it3228 = mkiter(&v_cands.clone())?; let mut cn3230: i64 = 0; while let Some(x3229) = it3228.next() {
v_i = P::Int(cn3230);
v_b = x3229;
cn3230 += 1;
if (lt(chk(&v_i)?, chk(&v_first_top)?)? && contains(&(k(152)), &(getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "src")?))? && gt(&(getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level")?), &(P::Int(1)))? && eq(&(meth(chk(&v_texts)?, "count", &[getitem_s(chk(&v_b)?, "text")?], &[])?), &(P::Int(1)))? && le(&(P::Int(len(&(getitem_s(chk(&v_b)?, "text")?))?)), &(P::Int(20)))?) {
let _ = k(316);
let _ = getitem_s(chk(&v_b)?, "text")?;
let _ = meth(chk(&v_b)?, "pop", &[k(317), P::None], &[])?;
continue;
}
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f__assign_levels(mut v_cands: P, mut v_body_sz: P) -> R<P> {
let c_body_sz = Rc::new(RefCell::new(v_body_sz.clone()));
let mut v__S = P::Unb;
let mut v____c570 = P::Unb;
let mut v__after = P::Unb;
let mut v__bsz = P::Unb;
let mut v__ci = P::Unb;
let mut v__first = P::Unb;
let mut v__fs = P::Unb;
let mut v__lv0 = P::Unb;
let mut v__of = P::Unb;
let mut v__pre = P::Unb;
let mut v__prev = P::Unb;
let mut v__ul = P::Unb;
let mut v_a_lv = P::Unb;
let mut v_att = P::Unb;
let mut v_b = P::Unb;
let mut v_b2__c572 = P::Unb;
let mut v_b2__c573 = P::Unb;
let mut v_b2__c574 = P::Unb;
let mut v_b2__c575 = P::Unb;
let mut v_b__c552 = P::Unb;
let mut v_b__c553 = P::Unb;
let mut v_b__c554 = P::Unb;
let mut v_b__c555 = P::Unb;
let mut v_b__c556 = P::Unb;
let mut v_b__c557 = P::Unb;
let mut v_b__c558 = P::Unb;
let mut v_b__c567 = P::Unb;
let mut v_b__c568 = P::Unb;
let mut v_b__c569 = P::Unb;
let mut v_b__c571 = P::Unb;
let mut v_b__c576 = P::Unb;
let mut v_body = P::Unb;
let mut v_bul = P::Unb;
let mut v_by_rank = P::Unb;
let mut v_c = P::Unb;
let mut v_c__c561 = P::Unb;
let mut v_c__c562 = P::Unb;
let mut v_c__c563 = P::Unb;
let mut v_c__c564 = P::Unb;
let mut v_c__c565 = P::Unb;
let mut v_c__c566 = P::Unb;
let mut v_deepest = P::Unb;
let mut v_extra = P::Unb;
let mut v_f = P::Unb;
let mut v_f__c570 = P::Unb;
let mut v_fam = P::Unb;
let mut v_fam_order = P::Unb;
let mut v_fams = P::Unb;
let mut v_final = P::Unb;
let mut v_fk = P::Unb;
let mut v_i__c559 = P::Unb;
let mut v_i__c577 = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c559 = P::Unb;
let mut v_keys = P::Unb;
let mut v_last_num = P::Unb;
let mut v_lo = P::Unb;
let mut v_lv = P::Unb;
let mut v_lv_all = P::Unb;
let mut v_lvs = P::Unb;
let mut v_mem = P::Unb;
let mut v_ob__c560 = P::Unb;
let mut v_osz = P::Unb;
let mut v_outl = P::Unb;
let mut v_prev = P::Unb;
let mut v_rank = P::Unb;
let mut v_ren = P::Unb;
let mut v_rest = P::Unb;
let mut v_shift = P::Unb;
let mut v_st = P::Unb;
let mut v_titled = P::Unb;
let mut v_top = P::Unb;
let mut v_top_outline = P::Unb;
let mut v_tops = P::Unb;
let mut v_v__c577 = P::Unb;
if !(truthy(&v_cands)) {
return Ok(P::None);
}
v_outl = { let mut __o: Vec<P> = Vec::new();
'l3231: {
{ let mut it3232 = mkiter(&v_cands.clone())?; while let Some(x3233) = it3232.next() {
v_b__c552 = x3233;
if eq(&(getitem_s(&(getitem_s(chk(&v_b__c552)?, "hinfo")?), "src")?), &(k(16)))? {
__o.push(rd(&v_b__c552)?);
}
} }
}
list(__o) };
v_att = { let mut __o: Vec<P> = Vec::new();
'l3234: {
{ let mut it3235 = mkiter(&v_cands.clone())?; while let Some(x3236) = it3235.next() {
v_b__c553 = x3236;
if eq(&(getitem_s(&(getitem_s(chk(&v_b__c553)?, "hinfo")?), "src")?), &(k(277)))? {
__o.push(rd(&v_b__c553)?);
}
} }
}
list(__o) };
v_bul = { let mut __o: Vec<P> = Vec::new();
'l3237: {
{ let mut it3238 = mkiter(&v_cands.clone())?; while let Some(x3239) = it3238.next() {
v_b__c554 = x3239;
if contains(&(k(342)), &(getitem_s(&(getitem_s(chk(&v_b__c554)?, "hinfo")?), "src")?))? {
__o.push(rd(&v_b__c554)?);
}
} }
}
list(__o) };
v_rest = { let mut __o: Vec<P> = Vec::new();
'l3240: {
{ let mut it3241 = mkiter(&v_cands.clone())?; while let Some(x3242) = it3241.next() {
v_b__c555 = x3242;
if contains(&(k(152)), &(getitem_s(&(getitem_s(chk(&v_b__c555)?, "hinfo")?), "src")?))? {
__o.push(rd(&v_b__c555)?);
}
} }
}
list(__o) };
v_top_outline = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l3243: {
{ let mut it3244 = mkiter(&rd(&v_outl)?)?; while let Some(x3245) = it3244.next() {
v_b__c556 = x3245;
__o.push(getitem_s(&(getitem_s(chk(&v_b__c556)?, "hinfo")?), "level")?);
} }
}
__o }, None, Some(&P::None), false)?;
v__ul = { let b3246x0 = P::Bool(hconv(&(P::None), "ulrank")?); if truthy(&b3246x0) { getitem(glr(262), &P::Int(0))? } else { b3246x0 } };
v__bsz = if truthy(&(P::Bool(hconv(&(P::None), "bandhead")?))) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l3247: {
{ let mut it3248 = mkiter(&rd(&v_rest)?)?; while let Some(x3249) = it3248.next() {
v_b__c557 = x3249;
if truthy(&(m_get_s(chk(&v_b__c557)?, "_banner", None)?)) {
__o.push(m_get_s(&({ let b3250x0 = m_get_s(chk(&v_b__c557)?, "style", None)?; if !truthy(&b3250x0) { dict_from(vec![])? } else { b3250x0 } }), "size", Some(cget(&c_body_sz)?))?);
}
} }
}
__o }, None, Some(&P::None), true)? } else { P::None };
if !is_none(chk(&v__bsz)?) {
{ let mut it3251 = mkiter(&rd(&v_rest)?)?; while let Some(x3252) = it3251.next() {
v_b = x3252;
if (truthy(&(m_get_s(chk(&v_b)?, "_banner", None)?)) && { let c3253 = P::Int(0); let c3254 = sub(chk(&v__bsz)?, &(m_get_s(&({ let b3255x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b3255x0) { dict_from(vec![])? } else { b3255x0 } }), "size", Some(cget(&c_body_sz)?))?))?; if lt(&c3253, &c3254)? { let c3256 = P::Int(2); le(&c3254, &c3256)? } else { false } }) {
let a3258 = { let __d = b_dict_copy(&({ let b3257x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b3257x0) { dict_from(vec![])? } else { b3257x0 } }))?; setitem_s(&__d, "size", rd(&v__bsz)?)?; __d };
{ let __vv = a3258.clone(); setitem_s(chk(&v_b)?, "style", __vv)?; }
}
} }
}
v_keys = list(b_sorted(items(&({ let mut __o: Vec<P> = Vec::new();
'l3259: {
{ let mut it3260 = mkiter(&rd(&v_rest)?)?; while let Some(x3261) = it3260.next() {
v_b__c558 = x3261;
__o.push(tup(vec![div(&(b_round(&(mul(&(m_get_s(&({ let b3262x0 = m_get_s(chk(&v_b__c558)?, "style", None)?; if !truthy(&b3262x0) { dict_from(vec![])? } else { b3262x0 } }), "size", Some(cget(&c_body_sz)?))?), &(P::Int(2)))?), None)?), &(P::Int(2)))?, P::Bool(truthy(&(m_get_s(&({ let b3263x0 = m_get_s(chk(&v_b__c558)?, "style", None)?; if !truthy(&b3263x0) { dict_from(vec![])? } else { b3263x0 } }), "bold", None)?))), { let b3264x0 = rd(&v__ul)?; if truthy(&b3264x0) { P::Bool(truthy(&(m_get_s(&({ let b3265x0 = m_get_s(chk(&v_b__c558)?, "style", None)?; if !truthy(&b3265x0) { dict_from(vec![])? } else { b3265x0 } }), "underline", None)?))) } else { b3264x0 } }]));
} }
}
set_from(__o)? }))?, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(tup(vec![neg(&(getitem(&v_k, &P::Int(0))?))?, P::Bool(!(truthy(&(getitem(&v_k, &P::Int(1))?)))), P::Bool(!(truthy(&(getitem(&v_k, &P::Int(2))?))))]))
})) }), false)?);
v_rank = { let mut __o: Vec<(P, P)> = Vec::new();
'l3266: {
{ let mut it3267 = mkiter(&rd(&v_keys)?)?; let mut cn3269: i64 = 0; while let Some(x3268) = it3267.next() {
v_i__c559 = P::Int(cn3269);
v_k__c559 = x3268;
cn3269 += 1;
{ let __k = rd(&v_k__c559)?; let __v = add(chk(&v_i__c559)?, &(P::Int(1)))?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? };
{ let mut it3270 = mkiter(&rd(&v_rest)?)?; while let Some(x3271) = it3270.next() {
v_b = x3271;
v_st = { let b3272x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b3272x0) { dict_from(vec![])? } else { b3272x0 } };
v_k = tup(vec![div(&(b_round(&(mul(&(m_get_s(chk(&v_st)?, "size", Some(cget(&c_body_sz)?))?), &(P::Int(2)))?), None)?), &(P::Int(2)))?, P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?))), { let b3273x0 = rd(&v__ul)?; if truthy(&b3273x0) { P::Bool(truthy(&(m_get_s(chk(&v_st)?, "underline", None)?))) } else { b3273x0 } }]);
let a3274 = getitem(chk(&v_rank)?, &rd(&v_k)?)?;
v_lv = a3274.clone();
v__lv0 = a3274.clone();
if !is_none(chk(&v_top_outline)?) {
v_k = slice(chk(&v_k)?, &P::None, &P::Int(2))?;
v_osz = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l3275: {
{ let mut it3276 = mkiter(&rd(&v_outl)?)?; while let Some(x3277) = it3276.next() {
v_ob__c560 = x3277;
__o.push(m_get_s(&({ let b3278x0 = m_get_s(chk(&v_ob__c560)?, "style", None)?; if !truthy(&b3278x0) { dict_from(vec![])? } else { b3278x0 } }), "size", Some(cget(&c_body_sz)?))?);
} }
}
__o }, None, None, true)?;
v_lv = if gt(&(getitem(chk(&v_k)?, &P::Int(0))?), &(mul(chk(&v_osz)?, &(P::Float(f64::from_bits(0x3ff199999999999a))))?))? { P::Int(1) } else { add(&(b_minmax(vec![P::Int(1), rd(&v_top_outline)?], None, None, true)?), chk(&v_lv)?)? };
if ((eq(&(getitem(glr(265), &P::Int(0))?), &(k(122)))? && truthy(&(P::Bool(hconv(&(P::None), "epubimpl")?)))) || (eq(&(getitem(glr(265), &P::Int(0))?), &(k(121)))? && truthy(&(P::Bool(hconv(&(P::None), "htmlimpl")?))))) {
v__ci = meth(&v_cands, "index", &[rd(&v_b)?], &[])?;
v__prev = { let mut __o: Vec<P> = Vec::new();
'l3279: {
{ let mut it3280 = mkiter(&list({ let mut v = items(&(slice(&v_cands, &P::None, &rd(&v__ci)?)?))?; v.reverse(); v }))?; while let Some(x3281) = it3280.next() {
v_c__c561 = x3281;
if eq(&(getitem_s(&(getitem_s(chk(&v_c__c561)?, "hinfo")?), "src")?), &(k(16)))? {
__o.push(rd(&v_c__c561)?);
}
} }
}
list(__o) };
if !(truthy(chk(&v__prev)?)) {
v__pre = { let mut __o: Vec<P> = Vec::new();
'l3282: {
{ let mut it3283 = mkiter(&slice(&v_cands, &P::None, &add(chk(&v__ci)?, &(P::Int(1)))?)?)?; while let Some(x3284) = it3283.next() {
v_c__c562 = x3284;
if contains(&(k(152)), &(getitem_s(&(getitem_s(chk(&v_c__c562)?, "hinfo")?), "src")?))? {
__o.push(rd(&v_c__c562)?);
}
} }
}
list(__o) };
v__fs = { let c_body_sz = c_body_sz.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_c = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok({ let b3285x0 = m_get_s(&({ let b3286x0 = m_get_s(&v_c, "style", None)?; if !truthy(&b3286x0) { dict_from(vec![])? } else { b3286x0 } }), "size", None)?; if !truthy(&b3285x0) { cget(&c_body_sz)? } else { b3285x0 } })
})) };
v__first = { let mut __r: Option<P> = None;
'l3287: {
{ let mut it3288 = mkiter(&v_cands.clone())?; while let Some(x3289) = it3288.next() {
v_c__c563 = x3289;
if contains(&(k(152)), &(getitem_s(&(getitem_s(chk(&v_c__c563)?, "hinfo")?), "src")?))? {
{ __r = Some(rd(&v_c__c563)?); break 'l3287; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
v__after = { let mut __o: Vec<P> = Vec::new();
'l3290: {
{ let mut it3291 = mkiter(&slice(&v_cands, &P::None, &meth(&v_cands, "index", &[getitem(chk(&v_outl)?, &P::Int(0))?], &[])?)?)?; while let Some(x3292) = it3291.next() {
v_c__c564 = x3292;
if (contains(&(k(152)), &(getitem_s(&(getitem_s(chk(&v_c__c564)?, "hinfo")?), "src")?))? && !is(chk(&v_c__c564)?, chk(&v__first)?)) {
__o.push(rd(&v_c__c564)?);
}
} }
}
list(__o) };
if (is(chk(&v_b)?, chk(&v__first)?) && truthy(&({ let mut __r = true;
'l3293: {
{ let mut it3294 = mkiter(&rd(&v__after)?)?; while let Some(x3295) = it3294.next() {
v_c__c565 = x3295;
if !(gt(&(call(&rd(&v__fs)?, &[rd(&v_b)?])?), &(add(&(call(&rd(&v__fs)?, &[rd(&v_c__c565)?])?), &(P::Float(f64::from_bits(0x3fe0000000000000))))?))?) { __r = false; break 'l3293; }
} }
}
P::Bool(__r) })) && gt(&(getitem(chk(&v_k)?, &P::Int(0))?), &(mul(&(m_get_s(&({ let b3296x0 = m_get_s(&(getitem(chk(&v_outl)?, &P::Int(0))?), "style", None)?; if !truthy(&b3296x0) { dict_from(vec![])? } else { b3296x0 } }), "size", Some(P::Int(0)))?), &(P::Float(f64::from_bits(0x3ff0cccccccccccd))))?))?) {
v_lv = b_minmax(vec![P::Int(1), sub(chk(&v_top_outline)?, &(P::Int(1)))?], None, None, true)?;
} else {
v_lv = b_minmax(vec![P::Int(1), rd(&v_top_outline)?], None, None, true)?;
}
}
if truthy(chk(&v__prev)?) {
v_lv = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l3297: {
{ let mut it3298 = mkiter(&rd(&v__prev)?)?; while let Some(x3299) = it3298.next() {
v_c__c566 = x3299;
__o.push(getitem_s(&(getitem_s(chk(&v_c__c566)?, "hinfo")?), "level")?);
} }
}
__o }, None, None, false)?;
{ let mut it3300 = mkiter(&rd(&v__prev)?)?; while let Some(x3301) = it3300.next() {
v_c = x3301;
v__S = { let b3302x0 = m_get_s(&({ let b3303x0 = m_get_s(chk(&v_c)?, "style", None)?; if !truthy(&b3303x0) { dict_from(vec![])? } else { b3303x0 } }), "size", None)?; if !truthy(&b3302x0) { cget(&c_body_sz)? } else { b3302x0 } };
if gt(chk(&v__S)?, &(add(&(getitem(chk(&v_k)?, &P::Int(0))?), &(P::Float(f64::from_bits(0x3fe0000000000000))))?))? {
v_lv = add(&(getitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "level")?), chk(&v__lv0)?)?;
break;
}
if le(&(b_abs(&(sub(chk(&v__S)?, &(getitem(chk(&v_k)?, &P::Int(0))?))?))?), &(P::Float(f64::from_bits(0x3fe0000000000000))))? {
v_lv = getitem_s(&(getitem_s(chk(&v_c)?, "hinfo")?), "level")?;
break;
}
} }
}
}
}
let a3304 = rd(&v_lv)?;
{ let __vv = a3304.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level", __vv)?; }
} }
if (truthy(chk(&v_outl)?) && truthy(&(P::Bool(hconv(&(P::None), "odtsamesib")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(19)))?) {
v__of = defaultdict(DK::DefList);
{ let mut it3305 = mkiter(&v_cands.clone())?; while let Some(x3306) = it3305.next() {
v_b = x3306;
v_st = { let b3307x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b3307x0) { dict_from(vec![])? } else { b3307x0 } };
if (!(truthy(&(m_get_s(chk(&v_st)?, "size", None)?))) || is(chk(&v_b)?, &(getitem(&v_cands, &P::Int(0))?))) {
continue;
}
v_fk = tup(vec![div(&(b_round(&(mul(&(getitem_s(chk(&v_st)?, "size")?), &(P::Int(2)))?), None)?), &(P::Int(2)))?, P::Bool(truthy(&(m_get_s(chk(&v_st)?, "bold", None)?)))]);
if eq(&(getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "src")?), &(k(16)))? {
let _ = m_append(&(getitem(chk(&v__of)?, &rd(&v_fk)?)?), getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level")?)?;
} else {
if (contains(&(k(152)), &(getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "src")?))? && !(truthy(&(m_get_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "fam", None)?)))) {
v_lvs = m_get(chk(&v__of)?, &rd(&v_fk)?, None)?;
if (truthy(chk(&v_lvs)?) && eq(&(P::Int(len(&(set_from(items(chk(&v_lvs)?)?)?))?)), &(P::Int(1)))? && !eq(&(getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level")?), &(getitem(chk(&v_lvs)?, &P::Int(0))?))?) {
let a3308 = getitem(chk(&v_lvs)?, &P::Int(0))?;
{ let __vv = a3308.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level", __vv)?; }
let _ = k(343);
let _ = getitem_s(chk(&v_b)?, "text")?;
let _ = k(344);
}
}
}
} }
}
{ let mut it3309 = mkiter(&rd(&v_rest)?)?; while let Some(x3310) = it3309.next() {
v_b = x3310;
if truthy(&(m_get_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "titlelabel", None)?)) {
let a3311 = P::Int(0);
{ let __vv = a3311.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level", __vv)?; }
}
} }
{ let mut it3312 = mkiter(&{ let mut __o: Vec<P> = Vec::new();
'l3314: {
{ let mut it3315 = mkiter(&rd(&v_rest)?)?; while let Some(x3316) = it3315.next() {
v_b__c567 = x3316;
if contains(&(k(345)), &(m_get_s(&(getitem_s(chk(&v_b__c567)?, "hinfo")?), "fam", None)?))? {
__o.push(m_get_s(&(getitem_s(chk(&v_b__c567)?, "hinfo")?), "fam", None)?);
}
} }
}
set_from(__o)? })?; while let Some(x3313) = it3312.next() {
v_fam = x3313;
v_mem = { let mut __o: Vec<P> = Vec::new();
'l3317: {
{ let mut it3318 = mkiter(&rd(&v_rest)?)?; while let Some(x3319) = it3318.next() {
v_b__c568 = x3319;
if eq(&(m_get_s(&(getitem_s(chk(&v_b__c568)?, "hinfo")?), "fam", None)?), chk(&v_fam)?)? {
__o.push(rd(&v_b__c568)?);
}
} }
}
list(__o) };
v_lo = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l3320: {
{ let mut it3321 = mkiter(&rd(&v_mem)?)?; while let Some(x3322) = it3321.next() {
v_b__c569 = x3322;
__o.push(getitem_s(&(getitem_s(chk(&v_b__c569)?, "hinfo")?), "level")?);
} }
}
__o }, None, None, false)?;
{ let mut it3323 = mkiter(&rd(&v_mem)?)?; while let Some(x3324) = it3323.next() {
v_b = x3324;
let a3325 = rd(&v_lo)?;
{ let __vv = a3325.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level", __vv)?; }
} }
} }
v_fam_order = { let mut __o: Vec<P> = Vec::new();
'l3326: {
{ let mut it3327 = mkiter(&gl(254))?; while let Some(x3328) = it3327.next() {
let u3329 = unpack(&x3328, 2)?;
v_f__c570 = u3329[0].clone();
v____c570 = u3329[1].clone();
__o.push(rd(&v_f__c570)?);
} }
}
list(__o) };
v_by_rank = defaultdict(DK::DefList);
{ let mut it3330 = mkiter(&rd(&v_rest)?)?; while let Some(x3331) = it3330.next() {
v_b = x3331;
let _ = m_append(&(getitem(chk(&v_by_rank)?, &getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level")?)?), rd(&v_b)?)?;
} }
v_shift = P::Int(0);
v_final = dict_from(vec![])?;
{ let mut it3332 = mkiter(&list(b_sorted(items(chk(&v_by_rank)?)?, None, false)?))?; while let Some(x3333) = it3332.next() {
v_lv = x3333;
v_fams = list(b_sorted(items(&({ let mut __o: Vec<P> = Vec::new();
'l3334: {
{ let mut it3335 = mkiter(&getitem(chk(&v_by_rank)?, &rd(&v_lv)?)?)?; while let Some(x3336) = it3335.next() {
v_b__c571 = x3336;
if truthy(&(m_get_s(&(getitem_s(chk(&v_b__c571)?, "hinfo")?), "fam", None)?)) {
__o.push(m_get_s(&(getitem_s(chk(&v_b__c571)?, "hinfo")?), "fam", None)?);
}
} }
}
set_from(__o)? }))?, Some(&bound(chk(&v_fam_order)?, "index")), false)?);
{ let mut it3337 = mkiter(&getitem(chk(&v_by_rank)?, &rd(&v_lv)?)?)?; while let Some(x3338) = it3337.next() {
v_b = x3338;
v_f = m_get_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "fam", None)?;
v_extra = if contains(chk(&v_fams)?, chk(&v_f)?)? { meth(chk(&v_fams)?, "index", &[rd(&v_f)?], &[])? } else { P::Int(0) };
let a3339 = add(&(add(chk(&v_lv)?, chk(&v_shift)?)?), chk(&v_extra)?)?;
{ let __vv = a3339.clone(); setitem(chk(&v_final)?, &id_of(chk(&v_b)?)?, __vv)?; }
} }
v_shift = iadd(&rd(&v_shift)?, &b_minmax(vec![P::Int(0), sub(&(P::Int(len(chk(&v_fams)?)?)), &(P::Int(1)))?], None, None, true)?)?;
} }
{ let mut it3340 = mkiter(&rd(&v_rest)?)?; while let Some(x3341) = it3340.next() {
v_b = x3341;
let a3342 = getitem(chk(&v_final)?, &id_of(chk(&v_b)?)?)?;
{ let __vv = a3342.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level", __vv)?; }
} }
v_last_num = P::None;
{ let mut it3343 = mkiter(&v_cands.clone())?; while let Some(x3344) = it3343.next() {
v_b = x3344;
if eq(&(getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "src")?), &(k(69)))? {
if eq(&(m_get_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "fam", None)?), &(k(278)))? {
let a3345 = if !is_none(chk(&v_last_num)?) { add(&(getitem_s(&(getitem_s(chk(&v_last_num)?, "hinfo")?), "level")?), &(P::Int(1)))? } else { P::Int(2) };
{ let __vv = a3345.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level", __vv)?; }
} else {
if contains(&(k(346)), &(m_get_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "fam", None)?))? {
v_last_num = rd(&v_b)?;
}
}
}
} }
v_body = { let mut __o: Vec<P> = Vec::new();
'l3346: {
{ let mut it3347 = mkiter(&v_cands.clone())?; while let Some(x3348) = it3347.next() {
v_b2__c572 = x3348;
if (contains(&(k(309)), &(getitem_s(&(getitem_s(chk(&v_b2__c572)?, "hinfo")?), "src")?))? && contains(&(getitem_s(chk(&v_b2__c572)?, "hinfo")?), &(k(44)))?) {
__o.push(rd(&v_b2__c572)?);
}
} }
}
list(__o) };
if truthy(chk(&v_body)?) {
v_top = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l3349: {
{ let mut it3350 = mkiter(&rd(&v_body)?)?; while let Some(x3351) = it3350.next() {
v_b2__c573 = x3351;
__o.push(getitem_s(&(getitem_s(chk(&v_b2__c573)?, "hinfo")?), "level")?);
} }
}
__o }, None, None, false)?;
v_tops = { let mut __o: Vec<P> = Vec::new();
'l3352: {
{ let mut it3353 = mkiter(&rd(&v_body)?)?; while let Some(x3354) = it3353.next() {
v_b2__c574 = x3354;
if eq(&(getitem_s(&(getitem_s(chk(&v_b2__c574)?, "hinfo")?), "level")?), chk(&v_top)?)? {
__o.push(rd(&v_b2__c574)?);
}
} }
}
list(__o) };
v_titled = { let b3355x0 = P::Bool(eq(&(P::Int(len(chk(&v_tops)?)?)), &(P::Int(1)))?); if truthy(&b3355x0) { let b3355x1 = P::Bool(is(&(getitem(chk(&v_tops)?, &P::Int(0))?), &(getitem(chk(&v_body)?, &P::Int(0))?))); if truthy(&b3355x1) { let b3355x2 = P::Bool(gt(&(P::Int(len(chk(&v_body)?)?)), &(P::Int(1)))?); if truthy(&b3355x2) { { let b3356x0 = P::Bool(!(truthy(chk(&v_att)?))); if !truthy(&b3356x0) { P::Bool(lt(&(meth(&v_cands, "index", &[getitem(chk(&v_tops)?, &P::Int(0))?], &[])?), &(meth(&v_cands, "index", &[getitem(chk(&v_att)?, &P::Int(0))?], &[])?))?) } else { b3356x0 } } } else { b3355x2 } } else { b3355x1 } } else { b3355x0 } };
v_a_lv = if truthy(chk(&v_titled)?) { add(chk(&v_top)?, &(P::Int(1)))? } else { rd(&v_top)? };
} else {
v_a_lv = P::Int(1);
}
{ let mut it3357 = mkiter(&rd(&v_att)?)?; while let Some(x3358) = it3357.next() {
v_b = x3358;
let a3359 = rd(&v_a_lv)?;
{ let __vv = a3359.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level", __vv)?; }
} }
v_deepest = b_minmax(items(&(add(&({ let mut __o: Vec<P> = Vec::new();
'l3360: {
{ let mut it3361 = mkiter(&add(chk(&v_rest)?, chk(&v_att)?)?)?; while let Some(x3362) = it3361.next() {
v_b2__c575 = x3362;
__o.push(getitem_s(&(getitem_s(chk(&v_b2__c575)?, "hinfo")?), "level")?);
} }
}
list(__o) }), &(list(vec![P::Int(0)])))?))?, None, None, true)?;
v_prev = P::None;
{ let mut it3363 = mkiter(&v_cands.clone())?; while let Some(x3364) = it3363.next() {
v_b = x3364;
if contains(&(k(342)), &(getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "src")?))? {
let a3365 = add(&(if truthy(chk(&v_deepest)?) { b_minmax(vec![rd(&v_deepest)?, P::Int(1)], None, None, false)? } else { P::Int(0) }), &(P::Int(1)))?;
{ let __vv = a3365.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level", __vv)?; }
if (contains(&(k(347)), &(getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "src")?))? && !is_none(chk(&v_prev)?) && eq(&(getitem_s(&(getitem_s(chk(&v_prev)?, "hinfo")?), "src")?), &(k(173)))?) {
let a3366 = add(&(getitem_s(&(getitem_s(chk(&v_prev)?, "hinfo")?), "level")?), &(P::Int(1)))?;
{ let __vv = a3366.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level", __vv)?; }
}
}
v_prev = rd(&v_b)?;
} }
v_lv_all = list(b_sorted(items(&({ let mut __o: Vec<P> = Vec::new();
'l3367: {
{ let mut it3368 = mkiter(&v_cands.clone())?; while let Some(x3369) = it3368.next() {
v_b__c576 = x3369;
__o.push(getitem_s(&(getitem_s(chk(&v_b__c576)?, "hinfo")?), "level")?);
} }
}
set_from(__o)? }))?, None, false)?);
v_ren = { let mut __o: Vec<(P, P)> = Vec::new();
'l3370: {
{ let mut it3371 = mkiter(&rd(&v_lv_all)?)?; let mut cn3373: i64 = 0; while let Some(x3372) = it3371.next() {
v_i__c577 = P::Int(cn3373);
v_v__c577 = x3372;
cn3373 += 1;
{ let __k = rd(&v_v__c577)?; let __v = add(chk(&v_i__c577)?, &(P::Int(1)))?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? };
{ let mut it3374 = mkiter(&v_cands.clone())?; while let Some(x3375) = it3374.next() {
v_b = x3375;
let a3376 = b_minmax(vec![P::Int(6), getitem(chk(&v_ren)?, &getitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level")?)?], None, None, false)?;
{ let __vv = a3376.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "hinfo")?), "level", __vv)?; }
} }
Ok(P::None)
}

pub fn f__marker_kind(mut v_b: P) -> R<P> {
let mut v_kind = P::Unb;
let mut v_mk = P::Unb;
let mut v_rx = P::Unb;
v_mk = { let b3377x0 = m_get_s(&({ let b3378x0 = m_get_s(&v_b, "list", None)?; if !truthy(&b3378x0) { dict_from(vec![])? } else { b3378x0 } }), "marker", Some(k(1)))?; if !truthy(&b3377x0) { k(1) } else { b3377x0 } };
if !(truthy(&(m_get_s(&(getitem_s(&v_b, "list")?), "ordered", None)?))) {
return Ok(add(&(k(337)), chk(&v_mk)?)?);
}
{ let mut it3379 = mkiter(&tup(vec![k(348), k(349), k(350), k(351), k(352), k(353), k(354), k(355)]))?; while let Some(x3380) = it3379.next() {
let u3381 = unpack(&x3380, 2)?;
v_kind = u3381[0].clone();
v_rx = u3381[1].clone();
if truthy(&(meth(&rx_cached(as_s(&rd(&v_rx)?)?, 0)?, "match", &vec![rd(&v_mk)?], &[])?)) {
return Ok(add(&(k(356)), chk(&v_kind)?)?);
}
} }
return Ok(k(357));
Ok(P::None)
}

pub fn f__is_item_text(mut v_t: P) -> R<P> {
return Ok({ let b3382x0 = P::Bool((truthy(&(m_rx(glr(255), 0, &v_t.clone())?)) || truthy(&(m_rx(glr(258), 0, &v_t.clone())?)))); if truthy(&b3382x0) { P::Bool(!(truthy(&(m_rx(glr(270), 0, &v_t.clone())?)))) } else { b3382x0 } });
Ok(P::None)
}

pub fn f__note_after_item(mut v_bl: P, mut v_b: P, mut v_nest: P) -> R<P> {
let mut v_i = P::Unb;
let mut v_k__c578 = P::Unb;
let mut v_p = P::Unb;
let mut v_x__c578 = P::Unb;
v_i = { let mut __r: Option<P> = None;
'l3383: {
{ let mut it3384 = mkiter(&v_bl.clone())?; let mut cn3386: i64 = 0; while let Some(x3385) = it3384.next() {
v_k__c578 = P::Int(cn3386);
v_x__c578 = x3385;
cn3386 += 1;
if is(chk(&v_x__c578)?, &v_b) {
{ __r = Some(rd(&v_k__c578)?); break 'l3383; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if !(truthy(chk(&v_i)?)) {
return Ok(P::Bool(false));
}
v_p = getitem(&v_bl, &sub(chk(&v_i)?, &(P::Int(1)))?)?;
if truthy(&v_nest) {
return Ok({ let b3387x0 = P::Bool(eq(&(getitem_s(chk(&v_p)?, "t")?), &(k(6)))?); if truthy(&b3387x0) { P::Bool(truthy(&(m_get_s(&({ let b3388x0 = m_get_s(chk(&v_p)?, "list", None)?; if !truthy(&b3388x0) { dict_from(vec![])? } else { b3388x0 } }), "nest", None)?))) } else { b3387x0 } });
}
return Ok({ let b3389x0 = P::Bool(eq(&(getitem_s(chk(&v_p)?, "t")?), &(k(6)))?); if truthy(&b3389x0) { P::Bool((truthy(&(m_get_s(chk(&v_p)?, "list", None)?)) || truthy(&(f__is_item_text(m_get_s(chk(&v_p)?, "text", Some(k(1)))?)?)))) } else { b3389x0 } });
Ok(P::None)
}

pub fn f__note_between(mut v_bl: P, mut v_b: P) -> R<P> {
let mut v_i = P::Unb;
let mut v_k__c579 = P::Unb;
let mut v_n = P::Unb;
let mut v_ok = P::Unb;
let mut v_p = P::Unb;
let mut v_x__c579 = P::Unb;
v_i = { let mut __r: Option<P> = None;
'l3390: {
{ let mut it3391 = mkiter(&v_bl.clone())?; let mut cn3393: i64 = 0; while let Some(x3392) = it3391.next() {
v_k__c579 = P::Int(cn3393);
v_x__c579 = x3392;
cn3393 += 1;
if is(chk(&v_x__c579)?, &v_b) {
{ __r = Some(rd(&v_k__c579)?); break 'l3390; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (is_none(chk(&v_i)?) || eq(chk(&v_i)?, &(P::Int(0)))? || ge(&(add(chk(&v_i)?, &(P::Int(1)))?), &(P::Int(len(&v_bl)?)))?) {
return Ok(P::Bool(false));
}
let a3394 = tup(vec![getitem(&v_bl, &sub(chk(&v_i)?, &(P::Int(1)))?)?, getitem(&v_bl, &add(chk(&v_i)?, &(P::Int(1)))?)?]);
let u3395 = unpack(&a3394.clone(), 2)?;
v_p = u3395[0].clone();
v_n = u3395[1].clone();
v_ok = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok({ let b3396x0 = P::Bool(eq(&(getitem_s(&v_x, "t")?), &(k(6)))?); if truthy(&b3396x0) { { let b3397x0 = m_get_s(&v_x, "list", None)?; if !truthy(&b3397x0) { f__is_item_text(m_get_s(&v_x, "text", Some(k(1)))?)? } else { b3397x0 } } } else { b3396x0 } })
})) };
return Ok({ let b3398x0 = call(&rd(&v_ok)?, &[rd(&v_p)?])?; if truthy(&b3398x0) { call(&rd(&v_ok)?, &[rd(&v_n)?])? } else { b3398x0 } });
Ok(P::None)
}

pub fn f__doc_bullet_ranks(mut v_blocks: P) -> R<P> {
let mut v_bl = P::Unb;
let mut v_seq = P::Unb;
let mut v_x__c580 = P::Unb;
v_seq = list(vec![]);
{ let mut it3399 = mkiter(&f__blocks_lists(v_blocks.clone())?)?; while let Some(x3400) = it3399.next() {
v_bl = x3400;
let _ = meth(chk(&v_seq)?, "extend", &[{ let mut __o: Vec<P> = Vec::new();
'l3401: {
{ let mut it3402 = mkiter(&rd(&v_bl)?)?; while let Some(x3403) = it3402.next() {
v_x__c580 = x3403;
if eq(&(m_get_s(chk(&v_x__c580)?, "t", None)?), &(k(6)))? {
__o.push(rd(&v_x__c580)?);
}
} }
}
list(__o) }], &[])?;
} }
return Ok(f__bullet_ranks(rd(&v_seq)?)?);
Ok(P::None)
}

pub fn f__dash_ok(mut v_bl: P, mut v_b: P) -> R<P> {
let mut v__al = P::Unb;
let mut v__nb = P::Unb;
let mut v__t = P::Unb;
let mut v_ch__c581 = P::Unb;
let mut v_ch__c582 = P::Unb;
let mut v_frac = P::Unb;
let mut v_i = P::Unb;
let mut v_isd = P::Unb;
let mut v_j = P::Unb;
let mut v_k__c587 = P::Unb;
let mut v_k__c588 = P::Unb;
let mut v_k__c589 = P::Unb;
let mut v_key = P::Unb;
let mut v_ln = P::Unb;
let mut v_ok = P::Unb;
let mut v_paras = P::Unb;
let mut v_st = P::Unb;
let mut v_x__c583 = P::Unb;
let mut v_x__c584 = P::Unb;
let mut v_x__c585 = P::Unb;
let mut v_x__c586 = P::Unb;
v__t = m_get_s(&v_b, "text", Some(k(1)))?;
v__al = b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l3404: {
{ let mut it3405 = mkiter(&rd(&v__t)?)?; while let Some(x3406) = it3405.next() {
v_ch__c581 = x3406;
if truthy(&(meth(chk(&v_ch__c581)?, "isalpha", &[], &[])?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?;
if (truthy(chk(&v__al)?) && ge(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l3407: {
{ let mut it3408 = mkiter(&rd(&v__t)?)?; while let Some(x3409) = it3408.next() {
v_ch__c582 = x3409;
if { let c3410 = k(358); let c3411 = rd(&v_ch__c582)?; if le(&c3410, &c3411)? { let c3412 = k(359); le(&c3411, &c3412)? } else { false } } {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(mul(&(P::Float(f64::from_bits(0x3fd3333333333333))), chk(&v__al)?)?))?) {
return Ok(P::Bool(true));
}
v_key = id_of(&v_bl)?;
v_st = m_get(glr(351), &rd(&v_key)?, None)?;
if (is_none(chk(&v_st)?) || !is(&(getitem(chk(&v_st)?, &P::Int(0))?), &v_bl) || !eq(&(getitem(chk(&v_st)?, &P::Int(1))?), &(P::Int(len(&v_bl)?)))?) {
v_paras = { let mut __o: Vec<P> = Vec::new();
'l3413: {
{ let mut it3414 = mkiter(&v_bl.clone())?; while let Some(x3415) = it3414.next() {
v_x__c583 = x3415;
if (eq(&(getitem_s(chk(&v_x__c583)?, "t")?), &(k(6)))? && eq(&(m_get_s(chk(&v_x__c583)?, "role", Some(k(23)))?), &(k(23)))?) {
__o.push(rd(&v_x__c583)?);
}
} }
}
list(__o) };
v_isd = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok({ let b3416x0 = P::Bool(eq(&(getitem_s(&v_x, "t")?), &(k(6)))?); if truthy(&b3416x0) { P::Bool(!is_none(&(m_rx(glr(235), 0, &m_get_s(&v_x, "text", Some(k(1)))?)?))) } else { b3416x0 } })
})) };
v_frac = div(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l3417: {
{ let mut it3418 = mkiter(&rd(&v_paras)?)?; while let Some(x3419) = it3418.next() {
v_x__c584 = x3419;
if truthy(&(call(&rd(&v_isd)?, &[rd(&v_x__c584)?])?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(b_minmax(vec![P::Int(1), P::Int(len(chk(&v_paras)?)?)], None, None, true)?))?;
v_ok = set_from(vec![])?;
v_i = P::Int(0);
while lt(chk(&v_i)?, &(P::Int(len(&v_bl)?)))? {
if truthy(&(call(&rd(&v_isd)?, &[getitem(&v_bl, &rd(&v_i)?)?])?)) {
v_j = rd(&v_i)?;
while (lt(chk(&v_j)?, &(P::Int(len(&v_bl)?)))? && truthy(&(call(&rd(&v_isd)?, &[getitem(&v_bl, &rd(&v_j)?)?])?))) {
v_j = iadd(&rd(&v_j)?, &P::Int(1))?;
}
v__nb = { let mut __o: Vec<P> = Vec::new();
'l3420: {
{ let mut it3421 = mkiter(&tup(vec![sub(chk(&v_i)?, &(P::Int(1)))?, rd(&v_j)?]))?; while let Some(x3422) = it3421.next() {
v_x__c585 = x3422;
if ({ let c3423 = P::Int(0); let c3424 = rd(&v_x__c585)?; if le(&c3423, &c3424)? { let c3425 = P::Int(len(&v_bl)?); lt(&c3424, &c3425)? } else { false } } && eq(&(getitem_s(&(getitem(&v_bl, &rd(&v_x__c585)?)?), "t")?), &(k(6)))?) {
__o.push(getitem(&v_bl, &rd(&v_x__c585)?)?);
}
} }
}
list(__o) };
if truthy(&({ let mut __r = false;
'l3426: {
{ let mut it3427 = mkiter(&rd(&v__nb)?)?; while let Some(x3428) = it3427.next() {
v_x__c586 = x3428;
if truthy(&(call(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_m_ = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok({ let b3429x0 = P::Bool(!is_none(&v_m_)); if truthy(&b3429x0) { P::Bool(!contains(&(k(360)), &(m_group1(&v_m_, Some(&P::Int(1)))?))?) } else { b3429x0 } })
})) }, &[m_rx(glr(255), 0, &m_get_s(chk(&v_x__c586)?, "text", Some(k(1)))?)?])?)) { __r = true; break 'l3426; }
} }
}
P::Bool(__r) })) {
let _ = meth(chk(&v_ok)?, "update", &[{ let mut __o: Vec<P> = Vec::new();
'l3430: {
{ let ra3433 = as_i(&rd(&v_i)?)?; let rb3434 = as_i(&rd(&v_j)?)?; let rc3435 = as_i(&P::Int(1))?; if rc3435 == 0 { return err("range step"); } let mut it3431 = ra3433 - rc3435;
loop { it3431 += rc3435; if (rc3435 > 0 && it3431 >= rb3434) || (rc3435 < 0 && it3431 <= rb3434) { break; }
v_k__c587 = P::Int(it3431);
__o.push(id_of(&(getitem(&v_bl, &rd(&v_k__c587)?)?))?);
} }
}
list(__o) }], &[])?;
v_i = rd(&v_j)?;
continue;
}
v_ln = list(b_sorted({ let mut __o: Vec<P> = Vec::new();
'l3436: {
{ let ra3439 = as_i(&rd(&v_i)?)?; let rb3440 = as_i(&rd(&v_j)?)?; let rc3441 = as_i(&P::Int(1))?; if rc3441 == 0 { return err("range step"); } let mut it3437 = ra3439 - rc3441;
loop { it3437 += rc3441; if (rc3441 > 0 && it3437 >= rb3440) || (rc3441 < 0 && it3437 <= rb3440) { break; }
v_k__c588 = P::Int(it3437);
__o.push(P::Int(len(&(m_get_s(&(getitem(&v_bl, &rd(&v_k__c588)?)?), "text", Some(k(1)))?))?));
} }
}
__o }, None, false)?);
if (ge(&(sub(chk(&v_j)?, chk(&v_i)?)?), &(P::Int(3)))? && le(&(getitem(chk(&v_ln)?, &floordiv(&(P::Int(len(chk(&v_ln)?)?)), &(P::Int(2)))?)?), &(P::Int(100)))? && lt(chk(&v_frac)?, &(P::Float(f64::from_bits(0x3fb999999999999a))))?) {
let _ = meth(chk(&v_ok)?, "update", &[{ let mut __o: Vec<P> = Vec::new();
'l3442: {
{ let ra3445 = as_i(&rd(&v_i)?)?; let rb3446 = as_i(&rd(&v_j)?)?; let rc3447 = as_i(&P::Int(1))?; if rc3447 == 0 { return err("range step"); } let mut it3443 = ra3445 - rc3447;
loop { it3443 += rc3447; if (rc3447 > 0 && it3443 >= rb3446) || (rc3447 < 0 && it3443 <= rb3446) { break; }
v_k__c589 = P::Int(it3443);
__o.push(id_of(&(getitem(&v_bl, &rd(&v_k__c589)?)?))?);
} }
}
list(__o) }], &[])?;
}
v_i = rd(&v_j)?;
} else {
v_i = iadd(&rd(&v_i)?, &P::Int(1))?;
}
}
v_st = tup(vec![v_bl.clone(), P::Int(len(&v_bl)?), rd(&v_ok)?]);
let _ = meth(glr(351), "clear", &[], &[])?;
let a3448 = rd(&v_st)?;
{ let __vv = a3448.clone(); setitem(glr(351), &rd(&v_key)?, __vv)?; }
}
return Ok(P::Bool(contains(&(getitem(chk(&v_st)?, &P::Int(2))?), &(id_of(&v_b)?))?));
Ok(P::None)
}

pub fn f__lists(mut v_blocks: P) -> R<P> {
let c_blocks = Rc::new(RefCell::new(v_blocks.clone()));
let c_walk = Rc::new(RefCell::new(P::Unb));
cset(&c_walk, { let c_blocks = c_blocks.clone(); let c_walk = c_walk.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_bl = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let c_bl = Rc::new(RefCell::new(v_bl.clone()));
let mut v__b0 = P::Unb;
let mut v_arab_ids = P::Unb;
let mut v_arx = P::Unb;
let mut v_b = P::Unb;
let mut v_b__c625 = P::Unb;
let mut v_b__c626 = P::Unb;
let mut v_b__c627 = P::Unb;
let mut v_c = P::Unb;
let mut v_ch = P::Unb;
let mut v_chains = P::Unb;
let mut v_close = P::Unb;
let mut v_cur = P::Unb;
let mut v_drop = P::Unb;
let mut v_e = P::Unb;
let mut v_idx = P::Unb;
let mut v_ix = P::Unb;
let mut v_ix__c590 = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c628 = P::Unb;
let c_kvotes = Rc::new(RefCell::new(P::Unb));
let mut v_last = P::Unb;
let mut v_ls = P::Unb;
let mut v_m = P::Unb;
let mut v_n = P::Unb;
let mut v_nn = P::Unb;
let mut v_nsent = P::Unb;
let mut v_nxt = P::Unb;
let mut v_pn = P::Unb;
let c_pos = Rc::new(RefCell::new(P::Unb));
let mut v_prev = P::Unb;
let c_prevrun = Rc::new(RefCell::new(P::Unb));
let mut v_pt = P::Unb;
let mut v_row = P::Unb;
let c_run = Rc::new(RefCell::new(P::Unb));
let mut v_txt = P::Unb;
let mut v_u = P::Unb;
let mut v_x__c590 = P::Unb;
let mut v_x__c628 = P::Unb;
let mut v_x__c629 = P::Unb;
if (truthy(&(getitem(glr(353), &P::Int(0))?)) && is(&(b_type(&(cget(&c_bl)?))?), &(P::Type(Ty::List))) && le(&(P::Int(len(&(cget(&c_bl)?))?)), &(P::Int(1)))?) {
if !(truthy(&(cget(&c_bl)?))) {
v__b0 = P::None;
} else {
v__b0 = getitem(&(cget(&c_bl)?), &P::Int(0))?;
if (!eq(&(getitem_s(chk(&v__b0)?, "t")?), &(k(6)))? || (eq(&(m_get_s(chk(&v__b0)?, "role", Some(k(23)))?), &(k(23)))? && !(truthy(&(m_get_s(chk(&v__b0)?, "plain_line", None)?))) && (truthy(&(m_get_s(chk(&v__b0)?, "list", None)?)) || !is_none(&(m_rx(glr(352), 0, &m_get_s(chk(&v__b0)?, "text", Some(k(1)))?)?))))) {
v__b0 = P::Bool(false);
}
}
if !is(chk(&v__b0)?, &(P::Bool(false))) {
if ((eq(&(getitem(glr(265), &P::Int(0))?), &(k(230)))? || (eq(&(getitem(glr(265), &P::Int(0))?), &(k(272)))? && truthy(&(P::Bool(hconv(&(P::None), "dltypparent")?))))) && truthy(&(P::Bool(hconv(&(P::None), "typparent")?)))) {
let _ = f__typparent(cget(&c_bl)?)?;
}
return Ok(P::None);
}
}
cset(&c_run, list(vec![]));
cset(&c_pos, { let mut __o: Vec<(P, P)> = Vec::new();
'l3449: {
{ let mut it3450 = mkiter(&cget(&c_bl)?)?; let mut cn3452: i64 = 0; while let Some(x3451) = it3450.next() {
v_ix__c590 = P::Int(cn3452);
v_x__c590 = x3451;
cn3452 += 1;
{ let __k = id_of(chk(&v_x__c590)?)?; let __v = rd(&v_ix__c590)?; __o.push((__k, __v)); }
} }
}
dict_from(__o)? });
cset(&c_kvotes, dict_from(vec![])?);
cset(&c_prevrun, list(vec![P::None]));
v_close = { let c_bl = c_bl.clone(); let c_blocks = c_blocks.clone(); let c_kvotes = c_kvotes.clone(); let c_pos = c_pos.clone(); let c_prevrun = c_prevrun.clone(); let c_run = c_run.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v__a = P::Unb;
let mut v__b = P::Unb;
let mut v__btw = P::Unb;
let mut v__capre = P::Unb;
let mut v__cl = P::Unb;
let mut v__d = P::Unb;
let mut v__f0 = P::Unb;
let mut v__first = P::Unb;
let mut v__g = P::Unb;
let mut v__hi = P::Unb;
let mut v__i = P::Unb;
let mut v__its = P::Unb;
let mut v__its2 = P::Unb;
let mut v__ix = P::Unb;
let mut v__jx = P::Unb;
let mut v__k0 = P::Unb;
let mut v__kf = P::Unb;
let mut v__ks = P::Unb;
let mut v__lf = P::Unb;
let mut v__li = P::Unb;
let mut v__lmap = P::Unb;
let mut v__lvdone = P::Unb;
let mut v__lx = P::Unb;
let mut v__n = P::Unb;
let mut v__npx = P::Unb;
let mut v__pairs = P::Unb;
let mut v__par = P::Unb;
let mut v__pk = P::Unb;
let mut v__ps = P::Unb;
let mut v__ps0 = P::Unb;
let mut v__pst = P::Unb;
let c__rk = Rc::new(RefCell::new(P::Unb));
let mut v__so = P::Unb;
let mut v__tol = P::Unb;
let mut v__v = P::Unb;
let mut v__v__c622 = P::Unb;
let c__vt = Rc::new(RefCell::new(P::Unb));
let mut v_b = P::Unb;
let mut v_b__c591 = P::Unb;
let mut v_b__c592 = P::Unb;
let mut v_b__c593 = P::Unb;
let mut v_f0 = P::Unb;
let mut v_forced = P::Unb;
let mut v_j___c619 = P::Unb;
let mut v_k = P::Unb;
let mut v_k0 = P::Unb;
let mut v_k_ = P::Unb;
let mut v_k___c598 = P::Unb;
let mut v_k___c606 = P::Unb;
let mut v_k___c607 = P::Unb;
let mut v_k___c609 = P::Unb;
let mut v_k___c614 = P::Unb;
let mut v_k___c618 = P::Unb;
let mut v_k___c620 = P::Unb;
let mut v_k___c621 = P::Unb;
let mut v_l0 = P::Unb;
let mut v_last_lv = P::Unb;
let mut v_lefts = P::Unb;
let mut v_lv = P::Unb;
let mut v_ly = P::Unb;
let mut v_m___c606 = P::Unb;
let mut v_pb = P::Unb;
let mut v_pk = P::Unb;
let mut v_pl = P::Unb;
let mut v_plv = P::Unb;
let mut v_ppg = P::Unb;
let mut v_ppos = P::Unb;
let mut v_pstack = P::Unb;
let mut v_ptxt = P::Unb;
let mut v_r___c606 = P::Unb;
let mut v_stack = P::Unb;
let mut v_x = P::Unb;
let mut v_x0 = P::Unb;
let mut v_x___c599 = P::Unb;
let mut v_x__c594 = P::Unb;
let mut v_x__c595 = P::Unb;
let mut v_x__c596 = P::Unb;
let mut v_x__c597 = P::Unb;
let mut v_x__c600 = P::Unb;
let mut v_x__c601 = P::Unb;
let mut v_x__c602 = P::Unb;
let mut v_x__c603 = P::Unb;
let mut v_x__c604 = P::Unb;
let mut v_x__c608 = P::Unb;
let mut v_x__c610 = P::Unb;
let mut v_x__c612 = P::Unb;
let mut v_x__c613 = P::Unb;
let mut v_x__c615 = P::Unb;
let mut v_x__c616 = P::Unb;
let mut v_x__c617 = P::Unb;
let mut v_x__c623 = P::Unb;
let mut v_x__c624 = P::Unb;
let mut v_y = P::Unb;
let mut v_y__c611 = P::Unb;
if !(truthy(&(cget(&c_run)?))) {
return Ok(P::None);
}
v_lefts = list(b_sorted(items(&({ let mut __o: Vec<P> = Vec::new();
'l3453: {
{ let mut it3454 = mkiter(&cget(&c_run)?)?; while let Some(x3455) = it3454.next() {
v_b__c591 = x3455;
if !(truthy(&(m_get_s(&(m_get_s(chk(&v_b__c591)?, "list", Some(dict_from(vec![])?))?), "nest", None)?))) {
__o.push(m_get_s(&({ let b3456x0 = m_get_s(chk(&v_b__c591)?, "pinfo", None)?; if !truthy(&b3456x0) { dict_from(vec![])? } else { b3456x0 } }), "left", Some(P::Int(0)))?);
}
} }
}
set_from(__o)? }))?, None, false)?);
v__npx = P::Bool(false);
if (truthy(&({ let mut __r = false;
'l3457: {
{ let mut it3458 = mkiter(&cget(&c_run)?)?; while let Some(x3459) = it3458.next() {
v_b__c592 = x3459;
if truthy(&(m_get_s(chk(&v_b__c592)?, "_nestpar", None)?)) { __r = true; break 'l3457; }
} }
}
P::Bool(__r) })) && truthy(&(P::Bool(hconv(&(P::None), "nestpar")?)))) {
v__lx = list(b_sorted(items(&({ let mut __o: Vec<P> = Vec::new();
'l3460: {
{ let mut it3461 = mkiter(&cget(&c_run)?)?; while let Some(x3462) = it3461.next() {
v_b__c593 = x3462;
if (!(truthy(&(m_get_s(&(m_get_s(chk(&v_b__c593)?, "list", Some(dict_from(vec![])?))?), "nest", None)?))) && !(truthy(&(m_get_s(chk(&v_b__c593)?, "_nestpar", None)?)))) {
__o.push(m_get_s(&({ let b3463x0 = m_get_s(chk(&v_b__c593)?, "pinfo", None)?; if !truthy(&b3463x0) { dict_from(vec![])? } else { b3463x0 } }), "left", Some(P::Int(0)))?);
}
} }
}
set_from(__o)? }))?, None, false)?);
if gt(&(P::Int(len(chk(&v__lx)?)?)), &(P::Int(1)))? {
let a3464 = tup(vec![rd(&v__lx)?, P::Bool(true)]);
let u3465 = unpack(&a3464.clone(), 2)?;
v_lefts = u3465[0].clone();
v__npx = u3465[1].clone();
}
}
v__lvdone = dict_from(vec![])?;
v__lmap = P::None;
if (((truthy(&(P::Bool(hconv(&(P::None), "leftclu")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) || (truthy(&(P::Bool(hconv(&(P::None), "odtlistclu")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(19)))?)) && gt(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))?) {
v__tol = if eq(&(getitem(glr(265), &P::Int(0))?), &(k(19)))? { P::Int(6) } else { P::Int(1000) };
let a3466 = tup(vec![dict_from(vec![])?, P::Int(0)]);
let u3467 = unpack(&a3466.clone(), 2)?;
v__lmap = u3467[0].clone();
v__cl = u3467[1].clone();
{ let mut it3468 = mkiter(&rd(&v_lefts)?)?; let mut cn3470: i64 = 0; while let Some(x3469) = it3468.next() {
v__i = P::Int(cn3470);
v__v = x3469;
cn3470 += 1;
if (truthy(chk(&v__i)?) && gt(&(sub(chk(&v__v)?, &(getitem(chk(&v_lefts)?, &sub(chk(&v__i)?, &(P::Int(1)))?)?))?), chk(&v__tol)?)?) {
v__cl = iadd(&rd(&v__cl)?, &P::Int(1))?;
}
let a3471 = rd(&v__cl)?;
{ let __vv = a3471.clone(); setitem(chk(&v__lmap)?, &rd(&v__v)?, __vv)?; }
} }
if eq(chk(&v__cl)?, &(P::Int(0)))? {
v_lefts = slice(chk(&v_lefts)?, &P::None, &P::Int(1))?;
} else {
v_lefts = list(items(&(list(b_range(as_i(&P::Int(0))?, as_i(&add(chk(&v__cl)?, &(P::Int(1)))?)?, as_i(&P::Int(1))?)?)))?);
}
}
v_stack = list(vec![]);
v_last_lv = P::Int(0);
v_forced = P::None;
if (truthy(&(P::Bool(hconv(&(P::None), "r151Asum")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && le(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))? && is_none(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?))) {
v__its = { let mut __o: Vec<P> = Vec::new();
'l3472: {
{ let mut it3473 = mkiter(&cget(&c_run)?)?; while let Some(x3474) = it3473.next() {
v_x__c594 = x3474;
if (truthy(&(m_get_s(chk(&v_x__c594)?, "list", None)?)) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c594)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c594)?, "list")?), "note", None)?)))) {
__o.push(rd(&v_x__c594)?);
}
} }
}
list(__o) };
v__ks = { let mut __o: Vec<P> = Vec::new();
'l3475: {
{ let mut it3476 = mkiter(&rd(&v__its)?)?; while let Some(x3477) = it3476.next() {
v_x__c595 = x3477;
__o.push(f__marker_kind(rd(&v_x__c595)?)?);
} }
}
list(__o) };
v__n = P::Int(0);
while (lt(chk(&v__n)?, &(P::Int(len(chk(&v__ks)?)?)))? && eq(&(getitem(chk(&v__ks)?, &rd(&v__n)?)?), &(getitem(chk(&v__ks)?, &P::Int(0))?))?) {
v__n = iadd(&rd(&v__n)?, &P::Int(1))?;
}
if (ge(chk(&v__n)?, &(P::Int(2)))? && lt(chk(&v__n)?, &(P::Int(len(chk(&v__ks)?)?)))? && contains(&(k(361)), &(getitem(chk(&v__ks)?, &P::Int(0))?))? && eq(&(P::Int(len(&(getitem(chk(&v__ks)?, &rd(&v__n)?)?))?)), &(P::Int(3)))? && contains(&(k(362)), &(getitem(&(getitem(chk(&v__ks)?, &rd(&v__n)?)?), &P::Int(2))?))? && eq(&(slice(chk(&v__its)?, &P::None, &rd(&v__n)?)?), &(slice(&(cget(&c_run)?), &P::None, &rd(&v__n)?)?))?) {
{ let mut it3478 = mkiter(&slice(&(cget(&c_run)?), &P::None, &rd(&v__n)?)?)?; while let Some(x3479) = it3478.next() {
v_x = x3479;
let a3480 = P::Int(0);
{ let __vv = a3480.clone(); setitem_s(&(getitem_s(chk(&v_x)?, "list")?), "level", __vv)?; }
let _ = k(363);
let _ = slice(&(m_get_s(chk(&v_x)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
} }
del_slice(&(cget(&c_run)?), &P::None, &rd(&v__n)?)?;
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "ptopdepth")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?)) && le(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))?) {
let a3481 = slice(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::None, &P::Int(4))?;
let u3482 = unpack(&a3481.clone(), 4)?;
v_pl = u3482[0].clone();
v_pk = u3482[1].clone();
v_plv = u3482[2].clone();
v_ppos = u3482[3].clone();
v_f0 = { let mut __r: Option<P> = None;
'l3483: {
{ let mut it3484 = mkiter(&cget(&c_run)?)?; while let Some(x3485) = it3484.next() {
v_x__c596 = x3485;
if (!(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c596)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c596)?, "list")?), "note", None)?)))) {
{ __r = Some(rd(&v_x__c596)?); break 'l3483; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (!is_none(chk(&v_f0)?) && gt(chk(&v_plv)?, &(P::Int(0)))? && le(&(b_abs(&(sub(&(m_get_s(&({ let b3486x0 = m_get_s(chk(&v_f0)?, "pinfo", None)?; if !truthy(&b3486x0) { dict_from(vec![])? } else { b3486x0 } }), "left", Some(P::Int(0)))?), chk(&v_pl)?)?))?), &(P::Int(1000)))? && eq(&(f__marker_kind(rd(&v_f0)?)?), chk(&v_pk)?)? && { let c3487 = P::Int(0); let c3488 = sub(&(m_get(&(cget(&c_pos)?), &id_of(chk(&v_f0)?)?, Some(P::Int(-99)))?), chk(&v_ppos)?)?; if lt(&c3487, &c3488)? { let c3489 = P::Int(3); le(&c3488, &c3489)? } else { false } }) {
v_forced = rd(&v_plv)?;
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "ptopstack")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?)) && gt(&(P::Int(len(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?))?)), &(P::Int(4)))? && truthy(&(getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(4))?)) && le(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))?) {
let a3490 = slice(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::None, &P::Int(6))?;
let u3491 = unpack(&a3490.clone(), 6)?;
v_pl = u3491[0].clone();
v_pk = u3491[1].clone();
v_plv = u3491[2].clone();
v_ppos = u3491[3].clone();
v_pstack = u3491[4].clone();
v_ppg = u3491[5].clone();
v_f0 = { let mut __r: Option<P> = None;
'l3492: {
{ let mut it3493 = mkiter(&cget(&c_run)?)?; while let Some(x3494) = it3493.next() {
v_x__c597 = x3494;
if (!(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c597)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c597)?, "list")?), "note", None)?)))) {
{ __r = Some(rd(&v_x__c597)?); break 'l3492; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (!is_none(chk(&v_f0)?) && !is_none(&(m_get_s(chk(&v_f0)?, "page", None)?)) && !is_none(chk(&v_ppg)?) && gt(&(m_get_s(chk(&v_f0)?, "page", None)?), chk(&v_ppg)?)? && le(&(b_abs(&(sub(&(m_get_s(&({ let b3495x0 = m_get_s(chk(&v_f0)?, "pinfo", None)?; if !truthy(&b3495x0) { dict_from(vec![])? } else { b3495x0 } }), "left", Some(P::Int(0)))?), chk(&v_pl)?)?))?), &(P::Int(0)))? && contains(chk(&v_pstack)?, &(f__marker_kind(rd(&v_f0)?)?))? && { let c3496 = P::Int(0); let c3497 = sub(&(m_get(&(cget(&c_pos)?), &id_of(chk(&v_f0)?)?, Some(P::Int(-99)))?), chk(&v_ppos)?)?; if lt(&c3496, &c3497)? { let c3498 = P::Int(3); le(&c3497, &c3498)? } else { false } } && truthy(&({ let mut __r = true;
'l3499: {
{ let ra3502 = as_i(&add(chk(&v_ppos)?, &(P::Int(1)))?)?; let rb3503 = as_i(&getitem(&(cget(&c_pos)?), &id_of(chk(&v_f0)?)?)?)?; let rc3504 = as_i(&P::Int(1))?; if rc3504 == 0 { return err("range step"); } let mut it3500 = ra3502 - rc3504;
loop { it3500 += rc3504; if (rc3504 > 0 && it3500 >= rb3503) || (rc3504 < 0 && it3500 <= rb3503) { break; }
v_k___c598 = P::Int(it3500);
if !((eq(&(getitem_s(&(getitem(&(cget(&c_bl)?), &rd(&v_k___c598)?)?), "t")?), &(k(20)))? && truthy(&({ let mut __r = false;
'l3505: {
{ let mut it3506 = mkiter(&m_get_s(&(getitem(&(cget(&c_bl)?), &rd(&v_k___c598)?)?), "kids", Some(list(vec![])))?)?; while let Some(x3507) = it3506.next() {
v_x___c599 = x3507;
if eq(&(m_get_s(chk(&v_x___c599)?, "t", None)?), &(k(6)))? {
if truthy(&(m_rx(glr(255), 0, &{ let b3508x0 = m_get_s(chk(&v_x___c599)?, "text", Some(k(1)))?; if !truthy(&b3508x0) { k(1) } else { b3508x0 } })?)) { __r = true; break 'l3505; }
}
} }
}
P::Bool(__r) })))) { __r = false; break 'l3499; }
} }
}
P::Bool(__r) }))) {
v_stack = list(items(chk(&v_pstack)?)?);
let _ = k(364);
let _ = slice(&(m_get_s(chk(&v_f0)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "ptopcont")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?)) && gt(&(P::Int(len(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?))?)), &(P::Int(6)))? && truthy(&(getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(4))?)) && le(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))? && is_none(chk(&v_forced)?)) {
let a3509 = getitem(&(cget(&c_prevrun)?), &P::Int(0))?;
let u3510 = unpack(&a3509.clone(), 7)?;
v_pl = u3510[0].clone();
v_pk = u3510[1].clone();
v_plv = u3510[2].clone();
v_ppos = u3510[3].clone();
v__pst = u3510[4].clone();
v_ppg = u3510[5].clone();
v_ptxt = u3510[6].clone();
v_f0 = { let mut __r: Option<P> = None;
'l3511: {
{ let mut it3512 = mkiter(&cget(&c_run)?)?; while let Some(x3513) = it3512.next() {
v_x__c600 = x3513;
if (!(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c600)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c600)?, "list")?), "note", None)?)))) {
{ __r = Some(rd(&v_x__c600)?); break 'l3511; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (!is_none(chk(&v_f0)?) && gt(chk(&v_plv)?, &(P::Int(0)))? && !is_none(&(m_get_s(chk(&v_f0)?, "page", None)?)) && !is_none(chk(&v_ppg)?) && gt(&(m_get_s(chk(&v_f0)?, "page", None)?), chk(&v_ppg)?)? && eq(&(sub(&(m_get(&(cget(&c_pos)?), &id_of(chk(&v_f0)?)?, Some(P::Int(-99)))?), chk(&v_ppos)?)?), &(P::Int(2)))? && le(&(b_abs(&(sub(&(m_get_s(&({ let b3514x0 = m_get_s(chk(&v_f0)?, "pinfo", None)?; if !truthy(&b3514x0) { dict_from(vec![])? } else { b3514x0 } }), "left", Some(P::Int(0)))?), chk(&v_pl)?)?))?), &(P::Int(0)))? && eq(&(f__marker_kind(rd(&v_f0)?)?), chk(&v_pk)?)? && !(truthy(&(m_rx(glr(236), 1, &rd(&v_ptxt)?)?))) && eq(&(getitem_s(&(getitem(&(cget(&c_bl)?), &add(chk(&v_ppos)?, &(P::Int(1)))?)?), "t")?), &(k(6)))? && !(truthy(&(m_get_s(&(getitem(&(cget(&c_bl)?), &add(chk(&v_ppos)?, &(P::Int(1)))?)?), "list", None)?))) && eq(&(m_get_s(&(getitem(&(cget(&c_bl)?), &add(chk(&v_ppos)?, &(P::Int(1)))?)?), "role", Some(k(23)))?), &(k(23)))? && eq(&(m_get_s(&(getitem(&(cget(&c_bl)?), &add(chk(&v_ppos)?, &(P::Int(1)))?)?), "page", None)?), &(m_get_s(chk(&v_f0)?, "page", None)?))? && !(truthy(&(m_rx(glr(255), 0, &{ let b3515x0 = m_get_s(&(getitem(&(cget(&c_bl)?), &add(chk(&v_ppos)?, &(P::Int(1)))?)?), "text", Some(k(1)))?; if !truthy(&b3515x0) { k(1) } else { b3515x0 } })?)))) {
v_stack = list(items(chk(&v__pst)?)?);
let _ = k(365);
let _ = slice(&(m_get_s(chk(&v_f0)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "r151Acap")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && le(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))? && is_none(chk(&v_forced)?) && !(truthy(chk(&v_stack)?)) && truthy(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?)) && gt(&(P::Int(len(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?))?)), &(P::Int(4)))? && truthy(&(getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(4))?))) {
v__f0 = { let mut __r: Option<P> = None;
'l3516: {
{ let mut it3517 = mkiter(&cget(&c_run)?)?; while let Some(x3518) = it3517.next() {
v_x__c601 = x3518;
if (!(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c601)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c601)?, "list")?), "note", None)?)))) {
{ __r = Some(rd(&v_x__c601)?); break 'l3516; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (!is_none(chk(&v__f0)?) && gt(&(m_get(&(cget(&c_pos)?), &{ let b3519x0 = rd(&v__f0)?; if truthy(&b3519x0) { id_of(chk(&v__f0)?)? } else { b3519x0 } }, Some(P::Int(-1)))?), &(getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(3))?))? && truthy(&(m_startswith(&(f__marker_kind(rd(&v__f0)?)?), &k(337), true)?))) {
cset(&c__rk, f__doc_bullet_ranks(cget(&c_blocks)?)?);
v__ps0 = getitem(&(getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(4))?), &P::Int(0))?;
v__kf = f__marker_kind(rd(&v__f0)?)?;
v__btw = slice(&(cget(&c_bl)?), &add(&(getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(3))?), &(P::Int(1)))?, &getitem(&(cget(&c_pos)?), &id_of(chk(&v__f0)?)?)?)?;
v__capre = gl(237);
v__pairs = P::Int(0);
v__its2 = { let mut __o: Vec<P> = Vec::new();
'l3520: {
{ let mut it3521 = mkiter(&cget(&c_bl)?)?; while let Some(x3522) = it3521.next() {
v_x__c602 = x3522;
if (eq(&(getitem_s(chk(&v_x__c602)?, "t")?), &(k(6)))? && truthy(&(m_get_s(chk(&v_x__c602)?, "list", None)?)) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c602)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c602)?, "list")?), "note", None)?)))) {
__o.push(rd(&v_x__c602)?);
}
} }
}
list(__o) };
{ let mut it3523 = mkiter(&list(b_zip(vec![items(chk(&v__its2)?)?, items(&(slice(chk(&v__its2)?, &P::Int(1), &P::None)?))?])))?; while let Some(x3524) = it3523.next() {
let u3525 = unpack(&x3524, 2)?;
v__a = u3525[0].clone();
v__b = u3525[1].clone();
if (eq(&(f__marker_kind(rd(&v__a)?)?), chk(&v__ps0)?)? && eq(&(f__marker_kind(rd(&v__b)?)?), chk(&v__kf)?)?) {
v__pairs = iadd(&rd(&v__pairs)?, &P::Int(1))?;
}
} }
if (truthy(&(m_startswith(chk(&v__ps0)?, &k(337), true)?)) && eq(&(m_get(&(cget(&c__rk)?), &slice(chk(&v__ps0)?, &P::Int(2), &P::None)?, None)?), &(P::Int(0)))? && eq(&(m_get(&(cget(&c__rk)?), &slice(chk(&v__kf)?, &P::Int(2), &P::None)?, Some(P::Int(0)))?), &(P::Int(1)))? && ge(chk(&v__pairs)?, &(P::Int(2)))? && !eq(chk(&v__kf)?, chk(&v__ps0)?)? && le(&(P::Int(len(chk(&v__btw)?)?)), &(P::Int(12)))? && truthy(&({ let mut __r = false;
'l3526: {
{ let mut it3527 = mkiter(&rd(&v__btw)?)?; while let Some(x3528) = it3527.next() {
v_x__c603 = x3528;
if contains(&(k(366)), &(getitem_s(chk(&v_x__c603)?, "t")?))? { __r = true; break 'l3526; }
} }
}
P::Bool(__r) })) && truthy(&({ let mut __r = true;
'l3529: {
{ let mut it3530 = mkiter(&rd(&v__btw)?)?; while let Some(x3531) = it3530.next() {
v_x__c604 = x3531;
if !((!eq(&(getitem_s(chk(&v_x__c604)?, "t")?), &(k(6)))? || (!(truthy(&(m_strip(&({ let b3532x0 = m_get_s(chk(&v_x__c604)?, "text", None)?; if !truthy(&b3532x0) { k(1) } else { b3532x0 } }), 3)?))) && !(truthy(&(m_get_s(chk(&v_x__c604)?, "list", None)?)))) || (eq(&(m_get_s(chk(&v_x__c604)?, "role", None)?), &(k(161)))? && truthy(&(m_rx(chk(&v__capre)?, 0, &{ let b3533x0 = m_get_s(chk(&v_x__c604)?, "text", None)?; if !truthy(&b3533x0) { k(1) } else { b3533x0 } })?))) || truthy(&(m_rx(glr(270), 0, &{ let b3534x0 = m_get_s(chk(&v_x__c604)?, "text", None)?; if !truthy(&b3534x0) { k(1) } else { b3534x0 } })?)))) { __r = false; break 'l3529; }
} }
}
P::Bool(__r) }))) {
v_stack = { let mut __o: Vec<P> = Vec::new();
'l3535: {
{ let mut it3536 = mkiter(&list(b_sorted({ let mut __o: Vec<P> = Vec::new();
'l3538: {
{ let en3541 = dict_entries(&(cget(&c__rk)?))?; for (e3542k, e3542v) in en3541.into_iter() {
v_m___c606 = e3542k;
v_r___c606 = e3542v;
__o.push(tup(vec![add(&(k(337)), chk(&v_m___c606)?)?, rd(&v_r___c606)?]));
} }
}
__o }, Some(&{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_z = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem(&v_z, &P::Int(1))?)
})) }), false)?))?; while let Some(x3537) = it3536.next() {
let u3543 = unpack(&x3537, 2)?;
v_k___c606 = u3543[0].clone();
v_r___c606 = u3543[1].clone();
if lt(chk(&v_r___c606)?, &(getitem(&(cget(&c__rk)?), &slice(chk(&v__kf)?, &P::Int(2), &P::None)?)?))? {
__o.push(rd(&v_k___c606)?);
}
} }
}
list(__o) };
if (truthy(chk(&v_stack)?) && eq(&(getitem(chk(&v_stack)?, &P::Int(0))?), chk(&v__ps0)?)?) {
let _ = k(367);
let _ = slice(&(m_get_s(chk(&v__f0)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = meth(&(k(1)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l3544: {
{ let mut it3545 = mkiter(&rd(&v_stack)?)?; while let Some(x3546) = it3545.next() {
v_k___c607 = x3546;
__o.push(slice(chk(&v_k___c607)?, &P::Int(2), &P::None)?);
} }
}
list(__o) }], &[])?;
} else {
v_stack = list(vec![]);
}
}
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "r151Acap2")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && le(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))? && is_none(chk(&v_forced)?) && !(truthy(chk(&v_stack)?)) && truthy(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?)) && gt(&(P::Int(len(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?))?)), &(P::Int(4)))? && truthy(&(getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(4))?))) {
v__f0 = { let mut __r: Option<P> = None;
'l3547: {
{ let mut it3548 = mkiter(&cget(&c_run)?)?; while let Some(x3549) = it3548.next() {
v_x__c608 = x3549;
if (!(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c608)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c608)?, "list")?), "note", None)?)))) {
{ __r = Some(rd(&v_x__c608)?); break 'l3547; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if (!is_none(chk(&v__f0)?) && gt(&(m_get(&(cget(&c_pos)?), &id_of(chk(&v__f0)?)?, Some(P::Int(-1)))?), &(getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(3))?))? && truthy(&(m_startswith(&(f__marker_kind(rd(&v__f0)?)?), &k(337), true)?))) {
v__kf = f__marker_kind(rd(&v__f0)?)?;
cset(&c__vt, { let b3550x0 = m_get(&(cget(&c_kvotes)?), &rd(&v__kf)?, None)?; if !truthy(&b3550x0) { dict_from(vec![])? } else { b3550x0 } });
v__par = b_minmax({ let mut __o: Vec<P> = Vec::new();
'l3551: {
{ let mut it3552 = mkiter(&cget(&c__vt)?)?; while let Some(x3553) = it3552.next() {
v_k___c609 = x3553;
if !is_none(chk(&v_k___c609)?) {
__o.push(rd(&v_k___c609)?);
}
} }
}
__o }, Some(&{ let c__vt = c__vt.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k_ = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem(&(cget(&c__vt)?), &v_k_.clone())?)
})) }), Some(&P::None), true)?;
v__btw = slice(&(cget(&c_bl)?), &add(&(getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(3))?), &(P::Int(1)))?, &getitem(&(cget(&c_pos)?), &id_of(chk(&v__f0)?)?)?)?;
v__capre = gl(237);
v__ps = getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(4))?;
if (!is_none(chk(&v__par)?) && ge(&(getitem(&(cget(&c__vt)?), &rd(&v__par)?)?), &(P::Int(2)))? && eq(&(m_get(&(cget(&c__vt)?), &P::None, Some(P::Int(0)))?), &(P::Int(0)))? && contains(chk(&v__ps)?, chk(&v__par)?)? && !eq(chk(&v__kf)?, chk(&v__par)?)? && le(&(P::Int(len(chk(&v__btw)?)?)), &(P::Int(12)))? && !(truthy(&({ let mut __r = false;
'l3554: {
{ let mut it3555 = mkiter(&rd(&v__btw)?)?; while let Some(x3556) = it3555.next() {
v_x__c610 = x3556;
if (eq(&(getitem_s(chk(&v_x__c610)?, "t")?), &(k(20)))? && truthy(&({ let mut __r = false;
'l3557: {
{ let mut it3558 = mkiter(&m_get_s(chk(&v_x__c610)?, "kids", Some(list(vec![])))?)?; while let Some(x3559) = it3558.next() {
v_y__c611 = x3559;
if eq(&(m_get_s(chk(&v_y__c611)?, "t", None)?), &(k(6)))? {
if (eq(&(m_get_s(chk(&v_y__c611)?, "role", None)?), &(k(161)))? && !(truthy(&(m_rx(chk(&v__capre)?, 0, &{ let b3560x0 = m_get_s(chk(&v_y__c611)?, "text", None)?; if !truthy(&b3560x0) { k(1) } else { b3560x0 } })?)))) { __r = true; break 'l3557; }
}
} }
}
P::Bool(__r) }))) { __r = true; break 'l3554; }
} }
}
P::Bool(__r) }))) && truthy(&({ let mut __r = false;
'l3561: {
{ let mut it3562 = mkiter(&rd(&v__btw)?)?; while let Some(x3563) = it3562.next() {
v_x__c612 = x3563;
if contains(&(k(366)), &(getitem_s(chk(&v_x__c612)?, "t")?))? { __r = true; break 'l3561; }
} }
}
P::Bool(__r) })) && truthy(&({ let mut __r = true;
'l3564: {
{ let mut it3565 = mkiter(&rd(&v__btw)?)?; while let Some(x3566) = it3565.next() {
v_x__c613 = x3566;
if !((!eq(&(getitem_s(chk(&v_x__c613)?, "t")?), &(k(6)))? || (!(truthy(&(m_strip(&({ let b3567x0 = m_get_s(chk(&v_x__c613)?, "text", None)?; if !truthy(&b3567x0) { k(1) } else { b3567x0 } }), 3)?))) && !(truthy(&(m_get_s(chk(&v_x__c613)?, "list", None)?)))) || (eq(&(m_get_s(chk(&v_x__c613)?, "role", None)?), &(k(161)))? && truthy(&(m_rx(chk(&v__capre)?, 0, &{ let b3568x0 = m_get_s(chk(&v_x__c613)?, "text", None)?; if !truthy(&b3568x0) { k(1) } else { b3568x0 } })?))) || truthy(&(m_rx(glr(270), 0, &{ let b3569x0 = m_get_s(chk(&v_x__c613)?, "text", None)?; if !truthy(&b3569x0) { k(1) } else { b3569x0 } })?)))) { __r = false; break 'l3564; }
} }
}
P::Bool(__r) }))) {
v_stack = list(items(&(slice(chk(&v__ps)?, &P::None, &add(&(meth(chk(&v__ps)?, "index", &[rd(&v__par)?], &[])?), &(P::Int(1)))?)?))?);
let _ = k(368);
let _ = slice(&(m_get_s(chk(&v__f0)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = meth(&(k(1)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l3570: {
{ let mut it3571 = mkiter(&rd(&v_stack)?)?; while let Some(x3572) = it3571.next() {
v_k___c614 = x3572;
__o.push(slice(chk(&v_k___c614)?, &P::Int(2), &P::None)?);
} }
}
list(__o) }], &[])?;
}
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "sumnest")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && le(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))? && is_none(chk(&v_forced)?) && !(truthy(chk(&v_stack)?))) {
v_f0 = { let mut __r: Option<P> = None;
'l3573: {
{ let mut it3574 = mkiter(&cget(&c_run)?)?; while let Some(x3575) = it3574.next() {
v_x__c615 = x3575;
if (!(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c615)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c615)?, "list")?), "note", None)?)))) {
{ __r = Some(rd(&v_x__c615)?); break 'l3573; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
v_pb = if (!is_none(chk(&v_f0)?) && gt(&(m_get(&(cget(&c_pos)?), &id_of(chk(&v_f0)?)?, Some(P::Int(0)))?), &(P::Int(0)))?) { getitem(&(cget(&c_bl)?), &sub(&(getitem(&(cget(&c_pos)?), &id_of(chk(&v_f0)?)?)?), &(P::Int(1)))?)? } else { P::None };
if (!is_none(chk(&v_pb)?) && eq(&(getitem_s(chk(&v_pb)?, "t")?), &(k(20)))? && eq(&(P::Int(len(&({ let b3576x0 = m_get_s(chk(&v_pb)?, "kids", None)?; if !truthy(&b3576x0) { list(vec![]) } else { b3576x0 } }))?)), &(P::Int(1)))? && eq(&(getitem_s(&(getitem(&(getitem_s(chk(&v_pb)?, "kids")?), &P::Int(0))?), "t")?), &(k(6)))? && eq(&(m_get_s(&(getitem(&(getitem_s(chk(&v_pb)?, "kids")?), &P::Int(0))?), "role", Some(k(23)))?), &(k(23)))? && truthy(&(m_get_s(&(getitem(&(getitem_s(chk(&v_pb)?, "kids")?), &P::Int(0))?), "list", None)?)) && truthy(&(m_rx(glr(238), 0, &{ let b3577x0 = m_get_s(&(getitem(&(getitem_s(chk(&v_pb)?, "kids")?), &P::Int(0))?), "text", None)?; if !truthy(&b3577x0) { k(1) } else { b3577x0 } })?)) && !(truthy(&(m_get_s(&({ let b3578x0 = m_get_s(&(getitem(&(getitem_s(chk(&v_pb)?, "kids")?), &P::Int(0))?), "style", None)?; if !truthy(&b3578x0) { dict_from(vec![])? } else { b3578x0 } }), "bold", None)?))) && !eq(&(f__marker_kind(rd(&v_f0)?)?), &(k(369)))?) {
v_stack = list(vec![k(369)]);
let _ = k(370);
let _ = slice(&(m_get_s(chk(&v_f0)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "runtoprank")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && le(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))? && is_none(chk(&v_forced)?) && !(truthy(chk(&v_stack)?))) {
cset(&c__rk, f__doc_bullet_ranks(cget(&c_blocks)?)?);
v__its = { let mut __o: Vec<P> = Vec::new();
'l3579: {
{ let mut it3580 = mkiter(&cget(&c_run)?)?; while let Some(x3581) = it3580.next() {
v_x__c616 = x3581;
if (truthy(&(m_get_s(chk(&v_x__c616)?, "list", None)?)) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c616)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c616)?, "list")?), "note", None)?)))) {
__o.push(rd(&v_x__c616)?);
}
} }
}
list(__o) };
if truthy(chk(&v__its)?) {
v__k0 = f__marker_kind(getitem(chk(&v__its)?, &P::Int(0))?)?;
if (truthy(&(m_startswith(chk(&v__k0)?, &k(337), true)?)) && contains(&(cget(&c__rk)?), &(slice(chk(&v__k0)?, &P::Int(2), &P::None)?))?) {
v__hi = list(b_sorted(items(&({ let mut __o: Vec<P> = Vec::new();
'l3582: {
{ let mut it3583 = mkiter(&rd(&v__its)?)?; while let Some(x3584) = it3583.next() {
v_x__c617 = x3584;
if (truthy(&(m_startswith(&(f__marker_kind(rd(&v_x__c617)?)?), &k(337), true)?)) && contains(&(cget(&c__rk)?), &(slice(&(f__marker_kind(rd(&v_x__c617)?)?), &P::Int(2), &P::None)?))? && lt(&(getitem(&(cget(&c__rk)?), &slice(&(f__marker_kind(rd(&v_x__c617)?)?), &P::Int(2), &P::None)?)?), &(getitem(&(cget(&c__rk)?), &slice(chk(&v__k0)?, &P::Int(2), &P::None)?)?))?) {
__o.push(f__marker_kind(rd(&v_x__c617)?)?);
}
} }
}
set_from(__o)? }))?, Some(&{ let c__rk = c__rk.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k_ = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem(&(cget(&c__rk)?), &slice(&v_k_, &P::Int(2), &P::None)?)?)
})) }), false)?);
v__ps = if (truthy(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?)) && gt(&(P::Int(len(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?))?)), &(P::Int(4)))?) { getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(4))? } else { P::None };
v__hi = { let mut __o: Vec<P> = Vec::new();
'l3585: {
{ let mut it3586 = mkiter(&rd(&v__hi)?)?; while let Some(x3587) = it3586.next() {
v_k___c618 = x3587;
if (contains(&(k(371)), chk(&v_k___c618)?)? && truthy(chk(&v__ps)?) && eq(&(getitem(chk(&v__ps)?, &P::Int(0))?), chk(&v_k___c618)?)? && !(truthy(&({ let mut __r = false;
'l3588: {
{ let ra3591 = as_i(&add(&(getitem(&(getitem(&(cget(&c_prevrun)?), &P::Int(0))?), &P::Int(3))?), &(P::Int(1)))?)?; let rb3592 = as_i(&m_get(&(cget(&c_pos)?), &id_of(&(getitem(chk(&v__its)?, &P::Int(0))?))?, Some(P::Int(0)))?)?; let rc3593 = as_i(&P::Int(1))?; if rc3593 == 0 { return err("range step"); } let mut it3589 = ra3591 - rc3593;
loop { it3589 += rc3593; if (rc3593 > 0 && it3589 >= rb3592) || (rc3593 < 0 && it3589 <= rb3592) { break; }
v_j___c619 = P::Int(it3589);
if (eq(&(m_get_s(&(getitem(&(cget(&c_bl)?), &rd(&v_j___c619)?)?), "role", None)?), &(k(161)))? && eq(&(getitem(&({ let b3594x0 = m_rx(glr(255), 0, &{ let b3595x0 = m_get_s(&(getitem(&(cget(&c_bl)?), &rd(&v_j___c619)?)?), "text", None)?; if !truthy(&b3595x0) { k(1) } else { b3595x0 } })?; if !truthy(&b3594x0) { list(vec![P::None, k(1)]) } else { b3594x0 } }), &P::Int(1))?), &(slice(chk(&v_k___c618)?, &P::Int(2), &P::None)?))?) { __r = true; break 'l3588; }
} }
}
P::Bool(__r) })))) {
__o.push(rd(&v_k___c618)?);
}
} }
}
list(__o) };
if truthy(chk(&v__hi)?) {
v_stack = list(items(&(slice(chk(&v__hi)?, &P::None, &P::Int(1))?))?);
let _ = k(372);
let _ = slice(&(m_get_s(&(getitem(chk(&v__its)?, &P::Int(0))?), "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = getitem(chk(&v__hi)?, &P::Int(0))?;
}
}
}
}
if (truthy(&(P::Bool(hconv(&(P::None), "rankseed")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && le(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))? && is_none(chk(&v_forced)?) && !(truthy(chk(&v_stack)?))) {
cset(&c__rk, f__doc_bullet_ranks(cget(&c_blocks)?)?);
v__ks = list(vec![]);
{ let mut it3596 = mkiter(&cget(&c_run)?)?; while let Some(x3597) = it3596.next() {
v_x = x3597;
if (truthy(&(m_get_s(chk(&v_x)?, "list", None)?)) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x)?, "list")?), "note", None)?)))) {
v_k_ = f__marker_kind(rd(&v_x)?)?;
if !contains(chk(&v__ks)?, chk(&v_k_)?)? {
let _ = m_append(chk(&v__ks)?, rd(&v_k_)?)?;
}
}
} }
if (ge(&(P::Int(len(chk(&v__ks)?)?)), &(P::Int(2)))? && truthy(&({ let mut __r = true;
'l3598: {
{ let mut it3599 = mkiter(&rd(&v__ks)?)?; while let Some(x3600) = it3599.next() {
v_k___c620 = x3600;
if !((truthy(&(m_startswith(chk(&v_k___c620)?, &k(337), true)?)) && contains(&(cget(&c__rk)?), &(slice(chk(&v_k___c620)?, &P::Int(2), &P::None)?))?)) { __r = false; break 'l3598; }
} }
}
P::Bool(__r) }))) {
v__so = list(b_sorted(items(chk(&v__ks)?)?, Some(&{ let c__rk = c__rk.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_k_ = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(getitem(&(cget(&c__rk)?), &slice(&v_k_, &P::Int(2), &P::None)?)?)
})) }), false)?);
if (!eq(chk(&v__so)?, chk(&v__ks)?)? && !eq(&(getitem(chk(&v__so)?, &P::Int(0))?), &(getitem(chk(&v__ks)?, &P::Int(0))?))?) {
v_stack = list(items(chk(&v__so)?)?);
let _ = k(373);
let _ = slice(&(m_get_s(&(getitem(&(cget(&c_run)?), &P::Int(0))?), "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = meth(&(k(1)), "join", &[{ let mut __o: Vec<P> = Vec::new();
'l3601: {
{ let mut it3602 = mkiter(&rd(&v__so)?)?; while let Some(x3603) = it3602.next() {
v_k___c621 = x3603;
__o.push(slice(chk(&v_k___c621)?, &P::Int(2), &P::None)?);
} }
}
list(__o) }], &[])?;
}
}
}
{ let mut it3604 = mkiter(&cget(&c_run)?)?; while let Some(x3605) = it3604.next() {
v_b = x3605;
if truthy(&(m_get_s(&(m_get_s(chk(&v_b)?, "list", Some(dict_from(vec![])?))?), "explicit", None)?)) {
continue;
}
if truthy(&(m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "note", None)?)) {
let a3606 = b_minmax(vec![add(chk(&v_last_lv)?, &(P::Int(1)))?, P::Int(5)], None, None, false)?;
{ let __vv = a3606.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "list")?), "level", __vv)?; }
if truthy(&(m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "para", None)?)) {
delitem(chk(&v_b)?, &k(15))?;
}
continue;
}
if (truthy(chk(&v__npx)?) && truthy(&(m_get_s(chk(&v_b)?, "_nestpar", None)?)) && contains(chk(&v__lvdone)?, &(id_of(&(getitem(&(getitem_s(chk(&v_b)?, "_nestpar")?), &P::Int(0))?))?))?) {
v_lv = add(&(getitem(chk(&v__lvdone)?, &id_of(&(getitem(&(getitem_s(chk(&v_b)?, "_nestpar")?), &P::Int(0))?))?)?), &(getitem(&(getitem_s(chk(&v_b)?, "_nestpar")?), &P::Int(1))?))?;
let _ = k(374);
let _ = slice(&(m_get_s(chk(&v_b)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
} else {
if !is_none(chk(&v_forced)?) {
v_lv = rd(&v_forced)?;
} else {
if gt(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))? {
v__lf = m_get_s(&({ let b3607x0 = m_get_s(chk(&v_b)?, "pinfo", None)?; if !truthy(&b3607x0) { dict_from(vec![])? } else { b3607x0 } }), "left", Some(P::Int(0)))?;
v_lv = if (truthy(chk(&v__lmap)?) || contains(chk(&v_lefts)?, chk(&v__lf)?)?) { meth(chk(&v_lefts)?, "index", &[if truthy(chk(&v__lmap)?) { getitem(chk(&v__lmap)?, &rd(&v__lf)?)? } else { rd(&v__lf)? }], &[])? } else { b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l3608: {
{ let mut it3609 = mkiter(&rd(&v_lefts)?)?; while let Some(x3610) = it3609.next() {
v__v__c622 = x3610;
if lt(chk(&v__v__c622)?, chk(&v__lf)?)? {
__o.push(P::Int(1));
}
} }
}
__o }, None)? };
} else {
v_k = f__marker_kind(rd(&v_b)?)?;
v__first = P::Bool(is(chk(&v_b)?, &(getitem(&(cget(&c_run)?), &P::Int(0))?)));
if contains(chk(&v_stack)?, chk(&v_k)?)? {
v_lv = meth(chk(&v_stack)?, "index", &[rd(&v_k)?], &[])?;
del_slice(chk(&v_stack)?, &add(chk(&v_lv)?, &(P::Int(1)))?, &P::None)?;
} else {
let _ = m_append(chk(&v_stack)?, rd(&v_k)?)?;
v_lv = sub(&(P::Int(len(chk(&v_stack)?)?)), &(P::Int(1)))?;
}
if !(truthy(chk(&v__first)?)) {
v__d = meth(&(cget(&c_kvotes)?), "setdefault", &[rd(&v_k)?, dict_from(vec![])?], &[])?;
v__pk = if gt(chk(&v_lv)?, &(P::Int(0)))? { getitem(chk(&v_stack)?, &sub(chk(&v_lv)?, &(P::Int(1)))?)? } else { P::None };
let a3611 = add(&(m_get(chk(&v__d)?, &rd(&v__pk)?, Some(P::Int(0)))?), &(P::Int(1)))?;
{ let __vv = a3611.clone(); setitem(chk(&v__d)?, &rd(&v__pk)?, __vv)?; }
}
}
}
}
let a3612 = b_minmax(vec![rd(&v_lv)?, P::Int(5)], None, None, false)?;
{ let __vv = a3612.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "list")?), "level", __vv)?; }
let a3613 = rd(&v_lv)?;
{ let __vv = a3613.clone(); setitem(chk(&v__lvdone)?, &id_of(chk(&v_b)?)?, __vv)?; }
v_last_lv = b_minmax(vec![rd(&v_lv)?, P::Int(5)], None, None, false)?;
} }
if (truthy(&(P::Bool(hconv(&(P::None), "lstkidflat")?))) && (eq(&(getitem(glr(265), &P::Int(0))?), &(k(230)))? || (eq(&(getitem(glr(265), &P::Int(0))?), &(k(272)))? && truthy(&(P::Bool(hconv(&(P::None), "dlkidflat")?)))))) {
v__its = { let mut __o: Vec<P> = Vec::new();
'l3614: {
{ let mut it3615 = mkiter(&cget(&c_run)?)?; while let Some(x3616) = it3615.next() {
v_x__c623 = x3616;
if !is_none(&(m_get_s(chk(&v_x__c623)?, "list", None)?)) {
__o.push(rd(&v_x__c623)?);
}
} }
}
list(__o) };
v__ix = P::Int(0);
while lt(chk(&v__ix)?, &(P::Int(len(chk(&v__its)?)?)))? {
v_x0 = getitem(chk(&v__its)?, &rd(&v__ix)?)?;
v_l0 = getitem_s(chk(&v_x0)?, "list")?;
if (truthy(&(m_get_s(chk(&v_l0)?, "explicit", None)?)) || truthy(&(m_get_s(chk(&v_l0)?, "note", None)?)) || lt(&(m_get_s(chk(&v_l0)?, "level", Some(P::Int(0)))?), &(P::Int(1)))? || eq(chk(&v__ix)?, &(P::Int(0)))? || !eq(&(m_get_s(&(getitem_s(&(getitem(chk(&v__its)?, &sub(chk(&v__ix)?, &(P::Int(1)))?)?), "list")?), "level", Some(P::Int(0)))?), &(sub(&(getitem_s(chk(&v_l0)?, "level")?), &(P::Int(1)))?))? || !(truthy(&(m_get_s(&(getitem_s(&(getitem(chk(&v__its)?, &sub(chk(&v__ix)?, &(P::Int(1)))?)?), "list")?), "explicit", None)?)))) {
v__ix = iadd(&rd(&v__ix)?, &P::Int(1))?;
continue;
}
v_k0 = f__marker_kind(rd(&v_x0)?)?;
v__jx = add(chk(&v__ix)?, &(P::Int(1)))?;
v__g = list(vec![]);
while lt(chk(&v__jx)?, &(P::Int(len(chk(&v__its)?)?)))? {
v_y = getitem(chk(&v__its)?, &rd(&v__jx)?)?;
v_ly = getitem_s(chk(&v_y)?, "list")?;
if (truthy(&(m_get_s(chk(&v_ly)?, "explicit", None)?)) || truthy(&(m_get_s(chk(&v_ly)?, "note", None)?)) || !eq(&(f__marker_kind(rd(&v_y)?)?), chk(&v_k0)?)? || ge(&(m_get_s(chk(&v_ly)?, "level", Some(P::Int(0)))?), &(getitem_s(chk(&v_l0)?, "level")?))? || ge(&(m_get_s(&({ let b3617x0 = m_get_s(chk(&v_y)?, "pinfo", None)?; if !truthy(&b3617x0) { dict_from(vec![])? } else { b3617x0 } }), "left", Some(P::Int(0)))?), &(m_get_s(&({ let b3618x0 = m_get_s(chk(&v_x0)?, "pinfo", None)?; if !truthy(&b3618x0) { dict_from(vec![])? } else { b3618x0 } }), "left", Some(P::Int(0)))?))?) {
break;
}
let _ = m_append(chk(&v__g)?, rd(&v_y)?)?;
v__jx = iadd(&rd(&v__jx)?, &P::Int(1))?;
}
{ let mut it3619 = mkiter(&rd(&v__g)?)?; while let Some(x3620) = it3619.next() {
v_y = x3620;
let _ = k(375);
let _ = slice(&(m_get_s(chk(&v_y)?, "text", Some(k(1)))?), &P::None, &P::Int(40))?;
let _ = m_get_s(&(getitem_s(chk(&v_y)?, "list")?), "level", Some(P::Int(0)))?;
let _ = getitem_s(chk(&v_l0)?, "level")?;
let a3621 = getitem_s(chk(&v_l0)?, "level")?;
{ let __vv = a3621.clone(); setitem_s(&(getitem_s(chk(&v_y)?, "list")?), "level", __vv)?; }
} }
v__ix = b_minmax(vec![rd(&v__jx)?, add(chk(&v__ix)?, &(P::Int(1)))?], None, None, true)?;
}
}
v__li = { let mut __r: Option<P> = None;
'l3622: {
{ let mut it3623 = mkiter(&list({ let mut v = items(&(cget(&c_run)?))?; v.reverse(); v }))?; while let Some(x3624) = it3623.next() {
v_x__c624 = x3624;
if (contains(chk(&v_x__c624)?, &(k(15)))? && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c624)?, "list")?), "explicit", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_x__c624)?, "list")?), "note", None)?))) && contains(&(cget(&c_pos)?), &(id_of(chk(&v_x__c624)?)?))?) {
{ __r = Some(rd(&v_x__c624)?); break 'l3622; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
let a3626 = if !is_none(chk(&v__li)?) { tup(vec![m_get_s(&({ let b3625x0 = m_get_s(chk(&v__li)?, "pinfo", None)?; if !truthy(&b3625x0) { dict_from(vec![])? } else { b3625x0 } }), "left", Some(P::Int(0)))?, f__marker_kind(rd(&v__li)?)?, getitem_s(&(getitem_s(chk(&v__li)?, "list")?), "level")?, getitem(&(cget(&c_pos)?), &id_of(chk(&v__li)?)?)?, if (le(&(P::Int(len(chk(&v_lefts)?)?)), &(P::Int(1)))? && is_none(chk(&v_forced)?)) { list(items(chk(&v_stack)?)?) } else { P::None }, m_get_s(chk(&v__li)?, "page", None)?, m_get_s(chk(&v__li)?, "text", Some(k(1)))?]) } else { P::None };
{ let __vv = a3626.clone(); setitem(&(cget(&c_prevrun)?), &P::Int(0), __vv)?; }
let _ = meth(&(cget(&c_run)?), "clear", &[], &[])?;
Ok(P::None)
})) };
let a3627 = tup(vec![list(vec![]), list(vec![]), P::Int(1), P::Int(-99)]);
let u3628 = unpack(&a3627.clone(), 4)?;
v_chains = u3628[0].clone();
v_cur = u3628[1].clone();
v_nxt = u3628[2].clone();
v_last = u3628[3].clone();
{ let mut it3629 = mkiter(&cget(&c_bl)?)?; let mut cn3631: i64 = 0; while let Some(x3630) = it3629.next() {
v_ix = P::Int(cn3631);
v_b = x3630;
cn3631 += 1;
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?)))) {
v_m = m_rx(glr(263), 0, &m_get_s(chk(&v_b)?, "text", Some(k(1)))?)?;
if !(truthy(chk(&v_m)?)) {
continue;
}
if (truthy(&(m_get_s(chk(&v_b)?, "in_diagram", None)?)) && truthy(&(P::Bool(hconv(&(P::None), "numseqdgm")?)))) {
continue;
}
v_n = b_int(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?;
if (truthy(chk(&v_cur)?) && eq(chk(&v_n)?, chk(&v_nxt)?)? && le(&(sub(chk(&v_ix)?, chk(&v_last)?)?), &(P::Int(4)))?) {
let _ = m_append(chk(&v_cur)?, rd(&v_b)?)?;
let a3632 = tup(vec![add(chk(&v_nxt)?, &(P::Int(1)))?, rd(&v_ix)?]);
let u3633 = unpack(&a3632.clone(), 2)?;
v_nxt = u3633[0].clone();
v_last = u3633[1].clone();
} else {
if eq(chk(&v_n)?, &(P::Int(1)))? {
let _ = m_append(chk(&v_chains)?, rd(&v_cur)?)?;
let a3634 = tup(vec![list(vec![rd(&v_b)?]), P::Int(2), rd(&v_ix)?]);
let u3635 = unpack(&a3634.clone(), 3)?;
v_cur = u3635[0].clone();
v_nxt = u3635[1].clone();
v_last = u3635[2].clone();
}
}
}
} }
let _ = m_append(chk(&v_chains)?, rd(&v_cur)?)?;
if truthy(&(P::Bool(hconv(&(P::None), "numseq")?))) {
{ let mut it3636 = mkiter(&rd(&v_chains)?)?; while let Some(x3637) = it3636.next() {
v_ch = x3637;
if (truthy(&(P::Bool(hconv(&(P::None), "numseqlong")?))) && ge(&(P::Int(len(chk(&v_ch)?)?)), &(P::Int(3)))?) {
v_ls = list(b_sorted({ let mut __o: Vec<P> = Vec::new();
'l3638: {
{ let mut it3639 = mkiter(&rd(&v_ch)?)?; while let Some(x3640) = it3639.next() {
v_b__c625 = x3640;
__o.push(P::Int(len(&(m_get_s(chk(&v_b__c625)?, "text", Some(k(1)))?))?));
} }
}
__o }, None, false)?);
v_nsent = b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l3641: {
{ let mut it3642 = mkiter(&rd(&v_ch)?)?; while let Some(x3643) = it3642.next() {
v_b__c626 = x3643;
if truthy(&(m_rx(glr(239), 1, &m_get_s(chk(&v_b__c626)?, "text", Some(k(1)))?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?;
if (gt(&(getitem(chk(&v_ls)?, &floordiv(&(P::Int(len(chk(&v_ls)?)?)), &(P::Int(2)))?)?), &(P::Int(100)))? && ge(&(mul(chk(&v_nsent)?, &(P::Int(2)))?), &(P::Int(len(chk(&v_ch)?)?)))?) {
let _ = k(376);
let _ = m_get_s(&(getitem(chk(&v_ch)?, &P::Int(0))?), "text", Some(k(1)))?;
continue;
}
}
if (ge(&(P::Int(len(chk(&v_ch)?)?)), &(P::Int(3)))? && lt(&(mul(&(b_sum(&{ let mut __o: Vec<P> = Vec::new();
'l3644: {
{ let mut it3645 = mkiter(&rd(&v_ch)?)?; while let Some(x3646) = it3645.next() {
v_b__c627 = x3646;
if truthy(&(m_rx(glr(240), 0, &m_get_s(chk(&v_b__c627)?, "text", Some(k(1)))?)?)) {
__o.push(P::Int(1));
}
} }
}
__o }, None)?), &(P::Int(2)))?), &(P::Int(len(chk(&v_ch)?)?)))?) {
{ let mut it3647 = mkiter(&rd(&v_ch)?)?; while let Some(x3648) = it3647.next() {
v_b = x3648;
let a3649 = dict_from(vec![(k(44), P::Int(0)), (k(45), P::Bool(false)), (k(46), k(17)), (k(259), P::Bool(false))])?;
{ let __vv = a3649.clone(); setitem_s(chk(&v_b)?, "list", __vv)?; }
let _ = k(377);
let _ = getitem_s(chk(&v_b)?, "text")?;
let _ = k(17);
} }
}
} }
}
v_arab_ids = set_from(vec![])?;
if truthy(&(P::Bool(hconv(&(P::None), "arabenum")?))) {
v_arx = gl(241);
v_idx = { let mut __o: Vec<P> = Vec::new();
'l3650: {
{ let mut it3651 = mkiter(&cget(&c_bl)?)?; let mut cn3653: i64 = 0; while let Some(x3652) = it3651.next() {
v_k__c628 = P::Int(cn3653);
v_x__c628 = x3652;
cn3653 += 1;
if (eq(&(getitem_s(chk(&v_x__c628)?, "t")?), &(k(6)))? && eq(&(m_get_s(chk(&v_x__c628)?, "role", Some(k(23)))?), &(k(23)))? && !(truthy(&(m_get_s(chk(&v_x__c628)?, "list", None)?))) && truthy(&(m_rx(chk(&v_arx)?, 0, &m_get_s(chk(&v_x__c628)?, "text", Some(k(1)))?)?))) {
__o.push(rd(&v_k__c628)?);
}
} }
}
list(__o) };
{ let mut it3654 = mkiter(&rd(&v_idx)?)?; let mut cn3656: i64 = 0; while let Some(x3655) = it3654.next() {
v_u = P::Int(cn3656);
v_k = x3655;
cn3656 += 1;
if ((truthy(chk(&v_u)?) && le(&(sub(chk(&v_k)?, &(getitem(chk(&v_idx)?, &sub(chk(&v_u)?, &(P::Int(1)))?)?))?), &(P::Int(2)))?) || (lt(&(add(chk(&v_u)?, &(P::Int(1)))?), &(P::Int(len(chk(&v_idx)?)?)))? && le(&(sub(&(getitem(chk(&v_idx)?, &add(chk(&v_u)?, &(P::Int(1)))?)?), chk(&v_k)?)?), &(P::Int(2)))?)) {
let _ = meth(chk(&v_arab_ids)?, "add", &[id_of(&(getitem(&(cget(&c_bl)?), &rd(&v_k)?)?))?], &[])?;
}
} }
}
v_drop = set_from(vec![])?;
{ let mut it3657 = mkiter(&cget(&c_bl)?)?; while let Some(x3658) = it3657.next() {
v_b = x3658;
if (truthy(&(m_get_s(chk(&v_b)?, "flatnote", None)?)) && truthy(&(cget(&c_run)?)) && (truthy(&(P::Bool(hconv(&(P::None), "pptxnestnote")?))) || truthy(&(P::Bool(hconv(&(P::None), "pptnestnote")?))))) {
continue;
}
if truthy(&(m_get_s(chk(&v_b)?, "plain_line", None)?)) {
let _ = call(&rd(&v_close)?, &[])?;
continue;
}
if (eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? && eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))?) {
v_txt = m_get_s(chk(&v_b)?, "text", Some(k(1)))?;
if (truthy(&(cget(&c_run)?)) && !(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && truthy(&(P::Bool(hconv(&(P::None), "listcont")?))) && truthy(&(m_rx(glr(242), 0, &rd(&v_txt)?)?)) && !contains(&(k(378)), &(getitem(glr(265), &P::Int(0))?))? && !(truthy(&(m_rx(glr(243), 0, &rd(&v_txt)?)?))) && !(truthy(&(m_get_s(&(m_get_s(&(getitem(&(cget(&c_run)?), &P::Int(-1))?), "list", Some(dict_from(vec![])?))?), "note", None)?))) && !(truthy(&(m_rx(glr(255), 0, &rd(&v_txt)?)?))) && !(truthy(&(m_rx(glr(258), 0, &rd(&v_txt)?)?))) && !(contains(&(s("docx doc odt rtf")), &(getitem(glr(265), &P::Int(0))?))? && truthy(&(m_get_s(&(m_get_s(&(getitem(&(cget(&c_run)?), &P::Int(-1))?), "list", Some(dict_from(vec![])?))?), "explicit", None)?)) && !(truthy(&(m_get_s(&(m_get_s(chk(&v_b)?, "pinfo", Some(dict_from(vec![])?))?), "left", None)?))))) {
v_prev = getitem(&(cget(&c_run)?), &P::Int(-1))?;
v_pt = m_strip(&(m_get_s(chk(&v_prev)?, "text", Some(k(1)))?), 2)?;
if (truthy(chk(&v_pt)?) && gt(&(P::Int(len(chk(&v_pt)?)?)), &(P::Int(12)))? && truthy(&(m_rx(glr(244), 1, &rd(&v_pt)?)?)) && !(truthy(&(m_get_s(chk(&v_prev)?, "links", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "links", None)?)))) {
let a3659 = add(&(add(chk(&v_pt)?, &(k(0)))?), &(m_strip(chk(&v_txt)?, 3)?))?;
{ let __vv = a3659.clone(); setitem_s(chk(&v_prev)?, "text", __vv)?; }
let _ = meth(chk(&v_drop)?, "add", &[id_of(chk(&v_b)?)?], &[])?;
let _ = k(379);
let _ = slice(chk(&v_txt)?, &P::None, &P::Int(40))?;
continue;
}
}
if (!(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && truthy(&(P::Bool(hconv(&(P::None), "puarule")?))) && truthy(&(m_rx(glr(245), 2, &rd(&v_txt)?)?))) {
let a3660 = k(380);
{ let __vv = a3660.clone(); setitem_s(chk(&v_b)?, "role", __vv)?; }
let _ = k(381);
let _ = slice(chk(&v_txt)?, &P::None, &P::Int(8))?;
let _ = call(&rd(&v_close)?, &[])?;
continue;
}
if (truthy(&(m_get_s(chk(&v_b)?, "list", None)?)) && truthy(&(P::Bool(hconv(&(P::None), "dashsublist")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))? && !(truthy(&(m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "ordered", None)?))) && !(truthy(&(m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "note", None)?))) && contains(&(k(382)), &(slice(&({ let b3661x0 = m_get_s(&(getitem_s(chk(&v_b)?, "list")?), "marker", None)?; if !truthy(&b3661x0) { k(1) } else { b3661x0 } }), &P::None, &P::Int(1))?))? && truthy(&(m_rx(glr(269), 0, &meth(chk(&v_txt)?, "replace", &[k(5), k(0)], &[])?)?))) {
delitem(chk(&v_b)?, &k(15))?;
let a3662 = P::Bool(true);
{ let __vv = a3662.clone(); setitem_s(chk(&v_b)?, "dashsub", __vv)?; }
let a3663 = meth(chk(&v_txt)?, "replace", &[k(5), k(0)], &[])?;
{ let __vv = a3663.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let _ = k(383);
let _ = rd(&v_txt)?;
}
if (!(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && truthy(&(m_rx(glr(270), 0, &rd(&v_txt)?)?))) {
let _ = k(384);
let _ = rd(&v_txt)?;
v_nn = { let b3664x0 = cget(&c_run)?; if truthy(&b3664x0) { let b3664x1 = P::Bool(hconv(&(P::None), "notenest")?); if truthy(&b3664x1) { let b3664x2 = P::Bool(contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?); if truthy(&b3664x2) { let b3664x3 = m_rx(glr(350), 0, &rd(&v_txt)?)?; if truthy(&b3664x3) { f__note_after_item(cget(&c_bl)?, rd(&v_b)?, P::Bool(false))? } else { b3664x3 } } else { b3664x2 } } else { b3664x1 } } else { b3664x0 } };
v_pn = { let b3665x0 = P::Bool(!(truthy(chk(&v_nn)?))); if truthy(&b3665x0) { let b3665x1 = P::Bool(hconv(&(P::None), "notenest")?); if truthy(&b3665x1) { let b3665x2 = P::Bool(contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?); if truthy(&b3665x2) { f__note_after_item(cget(&c_bl)?, rd(&v_b)?, P::Bool(true))? } else { b3665x2 } } else { b3665x1 } } else { b3665x0 } };
if ((truthy(chk(&v_nn)?) || (truthy(&(cget(&c_run)?)) && truthy(&(P::Bool(hconv(&(P::None), "notelist")?))) && truthy(&(f__note_between(cget(&c_bl)?, rd(&v_b)?)?)) && !(truthy(chk(&v_pn)?)))) && !(truthy(&(m_get_s(chk(&v_b)?, "flatnote", None)?)))) {
let a3666 = dict_from(vec![(k(44), P::Int(0)), (k(45), P::Bool(false)), (k(46), k(385)), (k(259), P::Bool(false)), (k(8), P::Bool(true))])?;
{ let __vv = a3666.clone(); setitem_s(chk(&v_b)?, "list", __vv)?; }
if (truthy(&(P::Bool(hconv(&(P::None), "notelist_hwp")?))) && eq(&(getitem(glr(265), &P::Int(0))?), &(k(119)))? && !(truthy(chk(&v_nn)?))) {
let a3667 = P::Bool(true);
{ let __vv = a3667.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "list")?), "para", __vv)?; }
}
if truthy(chk(&v_nn)?) {
let a3668 = P::Bool(true);
{ let __vv = a3668.clone(); setitem_s(&(getitem_s(chk(&v_b)?, "list")?), "nest", __vv)?; }
let _ = k(386);
let _ = slice(chk(&v_txt)?, &P::None, &P::Int(40))?;
}
let _ = m_append(&(cget(&c_run)?), rd(&v_b)?)?;
continue;
}
} else {
if (!(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && truthy(&(P::Bool(hconv(&(P::None), "dashsub")?))) && truthy(&(m_rx(glr(269), 0, &rd(&v_txt)?)?))) {
let a3669 = P::Bool(true);
{ let __vv = a3669.clone(); setitem_s(chk(&v_b)?, "dashsub", __vv)?; }
let _ = k(387);
let _ = rd(&v_txt)?;
} else {
if (!(truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) && !(truthy(&(m_get_s(chk(&v_b)?, "mail_nolist", None)?))) && !((truthy(&(m_get_s(chk(&v_b)?, "dashsub", None)?)) && truthy(&(P::Bool(hconv(&(P::None), "dashsublist")?)))))) {
v_m = m_rx(glr(255), 0, &rd(&v_txt)?)?;
if (truthy(chk(&v_m)?) && contains(&(k(360)), &(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))? && eq(&(getitem(glr(265), &P::Int(0))?), &(k(122)))? && truthy(&(P::Bool(hconv(&(P::None), "epubdash")?))) && !(truthy(&(f__dash_ok(cget(&c_bl)?, rd(&v_b)?)?)))) {
v_m = P::None;
}
if (!(truthy(chk(&v_m)?)) && truthy(&(P::Bool(hconv(&(P::None), "glyphbu")?))) && contains(&(k(29)), &(getitem(glr(265), &P::Int(0))?))?) {
v_m = m_rx(glr(257), 0, &rd(&v_txt)?)?;
if (!(truthy(chk(&v_m)?)) && truthy(&(cget(&c_run)?)) && truthy(&(P::Bool(hconv(&(P::None), "arrowbu")?)))) {
v_m = meth(&rx_cached(as_s(&modulo(&(k(388)), &(if truthy(&(P::Bool(hconv(&(P::None), "hookbu")?))) { k(389) } else { k(1) }))?)?, 0)?, "match", &vec![rd(&v_txt)?], &[])?;
if truthy(chk(&v_m)?) {
let _ = k(390);
let _ = slice(chk(&v_txt)?, &P::None, &P::Int(40))?;
}
}
if (truthy(chk(&v_m)?) && ge(&(meth(chk(&v_txt)?, "count", &[m_group1(chk(&v_m)?, Some(&P::Int(1)))?], &[])?), &(P::Int(2)))?) {
v_m = P::None;
}
}
v_e = m_rx(glr(258), 0, &rd(&v_txt)?)?;
if (!(truthy(chk(&v_m)?)) && !(truthy(chk(&v_e)?)) && contains(chk(&v_arab_ids)?, &(id_of(chk(&v_b)?)?))?) {
let a3670 = dict_from(vec![(k(44), P::Int(0)), (k(45), P::Bool(false)), (k(46), k(391)), (k(259), P::Bool(false))])?;
{ let __vv = a3670.clone(); setitem_s(chk(&v_b)?, "list", __vv)?; }
let _ = k(392);
let _ = slice(chk(&v_txt)?, &P::None, &P::Int(40))?;
let _ = m_append(&(cget(&c_run)?), rd(&v_b)?)?;
continue;
}
if (truthy(chk(&v_m)?) && gt(&(P::Int(len(chk(&v_txt)?)?)), &(P::Int(len(&(m_group1(chk(&v_m)?, Some(&P::Int(0)))?))?)))?) {
let a3671 = dict_from(vec![(k(44), P::Int(0)), (k(45), P::Bool(false)), (k(46), m_group1(chk(&v_m)?, Some(&P::Int(1)))?), (k(259), P::Bool(false))])?;
{ let __vv = a3671.clone(); setitem_s(chk(&v_b)?, "list", __vv)?; }
let _ = k(393);
let _ = rd(&v_txt)?;
let _ = P::Bool(false);
let _ = m_group1(chk(&v_m)?, Some(&P::Int(1)))?;
} else {
if (truthy(chk(&v_e)?) && gt(&(P::Int(len(chk(&v_txt)?)?)), &(P::Int(len(&(m_group1(chk(&v_e)?, Some(&P::Int(0)))?))?)))?) {
let a3672 = dict_from(vec![(k(44), P::Int(0)), (k(45), P::Bool(true)), (k(46), m_group1(chk(&v_e)?, Some(&P::Int(1)))?)])?;
{ let __vv = a3672.clone(); setitem_s(chk(&v_b)?, "list", __vv)?; }
let _ = k(393);
let _ = rd(&v_txt)?;
let _ = P::Bool(true);
let _ = m_group1(chk(&v_e)?, Some(&P::Int(1)))?;
}
}
}
}
}
if truthy(&(m_get_s(chk(&v_b)?, "list", None)?)) {
let _ = m_append(&(cget(&c_run)?), rd(&v_b)?)?;
continue;
}
}
let _ = call(&rd(&v_close)?, &[])?;
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(20)))? {
let _ = call(&cget(&c_walk)?, &[getitem_s(chk(&v_b)?, "kids")?])?;
} else {
if eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(21)))? {
{ let mut it3673 = mkiter(&getitem_s(chk(&v_b)?, "rows")?)?; while let Some(x3674) = it3673.next() {
v_row = x3674;
{ let mut it3675 = mkiter(&rd(&v_row)?)?; while let Some(x3676) = it3675.next() {
v_c = x3676;
let _ = call(&cget(&c_walk)?, &[getitem_s(chk(&v_c)?, "kids")?])?;
} }
} }
}
}
} }
let _ = call(&rd(&v_close)?, &[])?;
if truthy(chk(&v_drop)?) {
let a3680 = { let mut __o: Vec<P> = Vec::new();
'l3677: {
{ let mut it3678 = mkiter(&cget(&c_bl)?)?; while let Some(x3679) = it3678.next() {
v_x__c629 = x3679;
if !contains(chk(&v_drop)?, &(id_of(chk(&v_x__c629)?)?))? {
__o.push(rd(&v_x__c629)?);
}
} }
}
list(__o) };
set_slice(&(cget(&c_bl)?), &P::None, &P::None, &a3680.clone())?;
}
if ((eq(&(getitem(glr(265), &P::Int(0))?), &(k(230)))? || (eq(&(getitem(glr(265), &P::Int(0))?), &(k(272)))? && truthy(&(P::Bool(hconv(&(P::None), "dltypparent")?))))) && truthy(&(P::Bool(hconv(&(P::None), "typparent")?)))) {
let _ = f__typparent(cget(&c_bl)?)?;
}
Ok(P::None)
})) });
let _ = call(&cget(&c_walk)?, &[cget(&c_blocks)?])?;
Ok(P::None)
}

pub fn f__captions(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_i = P::Unb;
let mut v_j__c630 = P::Unb;
let mut v_nb = P::Unb;
let mut v_x__c631 = P::Unb;
{ let mut it3681 = mkiter(&v_blocks.clone())?; let mut cn3683: i64 = 0; while let Some(x3682) = it3681.next() {
v_i = P::Int(cn3683);
v_b = x3682;
cn3683 += 1;
if (!eq(&(getitem_s(chk(&v_b)?, "t")?), &(k(6)))? || !contains(&(k(394)), &(m_get_s(chk(&v_b)?, "role", Some(k(23)))?))? || truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) {
continue;
}
if (!(truthy(&(m_rx(glr(271), 0, &m_get_s(chk(&v_b)?, "text", Some(k(1)))?)?))) || gt(&(P::Int(len(&(getitem_s(chk(&v_b)?, "text")?))?)), &(P::Int(150)))?) {
continue;
}
if (truthy(&(m_get_s(chk(&v_b)?, "_banner", None)?)) && truthy(&(P::Bool(hconv(&(P::None), "tabpart")?)))) {
continue;
}
v_nb = { let mut __o: Vec<P> = Vec::new();
'l3684: {
{ let mut it3685 = mkiter(&tup(vec![sub(chk(&v_i)?, &(P::Int(1)))?, add(chk(&v_i)?, &(P::Int(1)))?]))?; while let Some(x3686) = it3685.next() {
v_j__c630 = x3686;
if { let c3687 = P::Int(0); let c3688 = rd(&v_j__c630)?; if le(&c3687, &c3688)? { let c3689 = P::Int(len(&v_blocks)?); lt(&c3688, &c3689)? } else { false } } {
__o.push(getitem(&v_blocks, &rd(&v_j__c630)?)?);
}
} }
}
list(__o) };
if truthy(&({ let mut __r = false;
'l3690: {
{ let mut it3691 = mkiter(&rd(&v_nb)?)?; while let Some(x3692) = it3691.next() {
v_x__c631 = x3692;
if contains(&(k(268)), &(getitem_s(chk(&v_x__c631)?, "t")?))? { __r = true; break 'l3690; }
} }
}
P::Bool(__r) })) {
let a3693 = k(138);
{ let __vv = a3693.clone(); setitem_s(chk(&v_b)?, "role", __vv)?; }
let _ = k(395);
let _ = getitem_s(chk(&v_b)?, "text")?;
}
} }
Ok(P::None)
}

pub fn f__blocks_lists(mut v_bl: P) -> R<P> {
let mut v_b = P::Unb;
let mut __out: Vec<P> = Vec::new();
__out.push(v_bl.clone());
{ let mut it3694 = mkiter(&v_bl.clone())?; while let Some(x3695) = it3694.next() {
v_b = x3695;
if eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(20)))? {
__out.extend(items(&f__blocks_lists(m_get_s(chk(&v_b)?, "kids", Some(list(vec![])))?)?)?);
}
} }
return Ok(list(__out));
}

pub fn f_resolve_markfn(mut v_blocks: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_bl = P::Unb;
let mut v_k = P::Unb;
let mut v_m = P::Unb;
let c_mk = Rc::new(RefCell::new(P::Unb));
let mut v_pages = P::Unb;
let mut v_pg = P::Unb;
let mut v_r = P::Unb;
let mut v_r__c632 = P::Unb;
let mut v_ref = P::Unb;
let mut v_refs = P::Unb;
let mut v_seq = P::Unb;
let mut v_t = P::Unb;
let mut v_used = P::Unb;
v_pages = dict_from(vec![])?;
{ let mut it3696 = mkiter(&f__blocks_lists(v_blocks.clone())?)?; while let Some(x3697) = it3696.next() {
v_bl = x3697;
{ let mut it3698 = mkiter(&rd(&v_bl)?)?; while let Some(x3699) = it3698.next() {
v_b = x3699;
if eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(6)))? {
let _ = m_append(&(meth(chk(&v_pages)?, "setdefault", &[m_get_s(chk(&v_b)?, "page", None)?, list(vec![])], &[])?), rd(&v_b)?)?;
}
} }
} }
{ let en3702 = dict_entries(chk(&v_pages)?)?; for (e3703k, e3703v) in en3702.into_iter() {
v_pg = e3703k;
v_seq = e3703v;
v_refs = dict_from(vec![])?;
{ let mut it3704 = mkiter(&rd(&v_seq)?)?; let mut cn3706: i64 = 0; while let Some(x3705) = it3704.next() {
v_k = P::Int(cn3706);
v_b = x3705;
cn3706 += 1;
v_t = { let b3707x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b3707x0) { k(1) } else { b3707x0 } };
if (truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)) || !eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? || truthy(&(m_get_s(chk(&v_b)?, "list", None)?))) {
continue;
}
{ let mut it3708 = mkiter(&meth(glr(354), "finditer", &[rd(&v_t)?], &[])?)?; while let Some(x3709) = it3708.next() {
v_m = x3709;
if truthy(&(m_strip(&(slice(chk(&v_t)?, &P::None, &meth(chk(&v_m)?, "start", &[], &[])?)?), 3)?)) {
let _ = m_append(&(meth(chk(&v_refs)?, "setdefault", &[m_group1(chk(&v_m)?, Some(&P::Int(1)))?, list(vec![])], &[])?), rd(&v_k)?)?;
}
} }
} }
v_used = set_from(vec![])?;
{ let mut it3710 = mkiter(&rd(&v_seq)?)?; let mut cn3712: i64 = 0; while let Some(x3711) = it3710.next() {
v_k = P::Int(cn3712);
v_b = x3711;
cn3712 += 1;
v_t = { let b3713x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b3713x0) { k(1) } else { b3713x0 } };
v_m = meth(&rx_cached(as_s(&add(&(add(&(k(396)), &(bound(glr(354), "pattern")))?), &(k(397)))?)?, 0)?, "match", &vec![rd(&v_t)?], &[])?;
if (!(truthy(chk(&v_m)?)) || truthy(&(m_get_s(chk(&v_b)?, "outline", None)?)) || !eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))?) {
continue;
}
cset(&c_mk, m_group1(chk(&v_m)?, Some(&P::Int(1)))?);
v_ref = { let mut __r: Option<P> = None;
'l3714: {
{ let mut it3715 = mkiter(&m_get(chk(&v_refs)?, &cget(&c_mk)?, Some(list(vec![])))?)?; while let Some(x3716) = it3715.next() {
v_r__c632 = x3716;
if (lt(chk(&v_r__c632)?, chk(&v_k)?)? && !contains(chk(&v_used)?, &(tup(vec![rd(&v_r__c632)?, cget(&c_mk)?])))?) {
{ __r = Some(rd(&v_r__c632)?); break 'l3714; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if is_none(chk(&v_ref)?) {
continue;
}
let _ = meth(chk(&v_used)?, "add", &[tup(vec![rd(&v_ref)?, cget(&c_mk)?])], &[])?;
let a3717 = modulo(&(k(398)), &(tup(vec![cget(&c_mk)?, m_strip(&(m_group1(chk(&v_m)?, Some(&P::Int(2)))?), 3)?])))?;
{ let __vv = a3717.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a3718 = k(399);
{ let __vv = a3718.clone(); setitem_s(chk(&v_b)?, "role", __vv)?; }
let _ = meth(chk(&v_b)?, "pop", &[k(15), P::None], &[])?;
let _ = meth(chk(&v_b)?, "pop", &[k(400), P::None], &[])?;
let _ = k(401);
let _ = slice(&(getitem_s(chk(&v_b)?, "text")?), &P::None, &P::Int(60))?;
} }
{ let mut it3719 = mkiter(&rd(&v_used)?)?; while let Some(x3720) = it3719.next() {
let u3721 = unpack(&x3720, 2)?;
v_r = u3721[0].clone();
cset(&c_mk, u3721[1].clone());
let a3723 = rx_sub(glr(354), &{ let c_mk = c_mk.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_m = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(if eq(&(m_group1(&v_m, Some(&P::Int(1)))?), &(cget(&c_mk)?))? { modulo(&(k(402)), &(cget(&c_mk)?))? } else { m_group1(&v_m, Some(&P::Int(0)))? })
})) }, &{ let b3722x0 = getitem_s(&(getitem(chk(&v_seq)?, &rd(&v_r)?)?), "text")?; if !truthy(&b3722x0) { k(1) } else { b3722x0 } }, None)?;
{ let __vv = a3723.clone(); setitem_s(&(getitem(chk(&v_seq)?, &rd(&v_r)?)?), "text", __vv)?; }
} }
} }
if truthy(&(P::Bool(may_have_char(&v_blocks, &(k(403)))?))) {
let _ = f__walk_strings(v_blocks.clone(), { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_x = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(if contains(&v_x, &(k(403)))? { rx_sub(glr(354), &{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_m = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(m_group1(&v_m, Some(&P::Int(1)))?)
})) }, &v_x.clone(), None)? } else { v_x.clone() })
})) })?;
}
return Ok(v_blocks.clone());
Ok(P::None)
}

pub fn f_sup_wrap(mut v_s: P) -> R<P> {
let mut v_core = P::Unb;
let mut v_lead = P::Unb;
let mut v_suf = P::Unb;
let mut v_trail = P::Unb;
v_core = m_strip(&v_s, 3)?;
let a3724 = tup(vec![slice(&v_s, &P::None, &sub(&(P::Int(len(&v_s)?)), &(P::Int(len(&(m_strip(&v_s, 1)?))?)))?)?, slice(&v_s, &P::Int(len(&(m_strip(&v_s, 2)?))?), &P::None)?]);
let u3725 = unpack(&a3724.clone(), 2)?;
v_lead = u3725[0].clone();
v_trail = u3725[1].clone();
v_suf = if truthy(&(m_startswith(chk(&v_core)?, &k(404), false)?)) { k(404) } else { k(1) };
return Ok(add(&(add(&(add(&(add(&(add(chk(&v_lead)?, glr(355))?), &(meth(chk(&v_core)?, "rstrip", &[k(404)], &[])?))?), &(if truthy(chk(&v_suf)?) { add(&(k(405)), chk(&v_suf)?)? } else { k(1) }))?), glr(356))?), chk(&v_trail)?)?);
Ok(P::None)
}

pub fn f__walk_strings(mut v_x: P, mut v_fn: P) -> R<P> {
let mut v_i = P::Unb;
let mut v_k = P::Unb;
let mut v_nv = P::Unb;
let mut v_v = P::Unb;
let mut v_v__c633 = P::Unb;
let mut v_vc = P::Unb;
if truthy(&(P::Bool(b_isinstance(&v_x, &(P::Type(Ty::Dict)))?))) {
{ let en3728 = dict_entries(&v_x)?; for (e3729k, e3729v) in en3728.into_iter() {
v_k = e3729k;
v_v = e3729v;
v_vc = bound(chk(&v_v)?, "__class__");
if is(chk(&v_vc)?, &(P::Type(Ty::Str))) {
let a3730 = call(&v_fn.clone(), &[rd(&v_v)?])?;
{ let __vv = a3730.clone(); setitem(&v_x, &rd(&v_k)?, __vv)?; }
} else {
if contains(glr(363), chk(&v_vc)?)? {
continue;
} else {
if truthy(&(P::Bool(b_isinstance(chk(&v_v)?, &(P::Type(Ty::Str)))?))) {
let a3731 = call(&v_fn.clone(), &[rd(&v_v)?])?;
{ let __vv = a3731.clone(); setitem(&v_x, &rd(&v_k)?, __vv)?; }
} else {
if truthy(&(P::Bool(b_isinstance(chk(&v_v)?, &(tup(vec![P::Type(Ty::Dict), P::Type(Ty::List), P::Type(Ty::Tuple)])))?))) {
v_nv = f__walk_strings(rd(&v_v)?, v_fn.clone())?;
if !is_none(chk(&v_nv)?) {
let a3732 = rd(&v_nv)?;
{ let __vv = a3732.clone(); setitem(&v_x, &rd(&v_k)?, __vv)?; }
}
}
}
}
}
} }
} else {
if truthy(&(P::Bool(b_isinstance(&v_x, &(P::Type(Ty::List)))?))) {
{ let mut it3733 = mkiter(&v_x.clone())?; let mut cn3735: i64 = 0; while let Some(x3734) = it3733.next() {
v_i = P::Int(cn3735);
v_v = x3734;
cn3735 += 1;
v_vc = bound(chk(&v_v)?, "__class__");
if is(chk(&v_vc)?, &(P::Type(Ty::Str))) {
let a3736 = call(&v_fn.clone(), &[rd(&v_v)?])?;
{ let __vv = a3736.clone(); setitem(&v_x, &rd(&v_i)?, __vv)?; }
} else {
if contains(glr(363), chk(&v_vc)?)? {
continue;
} else {
if truthy(&(P::Bool(b_isinstance(chk(&v_v)?, &(P::Type(Ty::Str)))?))) {
let a3737 = call(&v_fn.clone(), &[rd(&v_v)?])?;
{ let __vv = a3737.clone(); setitem(&v_x, &rd(&v_i)?, __vv)?; }
} else {
if truthy(&(P::Bool(b_isinstance(chk(&v_v)?, &(tup(vec![P::Type(Ty::Dict), P::Type(Ty::List), P::Type(Ty::Tuple)])))?))) {
v_nv = f__walk_strings(rd(&v_v)?, v_fn.clone())?;
if !is_none(chk(&v_nv)?) {
let a3738 = rd(&v_nv)?;
{ let __vv = a3738.clone(); setitem(&v_x, &rd(&v_i)?, __vv)?; }
}
}
}
}
}
} }
} else {
if truthy(&(P::Bool(b_isinstance(&v_x, &(P::Type(Ty::Tuple)))?))) {
return Ok(tup({ let mut __o: Vec<P> = Vec::new();
'l3739: {
{ let mut it3740 = mkiter(&v_x.clone())?; while let Some(x3741) = it3740.next() {
v_v__c633 = x3741;
__o.push(if truthy(&(P::Bool(b_isinstance(chk(&v_v__c633)?, &(P::Type(Ty::Str)))?))) { call(&v_fn.clone(), &[rd(&v_v__c633)?])? } else { { let b3742x0 = f__walk_strings(rd(&v_v__c633)?, v_fn.clone())?; if !truthy(&b3742x0) { rd(&v_v__c633)? } else { b3742x0 } } });
} }
}
__o }));
}
}
}
return Ok(P::None);
Ok(P::None)
}

pub fn f__paras_in_order(mut v_blocks: P, mut v_in_tab: P) -> R<P> {
let mut v_b = P::Unb;
let mut v_c = P::Unb;
let mut v_row = P::Unb;
let mut __out: Vec<P> = Vec::new();
{ let mut it3743 = mkiter(&v_blocks.clone())?; while let Some(x3744) = it3743.next() {
v_b = x3744;
if eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(6)))? {
__out.push(tup(vec![rd(&v_b)?, v_in_tab.clone()]));
} else {
if eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(20)))? {
__out.extend(items(&f__paras_in_order(m_get_s(chk(&v_b)?, "kids", Some(list(vec![])))?, v_in_tab.clone())?)?);
} else {
if eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(21)))? {
{ let mut it3745 = mkiter(&m_get_s(chk(&v_b)?, "rows", Some(list(vec![])))?)?; while let Some(x3746) = it3745.next() {
v_row = x3746;
{ let mut it3747 = mkiter(&rd(&v_row)?)?; while let Some(x3748) = it3747.next() {
v_c = x3748;
__out.extend(items(&f__paras_in_order(m_get_s(chk(&v_c)?, "kids", Some(list(vec![])))?, P::Bool(true))?)?);
} }
} }
}
}
}
} }
return Ok(list(__out));
}

pub fn f__unit_sup(mut v_t: P, mut v_pos: P, mut v_g: P) -> R<P> {
return Ok({ let b3749x0 = P::Bool(gt(&v_pos, &(P::Int(0)))?); if truthy(&b3749x0) { let b3749x1 = P::Bool(contains(&(k(406)), &(getitem(&v_t, &sub(&v_pos, &(P::Int(1)))?)?))?); if truthy(&b3749x1) { P::Bool(contains(&(k(407)), &v_g)?) } else { b3749x1 } } else { b3749x0 } });
Ok(P::None)
}

pub fn f__lift_table_notes(mut v_bl: P) -> R<P> {
let mut v__ = P::Unb;
let mut v_b = P::Unb;
let mut v_c = P::Unb;
let mut v_hits = P::Unb;
let mut v_k = P::Unb;
let mut v_k__c635 = P::Unb;
let mut v_k__c638 = P::Unb;
let mut v_last = P::Unb;
let mut v_lr = P::Unb;
let mut v_m__c637 = P::Unb;
let mut v_nc = P::Unb;
let mut v_nk = P::Unb;
let mut v_out = P::Unb;
let c_refs = Rc::new(RefCell::new(P::Unb));
let mut v_row = P::Unb;
let mut v_row__c634 = P::Unb;
let mut v_row__c636 = P::Unb;
let mut v_t = P::Unb;
let mut v_x = P::Unb;
let mut v_x__c634 = P::Unb;
let mut v_x__c636 = P::Unb;
v_out = list(vec![]);
{ let mut it3750 = mkiter(&v_bl.clone())?; while let Some(x3751) = it3750.next() {
v_b = x3751;
let _ = m_append(chk(&v_out)?, rd(&v_b)?)?;
if eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(20)))? {
let a3752 = f__lift_table_notes(m_get_s(chk(&v_b)?, "kids", Some(list(vec![])))?)?;
{ let __vv = a3752.clone(); setitem_s(chk(&v_b)?, "kids", __vv)?; }
continue;
}
if (!eq(&(m_get_s(chk(&v_b)?, "t", None)?), &(k(21)))? || lt(&(P::Int(len(&(m_get_s(chk(&v_b)?, "rows", Some(list(vec![])))?))?)), &(P::Int(2)))?) {
continue;
}
{ let mut it3753 = mkiter(&getitem_s(chk(&v_b)?, "rows")?)?; while let Some(x3754) = it3753.next() {
v_row = x3754;
{ let mut it3755 = mkiter(&rd(&v_row)?)?; while let Some(x3756) = it3755.next() {
v_c = x3756;
let a3757 = f__lift_table_notes(m_get_s(chk(&v_c)?, "kids", Some(list(vec![])))?)?;
{ let __vv = a3757.clone(); setitem_s(chk(&v_c)?, "kids", __vv)?; }
} }
} }
v_last = getitem(&(getitem_s(chk(&v_b)?, "rows")?), &P::Int(-1))?;
if !eq(&(P::Int(len(chk(&v_last)?)?)), &(P::Int(1)))? {
continue;
}
v_c = getitem(chk(&v_last)?, &P::Int(0))?;
v_nc = { let b3758x0 = m_get_s(chk(&v_b)?, "ncols", None)?; if !truthy(&b3758x0) { b_minmax({ let mut __o: Vec<P> = Vec::new();
'l3759: {
{ let mut it3760 = mkiter(&getitem_s(chk(&v_b)?, "rows")?)?; while let Some(x3761) = it3760.next() {
v_row__c634 = x3761;
{ let mut it3762 = mkiter(&rd(&v_row__c634)?)?; while let Some(x3763) = it3762.next() {
v_x__c634 = x3763;
__o.push(add(&(getitem_s(chk(&v_x__c634)?, "c")?), &(m_get_s(chk(&v_x__c634)?, "cs", Some(P::Int(1)))?))?);
} }
} }
}
__o }, None, Some(&P::Int(1)), true)? } else { b3758x0 } };
v_lr = m_get_s(chk(&v_c)?, "r", Some(sub(&(P::Int(len(&(getitem_s(chk(&v_b)?, "rows")?))?)), &(P::Int(1)))?))?;
if (lt(&(m_get_s(chk(&v_c)?, "cs", Some(P::Int(1)))?), chk(&v_nc)?)? || !(truthy(&(m_get_s(chk(&v_c)?, "kids", None)?))) || truthy(&({ let mut __r = false;
'l3764: {
{ let mut it3765 = mkiter(&getitem_s(chk(&v_c)?, "kids")?)?; while let Some(x3766) = it3765.next() {
v_k__c635 = x3766;
if !eq(&(m_get_s(chk(&v_k__c635)?, "t", None)?), &(k(6)))? { __r = true; break 'l3764; }
} }
}
P::Bool(__r) })) || truthy(&({ let mut __r = false;
'l3767: {
{ let mut it3768 = mkiter(&slice(&(getitem_s(chk(&v_b)?, "rows")?), &P::None, &P::Int(-1))?)?; while let Some(x3769) = it3768.next() {
v_row__c636 = x3769;
{ let mut it3770 = mkiter(&rd(&v_row__c636)?)?; while let Some(x3771) = it3770.next() {
v_x__c636 = x3771;
if gt(&(add(&(m_get_s(chk(&v_x__c636)?, "r", Some(P::Int(0)))?), &(m_get_s(chk(&v_x__c636)?, "rs", Some(P::Int(1)))?))?), chk(&v_lr)?)? { __r = true; break 'l3767; }
} }
} }
}
P::Bool(__r) }))) {
continue;
}
cset(&c_refs, set_from(vec![])?);
{ let mut it3772 = mkiter(&slice(&(getitem_s(chk(&v_b)?, "rows")?), &P::None, &P::Int(-1))?)?; while let Some(x3773) = it3772.next() {
v_row = x3773;
{ let mut it3774 = mkiter(&rd(&v_row)?)?; while let Some(x3775) = it3774.next() {
v_x = x3775;
{ let mut it3776 = mkiter(&f__paras_in_order(m_get_s(chk(&v_x)?, "kids", Some(list(vec![])))?, P::Bool(false))?)?; while let Some(x3777) = it3776.next() {
let u3778 = unpack(&x3777, 2)?;
v_k = u3778[0].clone();
v__ = u3778[1].clone();
v_t = { let b3779x0 = m_get_s(chk(&v_k)?, "text", None)?; if !truthy(&b3779x0) { k(1) } else { b3779x0 } };
cset(&c_refs, bitor(&cget(&c_refs)?, &{ let mut __o: Vec<P> = Vec::new();
'l3780: {
{ let mut it3781 = mkiter(&meth(glr(357), "finditer", &[rd(&v_t)?], &[])?)?; while let Some(x3782) = it3781.next() {
v_m__c637 = x3782;
if (gt(&(meth(chk(&v_m__c637)?, "start", &[], &[])?), &(P::Int(0)))? && !(truthy(&(meth(&(getitem(chk(&v_t)?, &sub(&(meth(chk(&v_m__c637)?, "start", &[], &[])?), &(P::Int(1)))?)?), "isspace", &[], &[])?)))) {
__o.push(b_int(&(m_group1(chk(&v_m__c637)?, Some(&P::Int(1)))?))?);
}
} }
}
set_from(__o)? })?);
} }
} }
} }
v_hits = { let mut __o: Vec<P> = Vec::new();
'l3783: {
{ let mut it3784 = mkiter(&getitem_s(chk(&v_c)?, "kids")?)?; while let Some(x3785) = it3784.next() {
v_k__c638 = x3785;
if truthy(&(call(&{ let c_refs = c_refs.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_m = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
let mut v_g__c639 = P::Unb;
Ok({ let b3786x0 = v_m.clone(); if truthy(&b3786x0) { P::Bool(contains(&(cget(&c_refs)?), &(b_int(&({ let mut __r: Option<P> = None;
'l3787: {
{ let mut it3788 = mkiter(&k(408))?; while let Some(x3789) = it3788.next() {
v_g__c639 = x3789;
if truthy(&(m_group1(&v_m, Some(&rd(&v_g__c639)?))?)) {
{ __r = Some(m_group1(&v_m, Some(&rd(&v_g__c639)?))?); break 'l3787; }
}
} }
}
match __r { Some(x) => x, None => return err("StopIteration") } }))?))?) } else { b3786x0 } })
})) }, &[if (!(truthy(&(m_rx(glr(361), 0, &{ let b3790x0 = m_get_s(chk(&v_k__c638)?, "text", None)?; if !truthy(&b3790x0) { k(1) } else { b3790x0 } })?))) || !(truthy(&(m_group1(&(m_rx(glr(361), 0, &{ let b3791x0 = m_get_s(chk(&v_k__c638)?, "text", None)?; if !truthy(&b3791x0) { k(1) } else { b3791x0 } })?), Some(&k(409)))?)))) { m_rx(glr(361), 0, &{ let b3792x0 = m_get_s(chk(&v_k__c638)?, "text", None)?; if !truthy(&b3792x0) { k(1) } else { b3792x0 } })? } else { P::None }])?)) {
__o.push(rd(&v_k__c638)?);
}
} }
}
list(__o) };
if !(truthy(chk(&v_hits)?)) {
continue;
}
let a3793 = slice(&(getitem_s(chk(&v_b)?, "rows")?), &P::None, &P::Int(-1))?;
{ let __vv = a3793.clone(); setitem_s(chk(&v_b)?, "rows", __vv)?; }
{ let mut it3794 = mkiter(&getitem_s(chk(&v_c)?, "kids")?)?; while let Some(x3795) = it3794.next() {
v_k = x3795;
v_nk = b_dict_copy(chk(&v_k)?)?;
let a3796 = P::Bool(true);
{ let __vv = a3796.clone(); setitem_s(chk(&v_nk)?, "_tabnote", __vv)?; }
if !is_none(&(m_get_s(chk(&v_b)?, "page", None)?)) {
let _ = meth(chk(&v_nk)?, "setdefault", &[k(74), getitem_s(chk(&v_b)?, "page")?], &[])?;
}
let _ = m_append(chk(&v_out)?, rd(&v_nk)?)?;
} }
let _ = k(410);
let _ = slice(&({ let b3797x0 = m_get_s(&(getitem(&(getitem_s(chk(&v_c)?, "kids")?), &P::Int(0))?), "text", None)?; if !truthy(&b3797x0) { k(1) } else { b3797x0 } }), &P::None, &P::Int(60))?;
let _ = P::Int(len(chk(&v_hits)?)?);
} }
return Ok(rd(&v_out)?);
Ok(P::None)
}

pub fn f_resolve_pseudofn(mut v_blocks: P) -> R<P> {
let mut v__ = P::Unb;
let mut v____c640 = P::Unb;
let mut v____c645 = P::Unb;
let mut v__r = P::Unb;
let mut v_b = P::Unb;
let mut v_b__c640 = P::Unb;
let mut v_bid__c644 = P::Unb;
let mut v_body_sz = P::Unb;
let mut v_c__c643 = P::Unb;
let mut v_cand = P::Unb;
let mut v_events = P::Unb;
let mut v_g = P::Unb;
let mut v_in_tab = P::Unb;
let mut v_k = P::Unb;
let mut v_kind__c644 = P::Unb;
let mut v_kinds = P::Unb;
let mut v_m = P::Unb;
let mut v_n = P::Unb;
let mut v_n__c644 = P::Unb;
let mut v_n__c645 = P::Unb;
let mut v_notes = P::Unb;
let mut v_plain = P::Unb;
let mut v_r__c642 = P::Unb;
let mut v_ref = P::Unb;
let mut v_refs = P::Unb;
let mut v_rest = P::Unb;
let mut v_rest__c644 = P::Unb;
let mut v_rsz = P::Unb;
let mut v_seq = P::Unb;
let mut v_strong = P::Unb;
let mut v_strong__c644 = P::Unb;
let mut v_suf = P::Unb;
let mut v_sup = P::Unb;
let mut v_sz = P::Unb;
let c_t = Rc::new(RefCell::new(P::Unb));
let c_used = Rc::new(RefCell::new(P::Unb));
let mut v_used_refs = P::Unb;
let mut v_x__c641 = P::Unb;
v_plain = { P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_s = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(if contains(&v_s, glr(355))? { rx_sub(glr(357), &{ P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_m = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(add(&(m_group1(&v_m, Some(&P::Int(1)))?), &({ let b3798x0 = m_group1(&v_m, Some(&P::Int(2)))?; if !truthy(&b3798x0) { k(1) } else { b3798x0 } }))?)
})) }, &v_s.clone(), None)? } else { v_s.clone() })
})) };
if truthy(&(P::Bool(hconv(&(P::None), "tabfn")?))) {
let a3799 = f__lift_table_notes(v_blocks.clone())?;
set_slice(&v_blocks, &P::None, &P::None, &a3799.clone())?;
}
v_seq = list(items(&(f__paras_in_order(v_blocks.clone(), P::Bool(false))?))?);
if !(truthy(&({ let mut __r = false;
'l3800: {
{ let mut it3801 = mkiter(&rd(&v_seq)?)?; while let Some(x3802) = it3801.next() {
let u3803 = unpack(&x3802, 2)?;
v_b__c640 = u3803[0].clone();
v____c640 = u3803[1].clone();
if (contains(&({ let b3804x0 = m_get_s(chk(&v_b__c640)?, "text", None)?; if !truthy(&b3804x0) { k(1) } else { b3804x0 } }), glr(355))? || truthy(&(call(&gl(360), &[{ let b3805x0 = m_get_s(chk(&v_b__c640)?, "text", None)?; if !truthy(&b3805x0) { k(1) } else { b3805x0 } }])?))) { __r = true; break 'l3800; }
} }
}
P::Bool(__r) }))) {
if truthy(&(P::Bool(may_have_char(&v_blocks, glr(355))?))) {
let _ = f__walk_strings(v_blocks.clone(), rd(&v_plain)?)?;
}
return Ok(v_blocks.clone());
}
v_body_sz = getitem(&(f_body_style(v_blocks.clone())?), &P::Int(0))?;
v_events = list(vec![]);
{ let mut it3806 = mkiter(&rd(&v_seq)?)?; let mut cn3808: i64 = 0; while let Some(x3807) = it3806.next() {
v_k = P::Int(cn3808);
let u3809 = unpack(&x3807, 2)?;
v_b = u3809[0].clone();
v__ = u3809[1].clone();
cn3808 += 1;
cset(&c_t, { let b3810x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b3810x0) { k(1) } else { b3810x0 } });
{ let mut it3811 = mkiter(&meth(glr(357), "finditer", &[cget(&c_t)?], &[])?)?; while let Some(x3812) = it3811.next() {
v_m = x3812;
if (gt(&(meth(chk(&v_m)?, "start", &[], &[])?), &(P::Int(0)))? && !(truthy(&(meth(&(getitem(&(cget(&c_t)?), &sub(&(meth(chk(&v_m)?, "start", &[], &[])?), &(P::Int(1)))?)?), "isspace", &[], &[])?)))) {
let _ = m_append(chk(&v_events)?, tup(vec![rd(&v_k)?, b_int(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?))?, { let b3813x0 = m_group1(chk(&v_m)?, Some(&P::Int(2)))?; if !truthy(&b3813x0) { k(1) } else { b3813x0 } }]))?;
}
} }
{ let mut it3814 = mkiter(&meth(glr(362), "finditer", &[cget(&c_t)?], &[])?)?; while let Some(x3815) = it3814.next() {
v_m = x3815;
if !(truthy(&(f__unit_sup(cget(&c_t)?, meth(chk(&v_m)?, "start", &[], &[])?, m_group1(chk(&v_m)?, Some(&P::Int(1)))?)?))) {
let _ = m_append(chk(&v_events)?, tup(vec![rd(&v_k)?, b_int(&(meth(&(m_group1(chk(&v_m)?, Some(&P::Int(1)))?), "translate", &[gl(359)], &[])?))?, k(1)]))?;
}
} }
} }
v_refs = dict_from(vec![])?;
{ let mut it3816 = mkiter(&rd(&v_events)?)?; while let Some(x3817) = it3816.next() {
let u3818 = unpack(&x3817, 3)?;
v_k = u3818[0].clone();
v_n = u3818[1].clone();
v_suf = u3818[2].clone();
let _ = m_append(&(meth(chk(&v_refs)?, "setdefault", &[rd(&v_n)?, list(vec![])], &[])?), tup(vec![rd(&v_k)?, rd(&v_suf)?]))?;
} }
v_cand = list(vec![]);
v_used_refs = set_from(vec![])?;
{ let mut it3819 = mkiter(&rd(&v_seq)?)?; let mut cn3821: i64 = 0; while let Some(x3820) = it3819.next() {
v_k = P::Int(cn3821);
let u3822 = unpack(&x3820, 2)?;
v_b = u3822[0].clone();
v_in_tab = u3822[1].clone();
cn3821 += 1;
if (truthy(chk(&v_in_tab)?) || !eq(&(m_get_s(chk(&v_b)?, "role", Some(k(23)))?), &(k(23)))? || truthy(&(m_get_s(chk(&v_b)?, "outline", None)?))) {
continue;
}
v_m = m_rx(glr(361), 0, &{ let b3823x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b3823x0) { k(1) } else { b3823x0 } })?;
if !(truthy(chk(&v_m)?)) {
continue;
}
v_sup = { let b3824x0 = m_group1(chk(&v_m)?, Some(&k(411)))?; if !truthy(&b3824x0) { m_group1(chk(&v_m)?, Some(&k(409)))? } else { b3824x0 } };
v_g = if !(truthy(&(m_group1(chk(&v_m)?, Some(&k(409)))?))) { { let mut __r: Option<P> = None;
'l3825: {
{ let mut it3826 = mkiter(&k(412))?; while let Some(x3827) = it3826.next() {
v_x__c641 = x3827;
if truthy(&(m_group1(chk(&v_m)?, Some(&rd(&v_x__c641)?))?)) {
{ __r = Some(rd(&v_x__c641)?); break 'l3825; }
}
} }
}
match __r { Some(x) => x, None => return err("StopIteration") } } } else { k(409) };
v_n = if eq(chk(&v_g)?, &(k(409)))? { b_int(&(meth(&(m_group1(chk(&v_m)?, Some(&rd(&v_g)?))?), "translate", &[gl(359)], &[])?))? } else { b_int(&(m_group1(chk(&v_m)?, Some(&rd(&v_g)?))?))? };
v_suf = if eq(chk(&v_g)?, &(k(39)))? { k(404) } else { k(1) };
v_ref = { let mut __r: Option<P> = None;
'l3828: {
{ let mut it3829 = mkiter(&m_get(chk(&v_refs)?, &rd(&v_n)?, Some(list(vec![])))?)?; while let Some(x3830) = it3829.next() {
v_r__c642 = x3830;
if (lt(&(getitem(chk(&v_r__c642)?, &P::Int(0))?), chk(&v_k)?)? && !contains(chk(&v_used_refs)?, &(tup(vec![getitem(chk(&v_r__c642)?, &P::Int(0))?, rd(&v_n)?])))? && (truthy(chk(&v_sup)?) || eq(&(getitem(chk(&v_r__c642)?, &P::Int(1))?), chk(&v_suf)?)?)) {
{ __r = Some(rd(&v_r__c642)?); break 'l3828; }
}
} }
}
match __r { Some(x) => x, None => P::None } };
if is_none(chk(&v_ref)?) {
continue;
}
v_sz = m_get_s(&({ let b3831x0 = m_get_s(chk(&v_b)?, "style", None)?; if !truthy(&b3831x0) { dict_from(vec![])? } else { b3831x0 } }), "size", Some(rd(&v_body_sz)?))?;
v_rsz = m_get_s(&({ let b3832x0 = m_get_s(&(getitem(&(getitem(chk(&v_seq)?, &getitem(chk(&v_ref)?, &P::Int(0))?)?), &P::Int(0))?), "style", None)?; if !truthy(&b3832x0) { dict_from(vec![])? } else { b3832x0 } }), "size", Some(rd(&v_body_sz)?))?;
if (!(truthy(chk(&v_sup)?)) && gt(chk(&v_sz)?, &(add(chk(&v_rsz)?, &(P::Float(f64::from_bits(0x3f847ae147ae147b))))?))?) {
continue;
}
v_strong = { let b3833x0 = P::Bool(truthy(chk(&v_sup)?)); if !truthy(&b3833x0) { let b3833x1 = P::Bool(lt(chk(&v_sz)?, &(sub(chk(&v_body_sz)?, &(P::Float(f64::from_bits(0x3fd0000000000000))))?))?); if !truthy(&b3833x1) { let b3833x2 = P::Bool(lt(chk(&v_sz)?, &(sub(chk(&v_rsz)?, &(P::Float(f64::from_bits(0x3fd0000000000000))))?))?); if !truthy(&b3833x2) { P::Bool(truthy(&(m_get_s(chk(&v_b)?, "_tabnote", None)?))) } else { b3833x2 } } else { b3833x1 } } else { b3833x0 } };
if (truthy(&(m_get_s(chk(&v_b)?, "_tabnote", None)?)) && gt(chk(&v_sz)?, &(add(chk(&v_rsz)?, &(P::Float(f64::from_bits(0x3f847ae147ae147b))))?))?) {
continue;
}
let _ = meth(chk(&v_used_refs)?, "add", &[tup(vec![getitem(chk(&v_ref)?, &P::Int(0))?, rd(&v_n)?])], &[])?;
let _ = m_append(chk(&v_cand)?, tup(vec![id_of(chk(&v_b)?)?, rd(&v_n)?, m_group1(chk(&v_m)?, Some(&k(413)))?, if truthy(chk(&v_sup)?) { k(411) } else { rd(&v_g)? }, rd(&v_strong)?]))?;
} }
v_kinds = { let mut __o: Vec<P> = Vec::new();
'l3834: {
{ let mut it3835 = mkiter(&rd(&v_cand)?)?; while let Some(x3836) = it3835.next() {
v_c__c643 = x3836;
if truthy(&(getitem(chk(&v_c__c643)?, &P::Int(4))?)) {
__o.push(getitem(chk(&v_c__c643)?, &P::Int(3))?);
}
} }
}
set_from(__o)? };
v_notes = { let mut __o: Vec<(P, P)> = Vec::new();
'l3837: {
{ let mut it3838 = mkiter(&rd(&v_cand)?)?; while let Some(x3839) = it3838.next() {
let u3840 = unpack(&x3839, 5)?;
v_bid__c644 = u3840[0].clone();
v_n__c644 = u3840[1].clone();
v_rest__c644 = u3840[2].clone();
v_kind__c644 = u3840[3].clone();
v_strong__c644 = u3840[4].clone();
if (truthy(chk(&v_strong__c644)?) || contains(chk(&v_kinds)?, chk(&v_kind__c644)?)?) {
{ let __k = rd(&v_bid__c644)?; let __v = tup(vec![rd(&v_n__c644)?, rd(&v_rest__c644)?]); __o.push((__k, __v)); }
}
} }
}
dict_from(__o)? };
cset(&c_used, { let mut __o: Vec<P> = Vec::new();
'l3841: {
{ let mut it3842 = mkiter(&meth(chk(&v_notes)?, "values", &[], &[])?)?; while let Some(x3843) = it3842.next() {
let u3844 = unpack(&x3843, 2)?;
v_n__c645 = u3844[0].clone();
v____c645 = u3844[1].clone();
__o.push(rd(&v_n__c645)?);
} }
}
set_from(__o)? });
{ let mut it3845 = mkiter(&rd(&v_seq)?)?; while let Some(x3846) = it3845.next() {
let u3847 = unpack(&x3846, 2)?;
v_b = u3847[0].clone();
v__ = u3847[1].clone();
if contains(chk(&v_notes)?, &(id_of(chk(&v_b)?)?))? {
let a3848 = getitem(chk(&v_notes)?, &id_of(chk(&v_b)?)?)?;
let u3849 = unpack(&a3848.clone(), 2)?;
v_n = u3849[0].clone();
v_rest = u3849[1].clone();
let a3850 = modulo(&(k(414)), &(tup(vec![rd(&v_n)?, rd(&v_rest)?])))?;
{ let __vv = a3850.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
let a3851 = k(399);
{ let __vv = a3851.clone(); setitem_s(chk(&v_b)?, "role", __vv)?; }
let _ = meth(chk(&v_b)?, "pop", &[k(15), P::None], &[])?;
let _ = meth(chk(&v_b)?, "pop", &[k(400), P::None], &[])?;
let _ = k(415);
let _ = slice(&(getitem_s(chk(&v_b)?, "text")?), &P::None, &P::Int(60))?;
}
} }
if truthy(&(cget(&c_used)?)) {
v__r = { let c_used = c_used.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_m = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
return Ok(if contains(&(cget(&c_used)?), &(b_int(&(m_group1(&v_m, Some(&P::Int(1)))?))?))? { modulo(&(k(402)), &(m_group1(&v_m, Some(&P::Int(1)))?))? } else { add(&(m_group1(&v_m, Some(&P::Int(1)))?), &({ let b3852x0 = m_group1(&v_m, Some(&P::Int(2)))?; if !truthy(&b3852x0) { k(1) } else { b3852x0 } }))? });
Ok(P::None)
})) };
{ let mut it3853 = mkiter(&rd(&v_seq)?)?; while let Some(x3854) = it3853.next() {
let u3855 = unpack(&x3854, 2)?;
v_b = u3855[0].clone();
v__ = u3855[1].clone();
if contains(chk(&v_notes)?, &(id_of(chk(&v_b)?)?))? {
continue;
}
cset(&c_t, { let b3856x0 = m_get_s(chk(&v_b)?, "text", None)?; if !truthy(&b3856x0) { k(1) } else { b3856x0 } });
cset(&c_t, rx_sub(glr(248), &rd(&v__r)?, &cget(&c_t)?, None)?);
cset(&c_t, rx_sub(glr(362), &{ let c_t = c_t.clone(); let c_used = c_used.clone(); P::Func(Rc::new(move |a: &[P]| -> R<P> {
let mut v_m = a.get(0).cloned().ok_or_else(|| Bail("missing arg".into()))?;
Ok(if (contains(&(cget(&c_used)?), &(b_int(&(meth(&(m_group1(&v_m, Some(&P::Int(1)))?), "translate", &[gl(359)], &[])?))?))? && !(truthy(&(f__unit_sup(cget(&c_t)?, meth(&v_m, "start", &[], &[])?, m_group1(&v_m, Some(&P::Int(1)))?)?)))) { modulo(&(k(416)), &(b_int(&(meth(&(m_group1(&v_m, Some(&P::Int(1)))?), "translate", &[gl(359)], &[])?))?))? } else { m_group1(&v_m, Some(&P::Int(1)))? })
})) }, &cget(&c_t)?, None)?);
let a3857 = cget(&c_t)?;
{ let __vv = a3857.clone(); setitem_s(chk(&v_b)?, "text", __vv)?; }
} }
}
if truthy(&(P::Bool(may_have_char(&v_blocks, glr(355))?))) {
let _ = f__walk_strings(v_blocks.clone(), rd(&v_plain)?)?;
}
return Ok(v_blocks.clone());
Ok(P::None)
}

pub fn init_globals() -> R<()> {
{ let __v = rx_compile(&(k(417)), 0)?;
set_gl(0, __v.clone());
}
{ let __v = rx_compile(&(k(418)), 0)?;
set_gl(1, __v.clone());
}
{ let __v = rx_compile(&(k(419)), 0)?;
set_gl(2, __v.clone());
}
{ let __v = rx_compile(&(k(420)), 0)?;
set_gl(3, __v.clone());
}
{ let __v = rx_compile(&(k(421)), 0)?;
set_gl(4, __v.clone());
}
{ let __v = rx_compile(&(k(422)), 0)?;
set_gl(5, __v.clone());
}
{ let __v = rx_compile(&(k(423)), 0)?;
set_gl(6, __v.clone());
}
{ let __v = rx_compile(&(k(424)), 0)?;
set_gl(7, __v.clone());
}
{ let __v = rx_compile(&(k(425)), 0)?;
set_gl(8, __v.clone());
}
{ let __v = rx_compile(&(k(426)), 0)?;
set_gl(9, __v.clone());
}
{ let __v = rx_compile(&(k(427)), 0)?;
set_gl(10, __v.clone());
}
{ let __v = rx_compile(&(k(428)), 0)?;
set_gl(11, __v.clone());
}
{ let __v = rx_compile(&(k(429)), 0)?;
set_gl(12, __v.clone());
}
{ let __v = rx_compile(&(k(430)), 0)?;
set_gl(13, __v.clone());
}
{ let __v = rx_compile(&(k(431)), 0)?;
set_gl(14, __v.clone());
}
{ let __v = rx_compile(&(k(432)), 0)?;
set_gl(15, __v.clone());
}
{ let __v = rx_compile(&(k(433)), 0)?;
set_gl(16, __v.clone());
}
{ let __v = rx_compile(&(k(434)), 0)?;
set_gl(17, __v.clone());
}
{ let __v = rx_compile(&(k(435)), 0)?;
set_gl(18, __v.clone());
}
{ let __v = rx_compile(&(k(436)), 0)?;
set_gl(19, __v.clone());
}
{ let __v = rx_compile(&(k(437)), 0)?;
set_gl(20, __v.clone());
}
{ let __v = rx_compile(&(k(438)), 0)?;
set_gl(21, __v.clone());
}
{ let __v = rx_compile(&(k(439)), 0)?;
set_gl(22, __v.clone());
}
{ let __v = rx_compile(&(k(440)), 0)?;
set_gl(23, __v.clone());
}
{ let __v = rx_compile(&(k(441)), 0)?;
set_gl(24, __v.clone());
}
{ let __v = rx_compile(&(k(442)), 0)?;
set_gl(25, __v.clone());
}
{ let __v = rx_compile(&(k(443)), 0)?;
set_gl(26, __v.clone());
}
{ let __v = rx_compile(&(k(444)), 0)?;
set_gl(27, __v.clone());
}
{ let __v = rx_compile(&(k(445)), as_i(&P::Int(2))? as u32)?;
set_gl(28, __v.clone());
}
{ let __v = rx_compile(&(k(446)), 0)?;
set_gl(29, __v.clone());
}
{ let __v = rx_compile(&(k(447)), 0)?;
set_gl(30, __v.clone());
}
{ let __v = rx_compile(&(k(448)), 0)?;
set_gl(31, __v.clone());
}
{ let __v = rx_compile(&(k(449)), 0)?;
set_gl(32, __v.clone());
}
{ let __v = rx_compile(&(k(450)), 0)?;
set_gl(33, __v.clone());
}
{ let __v = rx_compile(&(k(451)), 0)?;
set_gl(34, __v.clone());
}
{ let __v = rx_compile(&(k(452)), 0)?;
set_gl(35, __v.clone());
}
{ let __v = rx_compile(&(k(453)), 0)?;
set_gl(36, __v.clone());
}
{ let __v = rx_compile(&(k(454)), 0)?;
set_gl(37, __v.clone());
}
{ let __v = rx_compile(&(k(455)), 0)?;
set_gl(38, __v.clone());
}
{ let __v = rx_compile(&(k(456)), 0)?;
set_gl(39, __v.clone());
}
{ let __v = rx_compile(&(k(457)), 0)?;
set_gl(40, __v.clone());
}
{ let __v = rx_compile(&(k(458)), 0)?;
set_gl(41, __v.clone());
}
{ let __v = rx_compile(&(k(459)), 0)?;
set_gl(42, __v.clone());
}
{ let __v = rx_compile(&(k(460)), 0)?;
set_gl(43, __v.clone());
}
{ let __v = rx_compile(&(k(461)), 0)?;
set_gl(44, __v.clone());
}
{ let __v = rx_compile(&(k(462)), 0)?;
set_gl(45, __v.clone());
}
{ let __v = rx_compile(&(k(463)), 0)?;
set_gl(46, __v.clone());
}
{ let __v = rx_compile(&(k(464)), 0)?;
set_gl(47, __v.clone());
}
{ let __v = rx_compile(&(k(465)), 0)?;
set_gl(48, __v.clone());
}
{ let __v = rx_compile(&(k(466)), 0)?;
set_gl(49, __v.clone());
}
{ let __v = rx_compile(&(k(467)), 0)?;
set_gl(50, __v.clone());
}
{ let __v = rx_compile(&(k(468)), 0)?;
set_gl(51, __v.clone());
}
{ let __v = rx_compile(&(k(469)), 0)?;
set_gl(52, __v.clone());
}
{ let __v = rx_compile(&(k(470)), 0)?;
set_gl(53, __v.clone());
}
{ let __v = rx_compile(&(k(471)), 0)?;
set_gl(54, __v.clone());
}
{ let __v = rx_compile(&(k(472)), 0)?;
set_gl(55, __v.clone());
}
{ let __v = rx_compile(&(k(473)), 0)?;
set_gl(56, __v.clone());
}
{ let __v = rx_compile(&(k(474)), 0)?;
set_gl(57, __v.clone());
}
{ let __v = rx_compile(&(k(475)), 0)?;
set_gl(58, __v.clone());
}
{ let __v = rx_compile(&(k(476)), 0)?;
set_gl(59, __v.clone());
}
{ let __v = rx_compile(&(k(477)), 0)?;
set_gl(60, __v.clone());
}
{ let __v = rx_compile(&(k(478)), 0)?;
set_gl(61, __v.clone());
}
{ let __v = rx_compile(&(k(479)), 0)?;
set_gl(62, __v.clone());
}
{ let __v = rx_compile(&(k(480)), 0)?;
set_gl(63, __v.clone());
}
{ let __v = rx_compile(&(k(481)), 0)?;
set_gl(64, __v.clone());
}
{ let __v = rx_compile(&(k(482)), 0)?;
set_gl(65, __v.clone());
}
{ let __v = rx_compile(&(k(483)), 0)?;
set_gl(66, __v.clone());
}
{ let __v = rx_compile(&(k(484)), 0)?;
set_gl(67, __v.clone());
}
{ let __v = rx_compile(&(k(485)), 0)?;
set_gl(68, __v.clone());
}
{ let __v = rx_compile(&(k(486)), 0)?;
set_gl(69, __v.clone());
}
{ let __v = rx_compile(&(k(487)), 0)?;
set_gl(70, __v.clone());
}
{ let __v = rx_compile(&(k(488)), 0)?;
set_gl(71, __v.clone());
}
{ let __v = rx_compile(&(k(489)), 0)?;
set_gl(72, __v.clone());
}
{ let __v = rx_compile(&(k(490)), 0)?;
set_gl(73, __v.clone());
}
{ let __v = rx_compile(&(k(491)), 0)?;
set_gl(74, __v.clone());
}
{ let __v = rx_compile(&(k(492)), 0)?;
set_gl(75, __v.clone());
}
{ let __v = rx_compile(&(k(493)), 0)?;
set_gl(76, __v.clone());
}
{ let __v = rx_compile(&(k(494)), 0)?;
set_gl(77, __v.clone());
}
{ let __v = rx_compile(&(k(495)), 0)?;
set_gl(78, __v.clone());
}
{ let __v = rx_compile(&(k(496)), 0)?;
set_gl(79, __v.clone());
}
{ let __v = rx_compile(&(k(497)), 0)?;
set_gl(80, __v.clone());
}
{ let __v = rx_compile(&(k(498)), 0)?;
set_gl(81, __v.clone());
}
{ let __v = rx_compile(&(k(499)), 0)?;
set_gl(82, __v.clone());
}
{ let __v = rx_compile(&(k(500)), 0)?;
set_gl(83, __v.clone());
}
{ let __v = rx_compile(&(k(501)), 0)?;
set_gl(84, __v.clone());
}
{ let __v = rx_compile(&(k(502)), 0)?;
set_gl(85, __v.clone());
}
{ let __v = rx_compile(&(k(503)), 0)?;
set_gl(86, __v.clone());
}
{ let __v = rx_compile(&(k(504)), 0)?;
set_gl(87, __v.clone());
}
{ let __v = rx_compile(&(k(505)), 0)?;
set_gl(88, __v.clone());
}
{ let __v = rx_compile(&(k(506)), 0)?;
set_gl(89, __v.clone());
}
{ let __v = rx_compile(&(k(507)), 0)?;
set_gl(90, __v.clone());
}
{ let __v = rx_compile(&(k(508)), 0)?;
set_gl(91, __v.clone());
}
{ let __v = rx_compile(&(k(509)), 0)?;
set_gl(92, __v.clone());
}
{ let __v = rx_compile(&(k(510)), 0)?;
set_gl(93, __v.clone());
}
{ let __v = rx_compile(&(k(511)), 0)?;
set_gl(94, __v.clone());
}
{ let __v = rx_compile(&(k(512)), 0)?;
set_gl(95, __v.clone());
}
{ let __v = rx_compile(&(k(513)), 0)?;
set_gl(96, __v.clone());
}
{ let __v = rx_compile(&(k(514)), 0)?;
set_gl(97, __v.clone());
}
{ let __v = rx_compile(&(k(515)), 0)?;
set_gl(98, __v.clone());
}
{ let __v = rx_compile(&(k(516)), 0)?;
set_gl(99, __v.clone());
}
{ let __v = rx_compile(&(k(517)), 0)?;
set_gl(100, __v.clone());
}
{ let __v = rx_compile(&(k(518)), 0)?;
set_gl(101, __v.clone());
}
{ let __v = rx_compile(&(k(519)), as_i(&P::Int(2))? as u32)?;
set_gl(102, __v.clone());
}
{ let __v = rx_compile(&(k(520)), 0)?;
set_gl(103, __v.clone());
}
{ let __v = rx_compile(&(k(521)), 0)?;
set_gl(104, __v.clone());
}
{ let __v = rx_compile(&(k(522)), 0)?;
set_gl(105, __v.clone());
}
{ let __v = rx_compile(&(k(523)), 0)?;
set_gl(106, __v.clone());
}
{ let __v = rx_compile(&(k(524)), 0)?;
set_gl(107, __v.clone());
}
{ let __v = rx_compile(&(k(525)), 0)?;
set_gl(108, __v.clone());
}
{ let __v = rx_compile(&(k(526)), 0)?;
set_gl(109, __v.clone());
}
{ let __v = rx_compile(&(k(527)), 0)?;
set_gl(110, __v.clone());
}
{ let __v = rx_compile(&(k(528)), 0)?;
set_gl(111, __v.clone());
}
{ let __v = rx_compile(&(k(529)), 0)?;
set_gl(112, __v.clone());
}
{ let __v = rx_compile(&(k(530)), as_i(&P::Int(2))? as u32)?;
set_gl(113, __v.clone());
}
{ let __v = rx_compile(&(k(531)), 0)?;
set_gl(114, __v.clone());
}
{ let __v = rx_compile(&(k(532)), 0)?;
set_gl(115, __v.clone());
}
{ let __v = rx_compile(&(k(533)), 0)?;
set_gl(116, __v.clone());
}
{ let __v = rx_compile(&(k(534)), 0)?;
set_gl(117, __v.clone());
}
{ let __v = rx_compile(&(k(535)), 0)?;
set_gl(118, __v.clone());
}
{ let __v = rx_compile(&(k(536)), 0)?;
set_gl(119, __v.clone());
}
{ let __v = rx_compile(&(k(537)), 0)?;
set_gl(120, __v.clone());
}
{ let __v = rx_compile(&(k(538)), 0)?;
set_gl(121, __v.clone());
}
{ let __v = rx_compile(&(k(539)), 0)?;
set_gl(122, __v.clone());
}
{ let __v = rx_compile(&(k(540)), 0)?;
set_gl(123, __v.clone());
}
{ let __v = rx_compile(&(k(541)), 0)?;
set_gl(124, __v.clone());
}
{ let __v = rx_compile(&(k(542)), 0)?;
set_gl(125, __v.clone());
}
{ let __v = rx_compile(&(k(543)), 0)?;
set_gl(126, __v.clone());
}
{ let __v = rx_compile(&(k(544)), 0)?;
set_gl(127, __v.clone());
}
{ let __v = rx_compile(&(k(545)), 0)?;
set_gl(128, __v.clone());
}
{ let __v = rx_compile(&(k(546)), 0)?;
set_gl(129, __v.clone());
}
{ let __v = rx_compile(&(k(547)), 0)?;
set_gl(130, __v.clone());
}
{ let __v = rx_compile(&(k(548)), 0)?;
set_gl(131, __v.clone());
}
{ let __v = rx_compile(&(k(549)), 0)?;
set_gl(132, __v.clone());
}
{ let __v = rx_compile(&(k(550)), 0)?;
set_gl(133, __v.clone());
}
{ let __v = rx_compile(&(k(551)), 0)?;
set_gl(134, __v.clone());
}
{ let __v = rx_compile(&(k(552)), 0)?;
set_gl(135, __v.clone());
}
{ let __v = rx_compile(&(k(553)), 0)?;
set_gl(136, __v.clone());
}
{ let __v = rx_compile(&(k(554)), 0)?;
set_gl(137, __v.clone());
}
{ let __v = rx_compile(&(k(555)), 0)?;
set_gl(138, __v.clone());
}
{ let __v = rx_compile(&(k(556)), 0)?;
set_gl(139, __v.clone());
}
{ let __v = rx_compile(&(k(557)), 0)?;
set_gl(140, __v.clone());
}
{ let __v = rx_compile(&(k(558)), 0)?;
set_gl(141, __v.clone());
}
{ let __v = rx_compile(&(k(559)), 0)?;
set_gl(142, __v.clone());
}
{ let __v = rx_compile(&(k(560)), 0)?;
set_gl(143, __v.clone());
}
{ let __v = rx_compile(&(k(561)), 0)?;
set_gl(144, __v.clone());
}
{ let __v = rx_compile(&(k(562)), 0)?;
set_gl(145, __v.clone());
}
{ let __v = rx_compile(&(k(563)), 0)?;
set_gl(146, __v.clone());
}
{ let __v = rx_compile(&(k(564)), 0)?;
set_gl(147, __v.clone());
}
{ let __v = rx_compile(&(k(565)), 0)?;
set_gl(148, __v.clone());
}
{ let __v = rx_compile(&(k(566)), 0)?;
set_gl(149, __v.clone());
}
{ let __v = rx_compile(&(k(567)), as_i(&P::Int(2))? as u32)?;
set_gl(150, __v.clone());
}
{ let __v = rx_compile(&(k(568)), as_i(&P::Int(2))? as u32)?;
set_gl(151, __v.clone());
}
{ let __v = rx_compile(&(k(569)), as_i(&P::Int(2))? as u32)?;
set_gl(152, __v.clone());
}
{ let __v = rx_compile(&(k(570)), 0)?;
set_gl(153, __v.clone());
}
{ let __v = rx_compile(&(k(571)), 0)?;
set_gl(154, __v.clone());
}
{ let __v = rx_compile(&(k(572)), 0)?;
set_gl(155, __v.clone());
}
{ let __v = rx_compile(&(k(573)), 0)?;
set_gl(156, __v.clone());
}
{ let __v = rx_compile(&(k(574)), 0)?;
set_gl(157, __v.clone());
}
{ let __v = rx_compile(&(k(575)), 0)?;
set_gl(158, __v.clone());
}
{ let __v = rx_compile(&(k(576)), 0)?;
set_gl(159, __v.clone());
}
{ let __v = rx_compile(&(k(577)), as_i(&P::Int(2))? as u32)?;
set_gl(160, __v.clone());
}
{ let __v = rx_compile(&(k(578)), 0)?;
set_gl(161, __v.clone());
}
{ let __v = rx_compile(&(k(579)), 0)?;
set_gl(162, __v.clone());
}
{ let __v = rx_compile(&(k(580)), 0)?;
set_gl(163, __v.clone());
}
{ let __v = rx_compile(&(k(581)), 0)?;
set_gl(164, __v.clone());
}
{ let __v = rx_compile(&(k(582)), 0)?;
set_gl(165, __v.clone());
}
{ let __v = rx_compile(&(k(583)), 0)?;
set_gl(166, __v.clone());
}
{ let __v = rx_compile(&(k(584)), as_i(&P::Int(2))? as u32)?;
set_gl(167, __v.clone());
}
{ let __v = rx_compile(&(k(585)), 0)?;
set_gl(168, __v.clone());
}
{ let __v = rx_compile(&(k(586)), 0)?;
set_gl(169, __v.clone());
}
{ let __v = rx_compile(&(k(587)), as_i(&P::Int(2))? as u32)?;
set_gl(170, __v.clone());
}
{ let __v = rx_compile(&(k(588)), 0)?;
set_gl(171, __v.clone());
}
{ let __v = rx_compile(&(k(589)), as_i(&P::Int(2))? as u32)?;
set_gl(172, __v.clone());
}
{ let __v = rx_compile(&(k(590)), 0)?;
set_gl(173, __v.clone());
}
{ let __v = rx_compile(&(k(591)), 0)?;
set_gl(174, __v.clone());
}
{ let __v = rx_compile(&(k(592)), as_i(&P::Int(2))? as u32)?;
set_gl(175, __v.clone());
}
{ let __v = rx_compile(&(k(593)), 0)?;
set_gl(176, __v.clone());
}
{ let __v = rx_compile(&(k(594)), 0)?;
set_gl(177, __v.clone());
}
{ let __v = rx_compile(&(k(595)), 0)?;
set_gl(178, __v.clone());
}
{ let __v = rx_compile(&(k(596)), 0)?;
set_gl(179, __v.clone());
}
{ let __v = rx_compile(&(k(597)), 0)?;
set_gl(180, __v.clone());
}
{ let __v = rx_compile(&(k(598)), 0)?;
set_gl(181, __v.clone());
}
{ let __v = rx_compile(&(k(599)), 0)?;
set_gl(182, __v.clone());
}
{ let __v = rx_compile(&(k(600)), 0)?;
set_gl(183, __v.clone());
}
{ let __v = rx_compile(&(k(601)), 0)?;
set_gl(184, __v.clone());
}
{ let __v = rx_compile(&(k(602)), 0)?;
set_gl(185, __v.clone());
}
{ let __v = rx_compile(&(k(603)), 0)?;
set_gl(186, __v.clone());
}
{ let __v = rx_compile(&(k(604)), 0)?;
set_gl(187, __v.clone());
}
{ let __v = rx_compile(&(k(605)), 0)?;
set_gl(188, __v.clone());
}
{ let __v = rx_compile(&(k(606)), 0)?;
set_gl(189, __v.clone());
}
{ let __v = rx_compile(&(k(607)), 0)?;
set_gl(190, __v.clone());
}
{ let __v = rx_compile(&(k(608)), 0)?;
set_gl(191, __v.clone());
}
{ let __v = rx_compile(&(k(609)), 0)?;
set_gl(192, __v.clone());
}
{ let __v = rx_compile(&(k(610)), 0)?;
set_gl(193, __v.clone());
}
{ let __v = rx_compile(&(k(611)), 0)?;
set_gl(194, __v.clone());
}
{ let __v = rx_compile(&(k(612)), 0)?;
set_gl(195, __v.clone());
}
{ let __v = rx_compile(&(k(613)), 0)?;
set_gl(196, __v.clone());
}
{ let __v = rx_compile(&(k(614)), 0)?;
set_gl(197, __v.clone());
}
{ let __v = rx_compile(&(k(615)), 0)?;
set_gl(198, __v.clone());
}
{ let __v = rx_compile(&(k(616)), 0)?;
set_gl(199, __v.clone());
}
{ let __v = rx_compile(&(k(617)), as_i(&P::Int(2))? as u32)?;
set_gl(200, __v.clone());
}
{ let __v = rx_compile(&(k(618)), 0)?;
set_gl(201, __v.clone());
}
{ let __v = rx_compile(&(k(619)), 0)?;
set_gl(202, __v.clone());
}
{ let __v = rx_compile(&(k(620)), 0)?;
set_gl(203, __v.clone());
}
{ let __v = rx_compile(&(k(621)), 0)?;
set_gl(204, __v.clone());
}
{ let __v = rx_compile(&(k(622)), 0)?;
set_gl(205, __v.clone());
}
{ let __v = rx_compile(&(k(623)), 0)?;
set_gl(206, __v.clone());
}
{ let __v = rx_compile(&(k(624)), 0)?;
set_gl(207, __v.clone());
}
{ let __v = rx_compile(&(k(625)), 0)?;
set_gl(208, __v.clone());
}
{ let __v = rx_compile(&(k(626)), 0)?;
set_gl(209, __v.clone());
}
{ let __v = rx_compile(&(k(627)), 0)?;
set_gl(210, __v.clone());
}
{ let __v = rx_compile(&(k(628)), 0)?;
set_gl(211, __v.clone());
}
{ let __v = rx_compile(&(k(629)), 0)?;
set_gl(212, __v.clone());
}
{ let __v = rx_compile(&(k(630)), 0)?;
set_gl(213, __v.clone());
}
{ let __v = rx_compile(&(k(631)), 0)?;
set_gl(214, __v.clone());
}
{ let __v = rx_compile(&(k(632)), 0)?;
set_gl(215, __v.clone());
}
{ let __v = rx_compile(&(k(633)), 0)?;
set_gl(216, __v.clone());
}
{ let __v = rx_compile(&(k(1)), 0)?;
set_gl(217, __v.clone());
}
{ let __v = rx_compile(&(k(634)), 0)?;
set_gl(218, __v.clone());
}
{ let __v = rx_compile(&(k(635)), 0)?;
set_gl(219, __v.clone());
}
{ let __v = rx_compile(&(k(636)), 0)?;
set_gl(220, __v.clone());
}
{ let __v = rx_compile(&(k(637)), 0)?;
set_gl(221, __v.clone());
}
{ let __v = rx_compile(&(k(638)), 0)?;
set_gl(222, __v.clone());
}
{ let __v = rx_compile(&(k(639)), 0)?;
set_gl(223, __v.clone());
}
{ let __v = rx_compile(&(k(640)), 0)?;
set_gl(224, __v.clone());
}
{ let __v = rx_compile(&(k(641)), 0)?;
set_gl(225, __v.clone());
}
{ let __v = rx_compile(&(k(642)), 0)?;
set_gl(226, __v.clone());
}
{ let __v = rx_compile(&(k(643)), as_i(&P::Int(2))? as u32)?;
set_gl(227, __v.clone());
}
{ let __v = rx_compile(&(k(644)), 0)?;
set_gl(228, __v.clone());
}
{ let __v = rx_compile(&(k(645)), as_i(&P::Int(2))? as u32)?;
set_gl(229, __v.clone());
}
{ let __v = rx_compile(&(k(646)), 0)?;
set_gl(230, __v.clone());
}
{ let __v = rx_compile(&(k(647)), 0)?;
set_gl(231, __v.clone());
}
{ let __v = rx_compile(&(k(648)), 0)?;
set_gl(232, __v.clone());
}
{ let __v = rx_compile(&(k(649)), 0)?;
set_gl(233, __v.clone());
}
{ let __v = rx_compile(&(k(650)), 0)?;
set_gl(234, __v.clone());
}
{ let __v = rx_compile(&(k(651)), 0)?;
set_gl(235, __v.clone());
}
{ let __v = rx_compile(&(k(652)), 0)?;
set_gl(236, __v.clone());
}
{ let __v = rx_compile(&(k(653)), 0)?;
set_gl(237, __v.clone());
}
{ let __v = rx_compile(&(k(654)), 0)?;
set_gl(238, __v.clone());
}
{ let __v = rx_compile(&(k(655)), 0)?;
set_gl(239, __v.clone());
}
{ let __v = rx_compile(&(k(656)), 0)?;
set_gl(240, __v.clone());
}
{ let __v = rx_compile(&(k(657)), 0)?;
set_gl(241, __v.clone());
}
{ let __v = rx_compile(&(k(658)), 0)?;
set_gl(242, __v.clone());
}
{ let __v = rx_compile(&(k(659)), 0)?;
set_gl(243, __v.clone());
}
{ let __v = rx_compile(&(k(660)), 0)?;
set_gl(244, __v.clone());
}
{ let __v = rx_compile(&(k(661)), 0)?;
set_gl(245, __v.clone());
}
{ let __v = rx_compile(&(k(662)), 0)?;
set_gl(246, __v.clone());
}
{ let __v = rx_compile(&(k(663)), 0)?;
set_gl(247, __v.clone());
}
{ let __v = rx_compile(&(k(664)), 0)?;
set_gl(248, __v.clone());
}
{ let __v = gl(0);
set_gl(249, __v.clone());
}
{ let __v = gl(1);
set_gl(250, __v.clone());
}
{ let __v = gl(2);
set_gl(251, __v.clone());
}
{ let __v = gl(3);
set_gl(252, __v.clone());
}
{ let __v = gl(4);
set_gl(253, __v.clone());
}
{ let __v = list(vec![tup(vec![k(665), gl(5)]), tup(vec![k(666), gl(6)]), tup(vec![k(667), gl(7)]), tup(vec![k(668), gl(8)]), tup(vec![k(253), gl(9)]), tup(vec![k(669), gl(10)]), tup(vec![k(670), gl(11)]), tup(vec![k(671), gl(12)]), tup(vec![k(273), gl(13)]), tup(vec![k(672), gl(14)]), tup(vec![k(673), gl(15)]), tup(vec![k(674), gl(16)]), tup(vec![k(675), gl(17)]), tup(vec![k(278), gl(18)])]);
set_gl(254, __v.clone());
}
{ let __v = gl(19);
set_gl(255, __v.clone());
}
{ let __v = k(676);
set_gl(256, __v.clone());
}
{ let __v = rx_compile(&(add(&(add(&(k(677)), glr(256))?), &(k(678)))?), 0)?;
set_gl(257, __v.clone());
}
{ let __v = gl(20);
set_gl(258, __v.clone());
}
{ let __v = gl(21);
set_gl(259, __v.clone());
}
{ let __v = gl(22);
set_gl(260, __v.clone());
}
{ let __v = gl(23);
set_gl(261, __v.clone());
}
{ let __v = list(vec![P::Bool(false)]);
set_gl(262, __v.clone());
}
{ let __v = gl(24);
set_gl(263, __v.clone());
}
{ let __v = gl(25);
set_gl(264, __v.clone());
}
{ let __v = list(vec![P::None]);
set_gl(265, __v.clone());
}
{ let __v = list(vec![]);
set_gl(266, __v.clone());
}
{ let __v = k(679);
set_gl(267, __v.clone());
}
{ let __v = dict_from(vec![(k(680), add(glr(267), &(k(681)))?), (k(141), gl(267))])?;
set_gl(268, __v.clone());
}
{ let __v = gl(26);
set_gl(269, __v.clone());
}
{ let __v = gl(27);
set_gl(270, __v.clone());
}
{ let __v = gl(28);
set_gl(271, __v.clone());
}
{ let __v = k(682);
set_gl(272, __v.clone());
}
{ let __v = dict_from(vec![(k(683), P::Bool(true)), (k(684), P::Bool(true)), (k(685), P::Bool(true)), (k(686), P::Bool(true)), (k(687), P::Bool(true)), (k(688), P::Bool(true)), (k(689), P::Bool(false)), (k(690), P::Bool(true)), (k(691), P::Bool(true)), (k(692), P::Bool(true)), (k(693), P::Bool(true)), (k(694), P::Bool(true)), (k(695), P::Bool(true)), (k(696), P::Bool(true)), (k(697), P::Bool(true)), (k(698), P::Bool(true)), (k(699), P::Bool(true)), (k(700), P::Bool(true)), (k(701), P::Bool(false)), (k(702), P::Bool(true)), (k(703), P::Bool(true)), (k(704), P::Bool(true)), (k(705), P::Bool(false)), (k(706), P::Bool(true)), (k(707), P::Bool(true)), (k(708), P::Bool(true)), (k(709), P::Bool(true)), (k(710), P::Bool(false)), (k(711), P::Bool(false)), (k(712), P::Bool(true)), (k(713), P::Bool(false)), (k(714), P::Bool(true)), (k(715), P::Bool(false)), (k(716), P::Bool(true)), (k(717), P::Bool(true)), (k(718), P::Bool(true)), (k(719), P::Bool(true)), (k(720), P::Bool(true)), (k(721), P::Bool(true)), (k(722), P::Bool(true)), (k(723), P::Bool(true)), (k(724), P::Bool(true)), (k(725), P::Bool(true)), (k(726), P::Bool(true)), (k(727), P::Bool(true)), (k(728), P::Bool(false)), (k(729), P::Bool(true)), (k(730), P::Bool(true)), (k(731), P::Bool(true)), (k(732), P::Bool(false)), (k(733), P::Bool(true)), (k(734), P::Bool(true)), (k(735), P::Bool(true)), (k(736), P::Bool(true)), (k(737), P::Bool(true)), (k(738), P::Bool(true)), (k(739), P::Bool(true)), (k(740), P::Bool(true)), (k(741), P::Bool(false)), (k(742), P::Bool(true)), (k(743), P::Bool(true)), (k(744), P::Bool(true)), (k(745), P::Bool(true)), (k(746), P::Bool(true)), (k(747), P::Bool(true)), (k(748), P::Bool(true)), (k(749), P::Bool(true)), (k(750), P::Bool(true)), (k(751), P::Bool(true)), (k(752), P::Bool(true)), (k(753), P::Bool(true)), (k(754), P::Bool(true)), (k(755), P::Bool(true)), (k(756), P::Bool(true)), (k(757), P::Bool(true)), (k(758), P::Bool(true)), (k(759), P::Bool(true)), (k(760), P::Bool(true)), (k(761), P::Bool(true)), (k(762), P::Bool(true)), (k(763), P::Bool(true)), (k(764), P::Bool(true)), (k(765), P::Bool(true)), (k(766), P::Bool(true)), (k(767), P::Bool(false)), (k(768), P::Bool(true)), (k(769), P::Bool(true)), (k(770), P::Bool(true)), (k(771), P::Bool(true)), (k(772), P::Bool(true)), (k(773), P::Bool(true)), (k(774), P::Bool(true)), (k(775), P::Bool(true)), (k(776), P::Bool(false)), (k(777), P::Bool(true)), (k(778), P::Bool(true)), (k(779), P::Bool(true)), (k(780), P::Bool(true)), (k(781), P::Bool(true)), (k(782), P::Bool(true)), (k(783), P::Bool(true)), (k(784), P::Bool(true)), (k(785), P::Bool(true)), (k(786), P::Bool(false)), (k(787), P::Bool(true)), (k(788), P::Bool(false)), (k(789), P::Bool(true)), (k(790), P::Bool(true)), (k(791), P::Bool(true)), (k(792), P::Bool(true)), (k(793), P::Bool(true)), (k(794), P::Bool(true)), (k(795), P::Bool(true)), (k(796), P::Bool(false)), (k(797), P::Bool(true)), (k(798), P::Bool(false)), (k(799), P::Bool(true)), (k(800), P::Bool(true)), (k(801), P::Bool(true)), (k(802), P::Bool(true)), (k(803), P::Bool(true)), (k(804), P::Bool(true)), (k(805), P::Bool(true)), (k(806), P::Bool(true)), (k(807), P::Bool(true)), (k(808), P::Bool(true)), (k(809), P::Bool(true)), (k(810), P::Bool(false)), (k(811), P::Bool(true)), (k(812), P::Bool(false)), (k(813), P::Bool(true)), (k(814), P::Bool(true)), (k(815), P::Bool(true)), (k(816), P::Bool(true)), (k(817), P::Bool(true)), (k(818), P::Bool(true)), (k(819), P::Bool(true)), (k(820), P::Bool(false)), (k(821), P::Bool(true)), (k(822), P::Bool(false)), (k(823), P::Bool(true)), (k(824), P::Bool(true)), (k(825), P::Bool(true)), (k(826), P::Bool(false)), (k(827), P::Bool(true)), (k(828), P::Bool(true)), (k(829), P::Bool(true)), (k(830), P::Bool(true)), (k(831), P::Bool(true)), (k(832), P::Bool(true)), (k(833), P::Bool(true)), (k(834), P::Bool(true)), (k(835), P::Bool(true)), (k(836), P::Bool(true)), (k(837), P::Bool(true)), (k(838), P::Bool(true)), (k(839), P::Bool(false)), (k(840), P::Bool(true)), (k(841), P::Bool(true)), (k(842), P::Bool(false)), (k(843), P::Bool(true)), (k(844), P::Bool(false)), (k(845), P::Bool(true)), (k(846), P::Bool(true)), (k(847), P::Bool(false)), (k(848), P::Bool(true)), (k(849), P::Bool(true)), (k(850), P::Bool(true)), (k(851), P::Bool(false)), (k(852), P::Bool(true)), (k(853), P::Bool(true)), (k(854), P::Bool(true)), (k(855), P::Bool(true)), (k(856), P::Bool(true)), (k(857), P::Bool(true)), (k(858), P::Bool(true)), (k(859), P::Bool(false)), (k(860), P::Bool(false)), (k(861), P::Bool(true)), (k(862), P::Bool(true)), (k(863), P::Bool(true)), (k(864), P::Bool(true)), (k(865), P::Bool(true)), (k(866), P::Bool(true)), (k(867), P::Bool(true)), (k(868), P::Bool(false)), (k(869), P::Bool(false)), (k(870), P::Bool(false)), (k(871), P::Bool(false)), (k(872), P::Bool(true)), (k(873), P::Bool(true)), (k(874), P::Bool(true)), (k(875), P::Bool(true)), (k(876), P::Bool(true)), (k(877), P::Bool(true)), (k(878), P::Bool(true)), (k(879), P::Bool(true)), (k(880), P::Bool(true)), (k(881), P::Bool(true)), (k(882), P::Bool(true)), (k(883), P::Bool(true)), (k(884), P::Bool(true)), (k(885), P::Bool(true)), (k(886), P::Bool(true)), (k(887), P::Bool(true)), (k(888), P::Bool(true)), (k(889), P::Bool(true)), (k(890), P::Bool(true)), (k(891), P::Bool(true)), (k(892), P::Bool(false)), (k(893), P::Bool(true)), (k(894), P::Bool(true)), (k(895), P::Bool(true)), (k(896), P::Bool(true)), (k(897), P::Bool(true)), (k(898), P::Bool(true)), (k(899), P::Bool(false)), (k(900), P::Bool(true)), (k(901), P::Bool(true)), (k(902), P::Bool(true)), (k(903), P::Bool(true)), (k(904), P::Bool(true)), (k(905), P::Bool(true)), (k(906), P::Bool(true)), (k(907), P::Bool(true)), (k(908), P::Bool(true)), (k(909), P::Bool(true)), (k(910), P::Bool(true)), (k(911), P::Bool(false)), (k(912), P::Bool(false)), (k(913), P::Bool(false)), (k(914), P::Bool(false)), (k(915), P::Bool(true)), (k(916), P::Bool(true)), (k(917), P::Bool(true)), (k(918), P::Bool(true)), (k(919), P::Bool(false)), (k(920), P::Bool(true)), (k(921), P::Bool(true)), (k(922), P::Bool(true)), (k(923), P::Bool(true)), (k(924), P::Bool(true)), (k(925), P::Bool(true)), (k(926), P::Bool(true)), (k(927), P::Bool(true)), (k(928), P::Bool(true)), (k(929), P::Bool(true)), (k(930), P::Bool(false)), (k(931), P::Bool(true)), (k(932), P::Bool(true)), (k(933), P::Bool(true)), (k(934), P::Bool(true)), (k(935), P::Bool(true)), (k(936), P::Bool(true)), (k(937), P::Bool(true)), (k(938), P::Bool(false)), (k(939), P::Bool(true)), (k(940), P::Bool(true)), (k(941), P::Bool(true)), (k(942), P::Bool(true)), (k(943), P::Bool(true)), (k(944), P::Bool(true)), (k(945), P::Bool(true)), (k(946), P::Bool(true)), (k(947), P::Bool(true)), (k(948), P::Bool(true)), (k(949), P::Bool(true)), (k(950), P::Bool(true)), (k(951), P::Bool(true)), (k(952), P::Bool(true)), (k(953), P::Bool(true)), (k(954), P::Bool(true)), (k(955), P::Bool(true)), (k(956), P::Bool(false)), (k(957), P::Bool(true)), (k(958), P::Bool(true)), (k(959), P::Bool(true)), (k(960), P::Bool(true)), (k(961), P::Bool(false)), (k(962), P::Bool(false)), (k(963), P::Bool(false)), (k(964), P::Bool(false)), (k(965), P::Bool(false)), (k(966), P::Bool(false)), (k(967), P::Bool(false)), (k(968), P::Bool(true)), (k(969), P::Bool(false)), (k(970), P::Bool(true)), (k(971), P::Bool(false)), (k(972), P::Bool(true)), (k(973), P::Bool(true)), (k(974), P::Bool(true)), (k(975), P::Bool(true)), (k(976), P::Bool(true)), (k(977), P::Bool(true)), (k(978), P::Bool(false)), (k(979), P::Bool(true)), (k(980), P::Bool(true)), (k(981), P::Bool(true)), (k(982), P::Bool(true)), (k(983), P::Bool(true)), (k(984), P::Bool(true)), (k(985), P::Bool(false)), (k(986), P::Bool(true)), (k(987), P::Bool(true)), (k(988), P::Bool(true)), (k(989), P::Bool(true)), (k(990), P::Bool(false)), (k(991), P::Bool(true)), (k(992), P::Bool(true)), (k(993), P::Bool(false)), (k(994), P::Bool(true)), (k(995), P::Bool(true)), (k(996), P::Bool(false)), (k(997), P::Bool(true)), (k(998), P::Bool(true)), (k(999), P::Bool(true)), (k(1000), P::Bool(true)), (k(1001), P::Bool(false)), (k(1002), P::Bool(true)), (k(1003), P::Bool(true)), (k(1004), P::Bool(true)), (k(1005), P::Bool(true)), (k(1006), P::Bool(true)), (k(1007), P::Bool(false)), (k(1008), P::Bool(true)), (k(1009), P::Bool(true)), (k(1010), P::Bool(true)), (k(1011), P::Bool(false)), (k(1012), P::Bool(false)), (k(1013), P::Bool(true)), (k(1014), P::Bool(true)), (k(1015), P::Bool(true)), (k(1016), P::Bool(true)), (k(1017), P::Bool(true)), (k(1018), P::Bool(true)), (k(1019), P::Bool(true)), (k(1020), P::Bool(true)), (k(1021), P::Bool(true)), (k(1022), P::Bool(true)), (k(1023), P::Bool(false)), (k(1024), P::Bool(true)), (k(1025), P::Bool(true)), (k(1026), P::Bool(true)), (k(1027), P::Bool(true)), (k(1028), P::Bool(true)), (k(1029), P::Bool(true)), (k(1030), P::Bool(false)), (k(1031), P::Bool(true)), (k(1032), P::Bool(true)), (k(1033), P::Bool(true)), (k(1034), P::Bool(true)), (k(1035), P::Bool(true)), (k(1036), P::Bool(true)), (k(1037), P::Bool(true)), (k(1038), P::Bool(false)), (k(1039), P::Bool(false)), (k(1040), P::Bool(true)), (k(1041), P::Bool(true)), (k(1042), P::Bool(false)), (k(1043), P::Bool(true)), (k(1044), P::Bool(false)), (k(1045), P::Bool(true)), (k(1046), P::Bool(true)), (k(1047), P::Bool(true)), (k(1048), P::Bool(true)), (k(1049), P::Bool(true)), (k(1050), P::Bool(true)), (k(1051), P::Bool(false)), (k(1052), P::Bool(true)), (k(1053), P::Bool(false)), (k(1054), P::Bool(true)), (k(1055), P::Bool(true)), (k(1056), P::Bool(true)), (k(1057), P::Bool(true)), (k(1058), P::Bool(true)), (k(1059), P::Bool(true)), (k(1060), P::Bool(true)), (k(1061), P::Bool(true)), (k(1062), P::Bool(true)), (k(1063), P::Bool(true)), (k(1064), P::Bool(false)), (k(1065), P::Bool(true)), (k(1066), P::Bool(true)), (k(1067), P::Bool(true)), (k(1068), P::Bool(true)), (k(1069), P::Bool(true)), (k(1070), P::Bool(true)), (k(1071), P::Bool(true)), (k(1072), P::Bool(true)), (k(1073), P::Bool(true)), (k(1074), P::Bool(true)), (k(1075), P::Bool(true)), (k(1076), P::Bool(true)), (k(1077), P::Bool(true)), (k(1078), P::Bool(false)), (k(1079), P::Bool(false)), (k(1080), P::Bool(true)), (k(1081), P::Bool(true)), (k(1082), P::Bool(true)), (k(1083), P::Bool(true)), (k(1084), P::Bool(true)), (k(1085), P::Bool(true)), (k(1086), P::Bool(true)), (k(1087), P::Bool(true)), (k(1088), P::Bool(true)), (k(1089), P::Bool(false)), (k(1090), P::Bool(true)), (k(1091), P::Bool(true)), (k(1092), P::Bool(true)), (k(1093), P::Bool(true)), (k(1094), P::Bool(true)), (k(1095), P::Bool(true)), (k(1096), P::Bool(true)), (k(1097), P::Bool(true)), (k(1098), P::Bool(true)), (k(1099), P::Bool(true)), (k(1100), P::Bool(true)), (k(1101), P::Bool(true)), (k(1102), P::Bool(true)), (k(1103), P::Bool(false)), (k(1104), P::Bool(true)), (k(1105), P::Bool(false)), (k(1106), P::Bool(true)), (k(1107), P::Bool(true)), (k(1108), P::Bool(true)), (k(1109), P::Bool(true)), (k(1110), P::Bool(true)), (k(1111), P::Bool(true)), (k(1112), P::Bool(true)), (k(1113), P::Bool(true)), (k(1114), P::Bool(true)), (k(1115), P::Bool(true)), (k(1116), P::Bool(true)), (k(1117), P::Bool(true)), (k(1118), P::Bool(false)), (k(1119), P::Bool(false)), (k(1120), P::Bool(true)), (k(1121), P::Bool(false)), (k(1122), P::Bool(true)), (k(1123), P::Bool(true)), (k(1124), P::Bool(true)), (k(1125), P::Bool(true)), (k(1126), P::Bool(false)), (k(1127), P::Bool(false)), (k(1128), P::Bool(true)), (k(1129), P::Bool(true)), (k(1130), P::Bool(true)), (k(1131), P::Bool(true)), (k(1132), P::Bool(true)), (k(1133), P::Bool(true)), (k(1134), P::Bool(true)), (k(1135), P::Bool(true)), (k(1136), P::Bool(true)), (k(1137), P::Bool(true)), (k(1138), P::Bool(true)), (k(1139), P::Bool(true)), (k(1140), P::Bool(true)), (k(1141), P::Bool(false)), (k(1142), P::Bool(true)), (k(1143), P::Bool(true)), (k(1144), P::Bool(true)), (k(1145), P::Bool(true)), (k(1146), P::Bool(true)), (k(1147), P::Bool(true)), (k(1148), P::Bool(true)), (k(1149), P::Bool(true)), (k(1150), P::Bool(true)), (k(1151), P::Bool(true)), (k(1152), P::Bool(true)), (k(1153), P::Bool(true)), (k(1154), P::Bool(true)), (k(1155), P::Bool(true)), (k(1156), P::Bool(true)), (k(1157), P::Bool(true)), (k(1158), P::Bool(true)), (k(1159), P::Bool(true)), (k(1160), P::Bool(true)), (k(1161), P::Bool(true)), (k(1162), P::Bool(true)), (k(1163), P::Bool(true)), (k(1164), P::Bool(true)), (k(1165), P::Bool(true)), (k(1166), P::Bool(true)), (k(1167), P::Bool(true)), (k(1168), P::Bool(true)), (k(1169), P::Bool(true)), (k(1170), P::Bool(true)), (k(1171), P::Bool(false)), (k(1172), P::Bool(true)), (k(1173), P::Bool(true)), (k(1174), P::Bool(true)), (k(1175), P::Bool(true)), (k(1176), P::Bool(true)), (k(1177), P::Bool(true)), (k(1178), P::Bool(true)), (k(1179), P::Bool(true)), (k(1180), P::Bool(true)), (k(1181), P::Bool(true)), (k(1182), P::Bool(true)), (k(1183), P::Bool(true)), (k(1184), P::Bool(true)), (k(1185), P::Bool(false)), (k(1186), P::Bool(true)), (k(1187), P::Bool(true)), (k(1188), P::Bool(true)), (k(1189), P::Bool(true)), (k(1190), P::Bool(true)), (k(1191), P::Bool(true)), (k(1192), P::Bool(true)), (k(1193), P::Bool(false)), (k(1194), P::Bool(false)), (k(1195), P::Bool(true)), (k(1196), P::Bool(true)), (k(1197), P::Bool(true)), (k(1198), P::Bool(true)), (k(1199), P::Bool(true)), (k(1200), P::Bool(true)), (k(1201), P::Bool(true)), (k(1202), P::Bool(true)), (k(1203), P::Bool(true)), (k(1204), P::Bool(true)), (k(1205), P::Bool(false)), (k(1206), P::Bool(true)), (k(1207), P::Bool(true)), (k(1208), P::Bool(false)), (k(1209), P::Bool(true)), (k(1210), P::Bool(true)), (k(1211), P::Bool(true)), (k(1212), P::Bool(true)), (k(1213), P::Bool(true)), (k(1214), P::Bool(false)), (k(1215), P::Bool(true)), (k(1216), P::Bool(true)), (k(1217), P::Bool(true)), (k(1218), P::Bool(false)), (k(1219), P::Bool(true)), (k(1220), P::Bool(true)), (k(1221), P::Bool(true)), (k(1222), P::Bool(true)), (k(1223), P::Bool(true)), (k(1224), P::Bool(true)), (k(1225), P::Bool(true)), (k(1226), P::Bool(true)), (k(1227), P::Bool(true)), (k(1228), P::Bool(true)), (k(1229), P::Bool(true)), (k(1230), P::Bool(true)), (k(1231), P::Bool(true)), (k(1232), P::Bool(true)), (k(1233), P::Bool(true)), (k(1234), P::Bool(true)), (k(1235), P::Bool(true)), (k(1236), P::Bool(true)), (k(1237), P::Bool(true)), (k(1238), P::Bool(true)), (k(1239), P::Bool(true)), (k(1240), P::Bool(true)), (k(1241), P::Bool(true)), (k(1242), P::Bool(true)), (k(1243), P::Bool(true)), (k(1244), P::Bool(true)), (k(1245), P::Bool(true)), (k(1246), P::Bool(false)), (k(1247), P::Bool(true)), (k(1248), P::Bool(true)), (k(1249), P::Bool(false)), (k(1250), P::Bool(false)), (k(1251), P::Bool(true)), (k(1252), P::Bool(false)), (k(1253), P::Bool(true)), (k(1254), P::Bool(true)), (k(1255), P::Bool(true)), (k(1256), P::Bool(true)), (k(1257), P::Bool(true)), (k(1258), P::Bool(true)), (k(1259), P::Bool(true)), (k(1260), P::Bool(true)), (k(1261), P::Bool(true)), (k(1262), P::Bool(true)), (k(1263), P::Bool(true)), (k(1264), P::Bool(true)), (k(1265), P::Bool(true)), (k(1266), P::Bool(true)), (k(1267), P::Bool(true)), (k(1268), P::Bool(false)), (k(1269), P::Bool(true)), (k(1270), P::Bool(true)), (k(1271), P::Bool(false)), (k(1272), P::Bool(true)), (k(1273), P::Bool(true)), (k(1274), P::Bool(true)), (k(1275), P::Bool(true)), (k(1276), P::Bool(true)), (k(1277), P::Bool(true)), (k(1278), P::Bool(true)), (k(1279), P::Bool(true)), (k(1280), P::Bool(true)), (k(1281), P::Bool(true)), (k(1282), P::Bool(false)), (k(1283), P::Bool(true)), (k(1284), P::Bool(true)), (k(1285), P::Bool(true)), (k(1286), P::Bool(true)), (k(1287), P::Bool(true)), (k(1288), P::Bool(true)), (k(1289), P::Bool(true)), (k(1290), P::Bool(true)), (k(1291), P::Bool(true)), (k(1292), P::Bool(true)), (k(1293), P::Bool(true)), (k(1294), P::Bool(true)), (k(1295), P::Bool(true)), (k(1296), P::Bool(true)), (k(1297), P::Bool(true)), (k(1298), P::Bool(true)), (k(1299), P::Bool(true)), (k(1300), P::Bool(true)), (k(1301), P::Bool(true)), (k(1302), P::Bool(true)), (k(1303), P::Bool(true)), (k(1304), P::Bool(true)), (k(1305), P::Bool(true)), (k(1306), P::Bool(true)), (k(1307), P::Bool(true)), (k(1308), P::Bool(true)), (k(1309), P::Bool(true)), (k(1310), P::Bool(false)), (k(1311), P::Bool(true)), (k(1312), P::Bool(false)), (k(1313), P::Bool(true)), (k(1314), P::Bool(true)), (k(1315), P::Bool(true)), (k(1316), P::Bool(true)), (k(1317), P::Bool(true)), (k(1318), P::Bool(true)), (k(1319), P::Bool(true)), (k(1320), P::Bool(true)), (k(1321), P::Bool(true)), (k(1322), P::Bool(true)), (k(1323), P::Bool(true)), (k(1324), P::Bool(true)), (k(1325), P::Bool(true)), (k(1326), P::Bool(true)), (k(1327), P::Bool(true)), (k(1328), P::Bool(true)), (k(1329), P::Bool(true)), (k(261), P::Bool(true)), (k(1330), P::Bool(true)), (k(1331), P::Bool(true)), (k(1332), P::Bool(true)), (k(1333), P::Bool(false)), (k(1334), P::Bool(true)), (k(1335), P::Bool(true)), (k(1336), P::Bool(true)), (k(1337), P::Bool(true)), (k(1338), P::Bool(true)), (k(1339), P::Bool(false)), (k(1340), P::Bool(true)), (k(1341), P::Bool(true)), (k(1342), P::Bool(false)), (k(1343), P::Bool(true)), (k(1344), P::Bool(true)), (k(1345), P::Bool(false)), (k(1346), P::Bool(false)), (k(1347), P::Bool(true)), (k(1348), P::Bool(true)), (k(1349), P::Bool(true)), (k(1350), P::Bool(true)), (k(1351), P::Bool(true)), (k(1352), P::Bool(true)), (k(1353), P::Bool(true)), (k(1354), P::Bool(true)), (k(1355), P::Bool(true)), (k(1356), P::Bool(true)), (k(1357), P::Bool(true)), (k(1358), P::Bool(true)), (k(1359), P::Bool(true)), (k(1360), P::Bool(true)), (k(1361), P::Bool(true)), (k(1362), P::Bool(true)), (k(1363), P::Bool(true)), (k(1364), P::Bool(true)), (k(1365), P::Bool(true)), (k(1366), P::Bool(true)), (k(1367), P::Bool(true)), (k(1368), P::Bool(true)), (k(1369), P::Bool(true)), (k(1370), P::Bool(false)), (k(1371), P::Bool(true)), (k(1372), P::Bool(false)), (k(1373), P::Bool(true)), (k(1374), P::Bool(true)), (k(1375), P::Bool(true)), (k(1376), P::Bool(true)), (k(1377), P::Bool(true)), (k(1378), P::Bool(true)), (k(1379), P::Bool(true)), (k(1380), P::Bool(true)), (k(1381), P::Bool(true)), (k(1382), P::Bool(false)), (k(1383), P::Bool(false)), (k(1384), P::Bool(true)), (k(1385), P::Bool(true)), (k(1386), P::Bool(true)), (k(1387), P::Bool(true)), (k(1388), P::Bool(true)), (k(1389), P::Bool(true)), (k(1390), P::Bool(true)), (k(1391), P::Bool(true)), (k(1392), P::Bool(true)), (k(1393), P::Bool(true)), (k(1394), P::Bool(true)), (k(1395), P::Bool(true)), (k(1396), P::Bool(true)), (k(1397), P::Bool(true)), (k(1398), P::Bool(true)), (k(1399), P::Bool(true)), (k(1400), P::Bool(true)), (k(1401), P::Bool(true)), (k(1402), P::Bool(true)), (k(1403), P::Bool(true)), (k(1404), P::Bool(true)), (k(1405), P::Bool(true)), (k(1406), P::Bool(true)), (k(1407), P::Bool(true)), (k(1408), P::Bool(true)), (k(1409), P::Bool(true)), (k(1410), P::Bool(true)), (k(1411), P::Bool(true)), (k(1412), P::Bool(true)), (k(1413), P::Bool(false)), (k(1414), P::Bool(true)), (k(1415), P::Bool(true)), (k(1416), P::Bool(true)), (k(1417), P::Bool(true)), (k(1418), P::Bool(true)), (k(1419), P::Bool(false)), (k(1420), P::Bool(true)), (k(1421), P::Bool(true)), (k(1422), P::Bool(true)), (k(1423), P::Bool(true)), (k(1424), P::Bool(true)), (k(1425), P::Bool(true)), (k(1426), P::Bool(true)), (k(1427), P::Bool(true)), (k(1428), P::Bool(true)), (k(1429), P::Bool(true)), (k(1430), P::Bool(true)), (k(1431), P::Bool(true)), (k(1432), P::Bool(true)), (k(1433), P::Bool(true)), (k(1434), P::Bool(true)), (k(1435), P::Bool(true)), (k(1436), P::Bool(true)), (k(1437), P::Bool(true)), (k(1438), P::Bool(true)), (k(1439), P::Bool(true)), (k(1440), P::Bool(true)), (k(1441), P::Bool(true)), (k(1442), P::Bool(true)), (k(1443), P::Bool(true)), (k(1444), P::Bool(true)), (k(1445), P::Bool(true)), (k(1446), P::Bool(true)), (k(1447), P::Bool(true)), (k(1448), P::Bool(true)), (k(1449), P::Bool(true)), (k(1450), P::Bool(true)), (k(1451), P::Bool(true)), (k(1452), P::Bool(true)), (k(1453), P::Bool(true)), (k(1454), P::Bool(true)), (k(1455), P::Bool(true)), (k(1456), P::Bool(true)), (k(1457), P::Bool(true)), (k(1458), P::Bool(true)), (k(1459), P::Bool(true)), (k(1460), P::Bool(true)), (k(1461), P::Bool(true)), (k(1462), P::Bool(true)), (k(1463), P::Bool(true)), (k(1464), P::Bool(true)), (k(1465), P::Bool(true)), (k(1466), P::Bool(false)), (k(1467), P::Bool(true)), (k(1468), P::Bool(false)), (k(1469), P::Bool(true)), (k(1470), P::Bool(true)), (k(1471), P::Bool(true)), (k(1472), P::Bool(true)), (k(1473), P::Bool(true)), (k(1474), P::Bool(true)), (k(1475), P::Bool(true)), (k(301), P::Bool(true)), (k(1476), P::Bool(true)), (k(1477), P::Bool(true)), (k(1478), P::Bool(true)), (k(1479), P::Bool(true))])?;
set_gl(273, __v.clone());
}
{ let __v = gl(34);
set_gl(274, __v.clone());
}
{ let __v = gl(47);
set_gl(275, __v.clone());
}
{ let __v = gl(48);
set_gl(276, __v.clone());
}
{ let __v = gl(49);
set_gl(277, __v.clone());
}
{ let __v = gl(50);
set_gl(278, __v.clone());
}
{ let __v = gl(51);
set_gl(279, __v.clone());
}
{ let __v = gl(52);
set_gl(280, __v.clone());
}
{ let __v = gl(53);
set_gl(281, __v.clone());
}
{ let __v = gl(54);
set_gl(282, __v.clone());
}
{ let __v = dict_from(vec![])?;
set_gl(283, __v.clone());
}
{ let __v = gl(59);
set_gl(284, __v.clone());
}
{ let __v = k(1480);
set_gl(285, __v.clone());
}
{ let __v = P::Int(8);
set_gl(286, __v.clone());
}
{ let __v = gl(61);
set_gl(287, __v.clone());
}
{ let __v = gl(62);
set_gl(288, __v.clone());
}
{ let __v = gl(75);
set_gl(289, __v.clone());
}
{ let __v = gl(78);
set_gl(290, __v.clone());
}
{ let __v = gl(79);
set_gl(291, __v.clone());
}
{ let __v = gl(80);
set_gl(292, __v.clone());
}
{ let __v = gl(81);
set_gl(293, __v.clone());
}
{ let __v = gl(82);
set_gl(294, __v.clone());
}
{ let __v = gl(83);
set_gl(295, __v.clone());
}
{ let __v = gl(84);
set_gl(296, __v.clone());
}
{ let __v = gl(85);
set_gl(297, __v.clone());
}
{ let __v = gl(86);
set_gl(298, __v.clone());
}
{ let __v = gl(87);
set_gl(299, __v.clone());
}
{ let __v = gl(88);
set_gl(300, __v.clone());
}
{ let __v = gl(89);
set_gl(301, __v.clone());
}
{ let __v = gl(99);
set_gl(302, __v.clone());
}
{ let __v = gl(107);
set_gl(303, __v.clone());
}
{ let __v = gl(112);
set_gl(304, __v.clone());
}
{ let __v = gl(113);
set_gl(305, __v.clone());
}
{ let __v = k(1481);
set_gl(306, __v.clone());
}
{ let __v = rx_compile(&(add(&(add(&(k(1482)), glr(306))?), &(k(1483)))?), 0)?;
set_gl(307, __v.clone());
}
{ let __v = gl(114);
set_gl(308, __v.clone());
}
{ let __v = gl(115);
set_gl(309, __v.clone());
}
{ let __v = gl(116);
set_gl(310, __v.clone());
}
{ let __v = gl(117);
set_gl(311, __v.clone());
}
{ let __v = gl(118);
set_gl(312, __v.clone());
}
{ let __v = gl(121);
set_gl(313, __v.clone());
}
{ let __v = gl(122);
set_gl(314, __v.clone());
}
{ let __v = gl(123);
set_gl(315, __v.clone());
}
{ let __v = gl(126);
set_gl(316, __v.clone());
}
{ let __v = list(vec![P::Bool(false)]);
set_gl(317, __v.clone());
}
{ let __v = list(vec![P::Bool(false)]);
set_gl(318, __v.clone());
}
{ let __v = list(vec![P::Bool(false)]);
set_gl(319, __v.clone());
}
{ let __v = gl(130);
set_gl(320, __v.clone());
}
{ let __v = dict_from(vec![])?;
set_gl(321, __v.clone());
}
{ let __v = list(vec![P::None, P::None, P::None]);
set_gl(322, __v.clone());
}
{ let __v = gl(135);
set_gl(323, __v.clone());
}
{ let __v = gl(136);
set_gl(324, __v.clone());
}
{ let __v = gl(137);
set_gl(325, __v.clone());
}
{ let __v = list(vec![tup(vec![k(162), gl(141)]), tup(vec![k(1484), gl(142)]), tup(vec![k(1485), gl(143)]), tup(vec![k(1486), gl(144)])]);
set_gl(326, __v.clone());
}
{ let __v = gl(147);
set_gl(327, __v.clone());
}
{ let __v = gl(150);
set_gl(328, __v.clone());
}
{ let __v = gl(151);
set_gl(329, __v.clone());
}
{ let __v = gl(152);
set_gl(330, __v.clone());
}
{ let __v = gl(153);
set_gl(331, __v.clone());
}
{ let __v = gl(154);
set_gl(332, __v.clone());
}
{ let __v = gl(155);
set_gl(333, __v.clone());
}
{ let __v = gl(157);
set_gl(334, __v.clone());
}
{ let __v = gl(160);
set_gl(335, __v.clone());
}
{ let __v = gl(161);
set_gl(336, __v.clone());
}
{ let __v = gl(164);
set_gl(337, __v.clone());
}
{ let __v = P::Float(f64::from_bits(0x3ff2666666666666));
set_gl(338, __v.clone());
}
{ let __v = gl(176);
set_gl(339, __v.clone());
}
{ let __v = list(vec![P::Bool(false)]);
set_gl(340, __v.clone());
}
{ let __v = list(vec![P::Bool(false)]);
set_gl(341, __v.clone());
}
{ let __v = gl(179);
set_gl(342, __v.clone());
}
{ let __v = gl(224);
set_gl(343, __v.clone());
}
{ let __v = k(1487);
set_gl(344, __v.clone());
}
{ let __v = gl(227);
set_gl(345, __v.clone());
}
{ let __v = gl(228);
set_gl(346, __v.clone());
}
{ let __v = gl(229);
set_gl(347, __v.clone());
}
{ let __v = gl(230);
set_gl(348, __v.clone());
}
{ let __v = gl(233);
set_gl(349, __v.clone());
}
{ let __v = gl(234);
set_gl(350, __v.clone());
}
{ let __v = dict_from(vec![])?;
set_gl(351, __v.clone());
}
{ let __v = rx_compile(&(add(&(add(&(k(1488)), glr(256))?), &(k(1489)))?), 0)?;
set_gl(352, __v.clone());
}
{ let __v = list(vec![P::Bool(true)]);
set_gl(353, __v.clone());
}
{ let __v = gl(246);
set_gl(354, __v.clone());
}
{ let __v = k(1490);
let u3858 = unpack(&__v.clone(), 2)?;
set_gl(355, u3858[0].clone());
set_gl(356, u3858[1].clone());
}
{ let __v = gl(247);
set_gl(357, __v.clone());
}
{ let __v = k(1491);
set_gl(358, __v.clone());
}
{ let __v = maketrans(as_s(&gl(358))?, as_s(&k(1492))?)?;
set_gl(359, __v.clone());
}
{ let __v = bound(&(rx_compile(&(modulo(&(k(1493)), glr(358))?), 0)?), "search");
set_gl(360, __v.clone());
}
{ let __v = rx_compile(&(modulo(&(k(1494)), glr(358))?), as_i(&P::Int(16))? as u32)?;
set_gl(361, __v.clone());
}
{ let __v = rx_compile(&(modulo(&(k(1495)), &(tup(vec![gl(358), gl(358), gl(358)])))?), 0)?;
set_gl(362, __v.clone());
}
{ let __v = fset_from(items(&(tup(vec![P::Type(Ty::Int), P::Type(Ty::Float), P::Type(Ty::Bool), b_type(&(P::None))?])))?)?;
set_gl(363, __v.clone());
}
Ok(()) }
pub fn call_by_name(n: &str, a: &[P]) -> Option<R<P>> { Some(match n {
  "_hwx_bandlabel" => return Some(call(&fv__hwx_bandlabel(), a)),
  "_hwx_catrow" => return Some(call(&fv__hwx_catrow(), a)),
  "_hwx_firsttitle" => return Some(call(&fv__hwx_firsttitle(), a)),
  "t2p_ok" => return Some(call(&fv_t2p_ok(), a)),
  "org_line" => return Some(call(&fv_org_line(), a)),
  "_hf_row" => return Some(call(&fv__hf_row(), a)),
  "_hf_fieldrow" => return Some(call(&fv__hf_fieldrow(), a)),
  "_peel_tight" => return Some(call(&fv__peel_tight(), a)),
  "_hf_runs" => return Some(call(&fv__hf_runs(), a)),
  "_tocref_ids" => return Some(call(&fv__tocref_ids(), a)),
  "page_cut_keep" => return Some(call(&fv_page_cut_keep(), a)),
  "num_family" => return Some(call(&fv_num_family(), a)),
  "_iter_paras" => return Some(call(&fv__iter_paras(), a)),
  "body_style" => return Some(call(&fv_body_style(), a)),
  "_join_cells" => return Some(call(&fv__join_cells(), a)),
  "_cell_text" => return Some(call(&fv__cell_text(), a)),
  "_hwx_src" => return Some(call(&fv__hwx_src(), a)),
  "merge_invisible_columns" => return Some(call(&fv_merge_invisible_columns(), a)),
  "_cell_full" => return Some(call(&fv__cell_full(), a)),
  "_fig_only" => return Some(call(&fv__fig_only(), a)),
  "merge_band_row" => return Some(call(&fv_merge_band_row(), a)),
  "merge_invisible_cells" => return Some(call(&fv_merge_invisible_cells(), a)),
  "_inv_row_loop" => return Some(call(&fv__inv_row_loop(), a)),
  "merge_invisible_rows" => return Some(call(&fv_merge_invisible_rows(), a)),
  "marker_column_list" => return Some(call(&fv_marker_column_list(), a)),
  "_tab_cell" => return Some(call(&fv__tab_cell(), a)),
  "_tab_score" => return Some(call(&fv__tab_score(), a)),
  "tab_tables" => return Some(call(&fv_tab_tables(), a)),
  "toc_table_lines" => return Some(call(&fv_toc_table_lines(), a)),
  "_merge_label_row" => return Some(call(&fv__merge_label_row(), a)),
  "_title_row_ok" => return Some(call(&fv__title_row_ok(), a)),
  "_hwp_titlecell" => return Some(call(&fv__hwp_titlecell(), a)),
  "_hwp_titletab" => return Some(call(&fv__hwp_titletab(), a)),
  "_hwp_artsplit" => return Some(call(&fv__hwp_artsplit(), a)),
  "_hwp_artundo" => return Some(call(&fv__hwp_artundo(), a)),
  "_hwp_titlesplit" => return Some(call(&fv__hwp_titlesplit(), a)),
  "_hwp_mastlabel" => return Some(call(&fv__hwp_mastlabel(), a)),
  "_hwp_embargo" => return Some(call(&fv__hwp_embargo(), a)),
  "_despace" => return Some(call(&fv__despace(), a)),
  "_hwp_closers" => return Some(call(&fv__hwp_closers(), a)),
  "_hwp_brktab" => return Some(call(&fv__hwp_brktab(), a)),
  "degen_tables" => return Some(call(&fv_degen_tables(), a)),
  "_form_like" => return Some(call(&fv__form_like(), a)),
  "_has_content" => return Some(call(&fv__has_content(), a)),
  "_tph_ok" => return Some(call(&fv__tph_ok(), a)),
  "_ulsub_ok" => return Some(call(&fv__ulsub_ok(), a)),
  "_secdot" => return Some(call(&fv__secdot(), a)),
  "_is_heading_text" => return Some(call(&fv__is_heading_text(), a)),
  "_auth_ok" => return Some(call(&fv__auth_ok(), a)),
  "_outkv2_ok" => return Some(call(&fv__outkv2_ok(), a)),
  "_next_is_table" => return Some(call(&fv__next_is_table(), a)),
  "_arrow_led" => return Some(call(&fv__arrow_led(), a)),
  "_bhead_kv" => return Some(call(&fv__bhead_kv(), a)),
  "_label_colon" => return Some(call(&fv__label_colon(), a)),
  "_kv_nested" => return Some(call(&fv__kv_nested(), a)),
  "_seq" => return Some(call(&fv__seq(), a)),
  "_letter_spaced" => return Some(call(&fv__letter_spaced(), a)),
  "_opening_pair" => return Some(call(&fv__opening_pair(), a)),
  "_lax_pair_ok" => return Some(call(&fv__lax_pair_ok(), a)),
  "_merge_title_lines" => return Some(call(&fv__merge_title_lines(), a)),
  "_bullet_ranks" => return Some(call(&fv__bullet_ranks(), a)),
  "_count_norm" => return Some(call(&fv__count_norm(), a)),
  "_count_norm0" => return Some(call(&fv__count_norm0(), a)),
  "_att_divider" => return Some(call(&fv__att_divider(), a)),
  "_att_listcont" => return Some(call(&fv__att_listcont(), a)),
  "_toc_group" => return Some(call(&fv__toc_group(), a)),
  "_sumbox_run" => return Some(call(&fv__sumbox_run(), a)),
  "_in_note_block" => return Some(call(&fv__in_note_block(), a)),
  "_lstparent_dec" => return Some(call(&fv__lstparent_dec(), a)),
  "_typparent" => return Some(call(&fv__typparent(), a)),
  "_next_content" => return Some(call(&fv__next_content(), a)),
  "_tbl_sizes_le" => return Some(call(&fv__tbl_sizes_le(), a)),
  "_empty_after" => return Some(call(&fv__empty_after(), a)),
  "_angle_tag" => return Some(call(&fv__angle_tag(), a)),
  "_bold_run" => return Some(call(&fv__bold_run(), a)),
  "_lbl_transp" => return Some(call(&fv__lbl_transp(), a)),
  "_lbl_run" => return Some(call(&fv__lbl_run(), a)),
  "_bold_run_numbered" => return Some(call(&fv__bold_run_numbered(), a)),
  "_letter_filter" => return Some(call(&fv__letter_filter(), a)),
  "_sent_lead_bullet" => return Some(call(&fv__sent_lead_bullet(), a)),
  "_blen" => return Some(call(&fv__blen(), a)),
  "_bhead_peers" => return Some(call(&fv__bhead_peers(), a)),
  "_bhead_style_ok" => return Some(call(&fv__bhead_style_ok(), a)),
  "_body_font" => return Some(call(&fv__body_font(), a)),
  "_script_of" => return Some(call(&fv__script_of(), a)),
  "_script_flip" => return Some(call(&fv__script_flip(), a)),
  "_fill_lum" => return Some(call(&fv__fill_lum(), a)),
  "_luma601" => return Some(call(&fv__luma601(), a)),
  "_band_visible" => return Some(call(&fv__band_visible(), a)),
  "_banner_bold" => return Some(call(&fv__banner_bold(), a)),
  "_bold_band" => return Some(call(&fv__bold_band(), a)),
  "_shade_banner" => return Some(call(&fv__shade_banner(), a)),
  "_edge_trim" => return Some(call(&fv__edge_trim(), a)),
  "_rulea_titleok" => return Some(call(&fv__rulea_titleok(), a)),
  "_rulea_peel" => return Some(call(&fv__rulea_peel(), a)),
  "_lift_head_rows" => return Some(call(&fv__lift_head_rows(), a)),
  "_row_flat" => return Some(call(&fv__row_flat(), a)),
  "_compact_cols" => return Some(call(&fv__compact_cols(), a)),
  "_gap_split" => return Some(call(&fv__gap_split(), a)),
  "_lift_prose_rows" => return Some(call(&fv__lift_prose_rows(), a)),
  "_t0ok" => return Some(call(&fv__t0ok(), a)),
  "_lift_title_rows" => return Some(call(&fv__lift_title_rows(), a)),
  "_merge_number_only" => return Some(call(&fv__merge_number_only(), a)),
  "split_item_lines" => return Some(call(&fv_split_item_lines(), a)),
  "_lift_lead_title" => return Some(call(&fv__lift_lead_title(), a)),
  "_cell_key" => return Some(call(&fv__cell_key(), a)),
  "_tab_cont" => return Some(call(&fv__tab_cont(), a)),
  "_hwp_onepage_hf" => return Some(call(&fv__hwp_onepage_hf(), a)),
  "_stamp_srcrows" => return Some(call(&fv__stamp_srcrows(), a)),
  "infer" => return Some(call(&fv_infer(), a)),
  "_same_circ_series" => return Some(call(&fv__same_circ_series(), a)),
  "_circsent_depth" => return Some(call(&fv__circsent_depth(), a)),
  "_r151_kid" => return Some(call(&fv__r151_kid(), a)),
  "_lone_arrows" => return Some(call(&fv__lone_arrows(), a)),
  "_epub_nothead" => return Some(call(&fv__epub_nothead(), a)),
  "_hw_closing" => return Some(call(&fv__hw_closing(), a)),
  "_demote_masthead" => return Some(call(&fv__demote_masthead(), a)),
  "_assign_levels" => return Some(call(&fv__assign_levels(), a)),
  "_marker_kind" => return Some(call(&fv__marker_kind(), a)),
  "_is_item_text" => return Some(call(&fv__is_item_text(), a)),
  "_note_after_item" => return Some(call(&fv__note_after_item(), a)),
  "_note_between" => return Some(call(&fv__note_between(), a)),
  "_doc_bullet_ranks" => return Some(call(&fv__doc_bullet_ranks(), a)),
  "_dash_ok" => return Some(call(&fv__dash_ok(), a)),
  "_lists" => return Some(call(&fv__lists(), a)),
  "_captions" => return Some(call(&fv__captions(), a)),
  "_blocks_lists" => return Some(call(&fv__blocks_lists(), a)),
  "resolve_markfn" => return Some(call(&fv_resolve_markfn(), a)),
  "sup_wrap" => return Some(call(&fv_sup_wrap(), a)),
  "_walk_strings" => return Some(call(&fv__walk_strings(), a)),
  "_paras_in_order" => return Some(call(&fv__paras_in_order(), a)),
  "_unit_sup" => return Some(call(&fv__unit_sup(), a)),
  "_lift_table_notes" => return Some(call(&fv__lift_table_notes(), a)),
  "resolve_pseudofn" => return Some(call(&fv_resolve_pseudofn(), a)),
  _ => return None }) }
