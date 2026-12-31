// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2025-2026 Edward Kim
// SPDX-FileCopyrightText: Copyright (c) 2026 chrisryugj
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Symbol tables taken from rhwp (MIT, (c) Edward Kim) and kordoc (MIT, (c) chrisryugj). See THIRD_PARTY_NOTICES.
const CIRC: &str = "⓪①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳㉑㉒㉓㉔㉕㉖㉗㉘㉙㉚㉛㉜㉝㉞㉟㊱㊲㊳㊴㊵㊶㊷㊸㊹㊺㊻㊼㊽㊾㊿";
const DARK: &str = "⓿❶❷❸❹❺❻❼❽❾❿⓫⓬⓭⓮⓯⓰⓱⓲⓳⓴";
const SERIES: [(u32, u32, u32, bool); 3] = [(0xF0288, 0xF0289, 0xF0292, false), (0xF02B0, 0xF02BA, 0xF02C3, false), (0xF02CD, 0xF02D7, 0xF02E0, true)];

pub(crate) fn number(t: &str) -> Option<(&'static str, i64)> {
    let mut it = t.chars().map(|c| c as u32);
    let (a, b) = (it.next()?, it.next());
    let names = ["circle", "box", "dark box"];
    let full = |u: u32| SERIES.iter().zip(names).find(|(s, _)| (s.0..s.0 + 10).contains(&u)).map(|(s, n)| (n, (u - s.0) as i64));
    let tens = |u: u32| SERIES.iter().zip(names).find(|(s, _)| (s.1..s.1 + 9).contains(&u)).map(|(s, n)| (s.2, n, (u - s.1 + 1) as i64));
    if let (Some(b), Some((units, name, t))) = (b, tens(a)) {
        if (units..units + 10).contains(&b) {
            return Some((name, 10 * t + (b - units) as i64));
        }
    }
    full(a).or_else(|| tens(a).map(|(_, n, t)| (n, t)))
}

fn sign(dark: bool, n: u32) -> String {
    let signs = if dark { DARK } else { CIRC };
    match signs.chars().nth(n as usize).or_else(|| CIRC.chars().nth(n as usize)) {
        Some(c) => c.to_string(),
        None => format!("({})", n),
    }
}
fn one(u: u32) -> Option<&'static str> {
    Some(match u {
        0xF003B => "↓", 0xF0090 => "✺", 0xF00DA => "[예]", 0xF00E1 => "(인)", 0xF012B => "(인)", 0xF02EC => "◇", 0xF02EF => "·", 0xF02FB => "▸", 0xF02FC => "►",
        0xF031C => "■", 0xF03A0 => "↵", 0xF03A7 => "⊟", 0xF03A8 => "⊞", 0xF03C5 => "□", 0xF03DA => "□", 0xF03FF => "□", 0xF0806 => "┌", 0xF0807 => "┬", 0xF0808 => "┐",
        0xF080C => "└", 0xF080E => "┘", 0xF080F => "━", 0xF0810 => "│", 0xF081C => "┈", 0xF0827 => "■", 0xF0832 => "═", 0xF0848 => "━",
        0xF0852 => "“", 0xF0853 => "”", 0xF0854 => "《", 0xF0855 => "》",
        _ => return None,
    })
}
fn wing(k: u32) -> Option<String> {
    let t: &str = match k {
        0x21 => "✏", 0x22 => "✂", 0x24 => "👓", 0x25 => "🔔", 0x26 => "📖", 0x28 => "☎", 0x29 => "✆", 0x2A => "✉", 0x2B => "✉", 0x30 => "📁", 0x31 => "📂", 0x32 => "📄",
        0x33 => "📄", 0x36 => "⌛", 0x37 => "⌨", 0x3A => "🖥", 0x3C => "💾", 0x3F => "✍", 0x41 => "✌", 0x42 => "👌", 0x43 => "👍", 0x44 => "👎", 0x45 => "☜", 0x46 => "☞",
        0x47 => "☝", 0x48 => "☟", 0x4A => "☺", 0x4C => "☹", 0x4D => "💣", 0x4E => "☠", 0x51 => "✈", 0x52 => "☼", 0x53 => "💧", 0x54 => "❄", 0x56 => "✞", 0x58 => "✠",
        0x59 => "✡", 0x5A => "☪", 0x5B => "☯", 0x5D => "☸", 0x6C => "●", 0x6D => "❍", 0x6E => "■", 0x6F => "□", 0x70 => "□", 0x71 => "❑", 0x72 => "❒", 0x73 => "⬧",
        0x74 => "⧫", 0x75 => "◆", 0x76 => "❖", 0x77 => "⬥", 0x78 => "⌧", 0x7A => "⌘", 0x7D => "“", 0x7E => "”", 0x80 => "⓪", 0x8B => "⓿", 0x9E => "·", 0x9F => "•",
        0xA0 => "▪", 0xA1 => "○", 0xA2 => "○", 0xA3 => "○", 0xA4 => "◉", 0xA5 => "◎", 0xA7 => "▪", 0xA8 => "☐", 0xAA => "✦", 0xAB => "★", 0xAC => "✶", 0xAD => "✴",
        0xAE => "✹", 0xAF => "✵", 0xB5 => "✪", 0xB6 => "✰", 0xB7 => "•", 0xD5 => "⌫", 0xD6 => "⌦", 0xD8 => "➢", 0xDC => "➲", 0xDF => "←", 0xE0 => "→", 0xE1 => "↑",
        0xE2 => "↓", 0xE3 => "↖", 0xE4 => "↗", 0xE5 => "↙", 0xE6 => "↘", 0xE7 => "⬅", 0xE8 => "➔", 0xE9 => "⬆", 0xEA => "⬇", 0xEF => "⇦", 0xF0 => "⇨", 0xF1 => "⇧",
        0xF2 => "⇩", 0xF3 => "⬄", 0xF4 => "⇳", 0xFB => "✗", 0xFC => "✓", 0xFD => "☒", 0xFE => "☑",
        0x5E..=0x69 => return char::from_u32(0x2648 + k - 0x5E).map(|c| c.to_string()),
        0x81..=0x8A => return char::from_u32(0x2460 + k - 0x81).map(|c| c.to_string()),
        0x8C..=0x95 => return char::from_u32(0x2776 + k - 0x8C).map(|c| c.to_string()),
        _ => return None,
    };
    Some(t.to_string())
}
fn single(c: char) -> Option<String> {
    let u = c as u32;
    if (0xF021..=0xF0FF).contains(&u) {
        return wing(u - 0xF000);
    }
    if let Some(x) = one(u) {
        return Some(x.to_string());
    }
    for (full, tens, units, dark) in SERIES {
        if (units..units + 10).contains(&u) {
            return Some((u - units).to_string());
        }
        if (full..full + 10).contains(&u) {
            return Some(sign(dark, u - full));
        }
        if (tens..tens + 9).contains(&u) {
            return Some(sign(dark, u - tens + 1));
        }
    }
    None
}
pub fn candidate(s: &str) -> bool {
    // U+F021..=U+F0FF is EF 80 A1 ..= EF 83 BF and U+F0000..=U+F0FFF is F3 B0 80 80 ..= F3 B0 BF BF in UTF-8
    let b = s.as_bytes();
    memchr::memchr2_iter(0xef, 0xf3, b).any(|i| match (b[i], b.get(i + 1), b.get(i + 2)) {
        (0xef, Some(0x80), Some(&c)) => c >= 0xa1,
        (0xef, Some(0x81..=0x83), _) => true,
        (0xf3, Some(0xb0), _) => true,
        _ => false,
    })
}
pub fn text(s: &str) -> Option<String> {
    if !candidate(s) {
        return None;
    }
    let c: Vec<char> = s.chars().collect();
    let (mut out, mut i) = (String::with_capacity(s.len()), 0);
    while i < c.len() {
        let u = c[i] as u32;
        if i + 1 < c.len() {
            let v = c[i + 1] as u32;
            if let Some((_, tens, units, dark)) = SERIES.iter().copied().find(|&(_, t, n, _)| (t..=t + 8).contains(&u) && (n..=n + 9).contains(&v)) {
                out.push_str(&sign(dark, 10 * (u - tens + 1) + v - units));
                i += 2;
                continue;
            }
        }
        match single(c[i]) {
            Some(x) => out.push_str(&x),
            None => out.push(c[i]),
        }
        i += 1;
    }
    Some(out)
}
