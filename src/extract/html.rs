use std::collections::HashMap;

use super::Extracted;

/// Tags whose content is not page text.
const SKIP_CONTENT: &[&str] = &["script", "style", "noscript", "template"];

/// Tags that separate blocks of text (a line break in extracted text).
const BLOCK_TAGS: &[&str] = &[
    "address", "article", "aside", "blockquote", "br", "dd", "div", "dl", "dt", "figcaption", "figure",
    "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "header", "hr", "li", "main", "nav", "ol", "p",
    "pre", "section", "table", "tbody", "td", "tfoot", "th", "thead", "tr", "ul",
];

fn find_ci(hay: &str, needle: &str, from: usize) -> Option<usize> {
    let hb = hay.as_bytes();
    let nb = needle.as_bytes();
    if nb.is_empty() || from >= hb.len() || hb.len() - from < nb.len() {
        return None;
    }
    (from..=hb.len() - nb.len()).find(|&i| hb[i..i + nb.len()].eq_ignore_ascii_case(nb))
}

/// The byte offset of the `>` ending a tag, ignoring `>` inside quoted attribute values.
fn tag_end(src: &str, from: usize) -> Option<usize> {
    let b = src.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = from;
    while i < b.len() {
        let c = b[i];
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == b'"' || c == b'\'' => quote = Some(c),
            None if c == b'>' => return Some(i),
            None => {}
        }
        i += 1;
    }
    None
}

fn parse_attrs(src: &str) -> HashMap<String, String> {
    let b = src.as_bytes();
    let mut out = HashMap::new();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= b.len() || b[i] == b'/' {
            break;
        }
        let start = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'=' && b[i] != b'/' {
            i += 1;
        }
        let key = src[start..i].to_ascii_lowercase();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = "";
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                i += 1;
                let vstart = i;
                while i < b.len() && b[i] != q {
                    i += 1;
                }
                value = &src[vstart..i];
                if i < b.len() {
                    i += 1;
                }
            } else {
                let vstart = i;
                while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'>' && b[i] != b'/' {
                    i += 1;
                }
                value = &src[vstart..i];
            }
        }
        if !key.is_empty() {
            out.entry(key).or_insert_with(|| decode_entities(value.trim()));
        }
    }
    out
}

fn decode_entities(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while let Some(rel) = src[i..].find('&') {
        let amp = i + rel;
        out.push_str(&src[i..amp]);
        let rest = &src[amp + 1..];
        if let Some(semi) = rest.find(';').filter(|&n| n <= 12) {
            let ent = &rest[..semi];
            let decoded = match ent.to_ascii_lowercase().as_str() {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                "mdash" => Some('—'),
                "ndash" => Some('–'),
                "hellip" => Some('…'),
                "copy" => Some('©'),
                "reg" => Some('®'),
                "trade" => Some('™'),
                "middot" => Some('·'),
                "bull" => Some('•'),
                "laquo" => Some('«'),
                "raquo" => Some('»'),
                "ldquo" => Some('“'),
                "rdquo" => Some('”'),
                "lsquo" => Some('‘'),
                "rsquo" => Some('’'),
                "deg" => Some('°'),
                "times" => Some('×'),
                "divide" => Some('÷'),
                _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                    u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32)
                }
                _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32),
                _ => None,
            };
            if let Some(ch) = decoded {
                out.push(ch);
                i = amp + 1 + semi + 1;
                continue;
            }
        }
        out.push('&');
        i = amp + 1;
    }
    out.push_str(&src[i..]);
    out
}

fn push_text(raw: &str, out: &mut String, pending_break: &mut bool) {
    let decoded = decode_entities(raw);
    for ch in decoded.chars() {
        if ch.is_whitespace() {
            if *pending_break {
                continue;
            }
            if !out.is_empty() && !out.ends_with(' ') && !out.ends_with('\n') {
                out.push(' ');
            }
        } else {
            if *pending_break {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                *pending_break = false;
            }
            out.push(ch);
        }
    }
}

fn clean_text(out: &str) -> String {
    out.split('\n')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Extracts the visible text, title and author from an HTML document.
pub(super) fn extract(src: &str) -> Extracted {
    let mut ex = Extracted { status: "ok", ..Default::default() };
    let mut out = String::new();
    let mut pending_break = false;
    let len = src.len();
    let mut i = 0usize;
    let mut text_from = 0usize;

    while i < len {
        let Some(rel) = src[i..].find('<') else { break };
        let lt = i + rel;
        let next = src.as_bytes().get(lt + 1).copied();
        let tag_starts = matches!(next, Some(b'/' | b'!' | b'?' | b'a'..=b'z' | b'A'..=b'Z'));
        if !tag_starts {
            i = lt + 1;
            continue;
        }
        push_text(&src[text_from..lt], &mut out, &mut pending_break);
        if src[lt..].starts_with("<!--") {
            if let Some(end) = src[lt + 4..].find("-->") {
                i = lt + 4 + end + 3;
                text_from = i;
                continue;
            }
            break;
        }
        let Some(gt) = tag_end(src, lt + 1) else { break };
        let raw_tag = &src[lt + 1..gt];
        i = gt + 1;
        text_from = i;
        if raw_tag.starts_with('!') || raw_tag.starts_with('?') {
            continue;
        }
        let (closing, rest) = match raw_tag.strip_prefix('/') {
            Some(r) => (true, r),
            None => (false, raw_tag),
        };
        let rest = rest.trim_start();
        let name_end = rest
            .as_bytes()
            .iter()
            .position(|b| b.is_ascii_whitespace() || *b == b'/')
            .unwrap_or(rest.len());
        let name = rest[..name_end].to_ascii_lowercase();
        if name.is_empty() {
            continue;
        }
        if closing {
            if BLOCK_TAGS.contains(&name.as_str()) {
                pending_break = true;
            }
            continue;
        }
        let attrs = parse_attrs(&rest[name_end..]);
        match name.as_str() {
            "title" => {
                let end = find_ci(src, "</title", i).unwrap_or(len);
                let title = decode_entities(&src[i..end]).split_whitespace().collect::<Vec<_>>().join(" ");
                if !title.is_empty() {
                    ex.title = Some(title);
                }
                if let Some(close_gt) = tag_end(src, end) {
                    i = close_gt + 1;
                    text_from = i;
                } else {
                    i = len;
                    text_from = len;
                }
            }
            "meta" => {
                let key = attrs
                    .get("name")
                    .or_else(|| attrs.get("property"))
                    .map(|s| s.to_ascii_lowercase());
                if let Some(content) = attrs.get("content") {
                    match key.as_deref() {
                        Some("author") | Some("article:author") => {
                            if ex.author.is_none() && !content.is_empty() {
                                ex.author = Some(content.clone());
                            }
                        }
                        _ => {}
                    }
                }
            }
            name if SKIP_CONTENT.contains(&name) => {
                let close = format!("</{name}");
                if let Some(close_at) = find_ci(src, &close, i) {
                    if let Some(close_gt) = tag_end(src, close_at) {
                        i = close_gt + 1;
                        text_from = i;
                    } else {
                        i = len;
                        text_from = len;
                    }
                } else {
                    i = len;
                    text_from = len;
                }
            }
            name if BLOCK_TAGS.contains(&name) => {
                pending_break = true;
            }
            _ => {}
        }
    }
    if text_from < len {
        push_text(&src[text_from..], &mut out, &mut pending_break);
    }
    let body = clean_text(&out);
    let text = match &ex.title {
        Some(title) if !title.is_empty() && !body.contains(title.as_str()) => {
            if body.is_empty() {
                title.clone()
            } else {
                format!("{title}\n{body}")
            }
        }
        _ => body,
    };
    ex.text = text;
    ex
}

#[cfg(test)]
mod tests {
    use super::extract;

    #[test]
    fn strips_markup_scripts_and_decodes_entities() {
        let ex = extract(
            "<!doctype html><html><head><title>Quarterly &amp; Annual</title>\
             <meta name=\"author\" content=\"Alice &amp; Bob\">\
             <style>body { color: red; }</style></head>\
             <body><!-- hidden --><h1>Report</h1><p>Revenue &gt; cost&#33;</p>\
             <script>alert('no')</script><ul><li>One</li><li>Two&nbsp;items</li></ul></body></html>",
        );
        assert_eq!(ex.status, "ok");
        assert_eq!(ex.title.as_deref(), Some("Quarterly & Annual"));
        assert_eq!(ex.author.as_deref(), Some("Alice & Bob"));
        assert_eq!(ex.text, "Quarterly & Annual\nReport\nRevenue > cost!\nOne\nTwo items");
    }

    #[test]
    fn ignores_irrelevant_scripts_and_meta() {
        let ex = extract("<html><head><meta name=\"keywords\" content=\"x\"></head><body><p>Hello <b>world</b></p></body></html>");
        assert!(ex.title.is_none());
        assert!(ex.author.is_none());
        assert_eq!(ex.text, "Hello world");
    }
}
