//! A small chat-flavoured Markdown parser.
//!
//! Supports `**bold**`, `*italic*`/`_italic_`, `~~strike~~`, `` `code` ``,
//! fenced code blocks, `> quotes`, `||spoilers||`, bare links, `[text](url)`
//! and `@user:server` mentions. The renderer lives in the UI crate; this
//! module only produces a styled span tree so it can be tested headless.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    pub spoiler: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpanKind {
    Text,
    Link(String),
    Mention(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: Style,
    pub kind: SpanKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Paragraph(Vec<Span>),
    Quote(Vec<Span>),
    Code { lang: Option<String>, code: String },
}

pub fn parse(src: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut para: Vec<&str> = Vec::new();
    let mut lines = src.lines().peekable();

    let flush = |para: &mut Vec<&str>, blocks: &mut Vec<Block>| {
        if !para.is_empty() {
            blocks.push(Block::Paragraph(inline(&para.join("\n"))));
            para.clear();
        }
    };

    while let Some(line) = lines.next() {
        let trimmed = line.trim_start();
        if let Some(lang) = trimmed.strip_prefix("```") {
            flush(&mut para, &mut blocks);
            // Single-line fence: ```code```
            if let Some(inner) = lang.strip_suffix("```") {
                blocks.push(Block::Code { lang: None, code: inner.to_owned() });
                continue;
            }
            let lang = lang.trim();
            let mut code = Vec::new();
            for l in lines.by_ref() {
                if l.trim_start().starts_with("```") {
                    break;
                }
                code.push(l);
            }
            blocks.push(Block::Code {
                lang: (!lang.is_empty()).then(|| lang.to_owned()),
                code: code.join("\n"),
            });
        } else if let Some(q) = trimmed.strip_prefix('>') {
            flush(&mut para, &mut blocks);
            let mut quote = vec![q.strip_prefix(' ').unwrap_or(q)];
            while let Some(next) = lines.peek() {
                match next.trim_start().strip_prefix('>') {
                    Some(q) => {
                        quote.push(q.strip_prefix(' ').unwrap_or(q));
                        lines.next();
                    }
                    None => break,
                }
            }
            blocks.push(Block::Quote(inline(&quote.join("\n"))));
        } else {
            para.push(line);
        }
    }
    flush(&mut para, &mut blocks);
    blocks
}

/// Parse inline formatting.
pub fn inline(src: &str) -> Vec<Span> {
    let mut out = Vec::new();
    parse_inline(src, Style::default(), &mut out);
    merge(out)
}

const MARKERS: [(&str, fn(&mut Style)); 6] = [
    ("**", |s| s.bold = true),
    ("__", |s| s.bold = true),
    ("~~", |s| s.strike = true),
    ("||", |s| s.spoiler = true),
    ("*", |s| s.italic = true),
    ("_", |s| s.italic = true),
];

fn parse_inline(src: &str, style: Style, out: &mut Vec<Span>) {
    let mut text = String::new();
    let mut i = 0;

    let push_text = |text: &mut String, out: &mut Vec<Span>| {
        if !text.is_empty() {
            out.push(Span { text: std::mem::take(text), style, kind: SpanKind::Text });
        }
    };

    'outer: while i < src.len() {
        let rest = &src[i..];

        // Escapes.
        if let Some(c) = rest.strip_prefix('\\').and_then(|r| r.chars().next()) {
            if "*_~`|[\\@>".contains(c) {
                text.push(c);
                i += 1 + c.len_utf8();
                continue;
            }
        }

        // Inline code: no nested formatting.
        if rest.starts_with('`') {
            if let Some(end) = rest[1..].find('`') {
                push_text(&mut text, out);
                let mut st = style;
                st.code = true;
                out.push(Span { text: rest[1..1 + end].to_owned(), style: st, kind: SpanKind::Text });
                i += end + 2;
                continue;
            }
        }

        // [label](url)
        if rest.starts_with('[') {
            if let Some(close) = rest.find("](") {
                if let Some(end) = rest[close + 2..].find(')') {
                    let label = &rest[1..close];
                    let url = &rest[close + 2..close + 2 + end];
                    if is_url(url) && !label.contains('\n') {
                        push_text(&mut text, out);
                        out.push(Span { text: label.to_owned(), style, kind: SpanKind::Link(url.to_owned()) });
                        i += close + 3 + end;
                        continue;
                    }
                }
            }
        }

        // Bare URLs.
        if (rest.starts_with("https://") || rest.starts_with("http://")) && boundary(src, i) {
            let end = rest.find(|c: char| c.is_whitespace() || c == '<' || c == '>').unwrap_or(rest.len());
            let url = rest[..end].trim_end_matches(['.', ',', ')', '!', '?', ':', ';']);
            push_text(&mut text, out);
            out.push(Span { text: url.to_owned(), style, kind: SpanKind::Link(url.to_owned()) });
            i += url.len();
            continue;
        }

        // @user:server mentions.
        if rest.starts_with('@') && boundary(src, i) {
            let end = rest[1..]
                .find(|c: char| !(c.is_alphanumeric() || "._=-/:".contains(c)))
                .map(|e| e + 1)
                .unwrap_or(rest.len());
            let cand = rest[..end].trim_end_matches([':', '.']);
            if cand.len() > 1 && cand.contains(':') {
                push_text(&mut text, out);
                out.push(Span { text: cand.to_owned(), style, kind: SpanKind::Mention(cand.to_owned()) });
                i += cand.len();
                continue;
            }
        }

        // Paired emphasis markers.
        for (marker, apply) in MARKERS {
            if rest.starts_with(marker) {
                let single_underscore = marker == "_";
                if single_underscore && !boundary(src, i) {
                    break;
                }
                let inner_start = marker.len();
                if let Some(rel) = find_closing(&rest[inner_start..], marker) {
                    let inner = &rest[inner_start..inner_start + rel];
                    if !inner.is_empty() && !inner.starts_with(' ') && !inner.ends_with(' ') {
                        push_text(&mut text, out);
                        let mut st = style;
                        apply(&mut st);
                        parse_inline(inner, st, out);
                        i += inner_start + rel + marker.len();
                        continue 'outer;
                    }
                }
            }
        }

        let c = rest.chars().next().unwrap();
        text.push(c);
        i += c.len_utf8();
    }
    push_text(&mut text, out);
}

fn find_closing(s: &str, marker: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(p) = s[from..].find(marker) {
        let at = from + p;
        // For "*" don't treat the first half of "**" as a closer.
        if marker.len() == 1 && s[at + 1..].starts_with(marker) && at > 0 {
            from = at + 2;
            continue;
        }
        if at > 0 {
            // `***` closing `**`: the closer is the last two characters.
            if marker.len() == 2 && s[at + 2..].starts_with(&marker[..1]) {
                return Some(at + 1);
            }
            return Some(at);
        }
        from = at + marker.len();
    }
    None
}

fn boundary(src: &str, i: usize) -> bool {
    i == 0 || src[..i].chars().next_back().is_some_and(|c| c.is_whitespace() || "([{\"'".contains(c))
}

fn is_url(s: &str) -> bool {
    (s.starts_with("https://") || s.starts_with("http://") || s.starts_with("mailto:")) && !s.contains(' ')
}

fn merge(spans: Vec<Span>) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::with_capacity(spans.len());
    for s in spans {
        if let Some(last) = out.last_mut() {
            if last.style == s.style && last.kind == SpanKind::Text && s.kind == SpanKind::Text {
                last.text.push_str(&s.text);
                continue;
            }
        }
        out.push(s);
    }
    out
}

/// Plain text with formatting markers removed, for previews and notifications.
pub fn plain(src: &str) -> String {
    parse(src)
        .into_iter()
        .map(|b| match b {
            Block::Paragraph(s) | Block::Quote(s) => s.into_iter().map(|s| s.text).collect::<String>(),
            Block::Code { code, .. } => code,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(spans: &[Span]) -> Vec<(&str, Style)> {
        spans.iter().map(|s| (s.text.as_str(), s.style)).collect()
    }

    #[test]
    fn emphasis() {
        let s = inline("a **b** *c* ~~d~~ `e*f*` ||g||");
        let t = texts(&s);
        assert_eq!(t[1].0, "b");
        assert!(t[1].1.bold);
        assert_eq!(t[3].0, "c");
        assert!(t[3].1.italic);
        assert!(t[5].1.strike);
        assert_eq!(t[7].0, "e*f*");
        assert!(t[7].1.code);
        assert!(t[9].1.spoiler);
    }

    #[test]
    fn nested_emphasis() {
        let s = inline("**bold *both***");
        assert!(s.iter().any(|s| s.text == "both" && s.style.bold && s.style.italic));
    }

    #[test]
    fn snake_case_is_not_italic() {
        let s = inline("call my_var_name now");
        assert_eq!(s.len(), 1);
        assert!(!s[0].style.italic);
    }

    #[test]
    fn links_and_mentions() {
        let s = inline("see https://matrix.org. and [docs](https://spec.matrix.org) cc @bob:x.org!");
        assert!(s.iter().any(|s| s.kind == SpanKind::Link("https://matrix.org".into())));
        assert!(s.iter().any(|s| s.text == "docs" && s.kind == SpanKind::Link("https://spec.matrix.org".into())));
        assert!(s.iter().any(|s| s.kind == SpanKind::Mention("@bob:x.org".into())));
    }

    #[test]
    fn blocks() {
        let b = parse("hello\n> quoted\n> more\n```rust\nfn main() {}\n```\nbye");
        assert_eq!(b.len(), 4);
        assert!(matches!(&b[1], Block::Quote(s) if s[0].text == "quoted\nmore"));
        assert!(matches!(&b[2], Block::Code { lang: Some(l), code } if l == "rust" && code == "fn main() {}"));
        assert_eq!(plain("**hi** `x`"), "hi x");
    }

    #[test]
    fn unclosed_markers_are_literal() {
        assert_eq!(inline("2 * 3 = 6")[0].text, "2 * 3 = 6");
        assert_eq!(inline("**open")[0].text, "**open");
    }
}
