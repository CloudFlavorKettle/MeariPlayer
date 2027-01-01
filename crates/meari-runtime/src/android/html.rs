//! 웹 화면(`WebView`)을 위한 HTML 읽기. 브라우저가 아니다: 글 위주의 문서(도움말, 라이선스
//! 같은 것)를 문단들로 풀어 줄 뿐이고, 스크립트와 스타일시트는 읽지 않는다. 자바 쪽
//! (`android.webkit.WebView`)이 문단마다 뷰를 만들어 세로로 쌓는다.
//!
//! 깨진 HTML에서도 멈추지 않는다: 모르는 것은 넘어가고, 닫히지 않은 것은 끝에서 닫힌 셈 친다.

use crate::native::{int, reference};
use crate::{ArrayData, Runtime, Value};

/// 문서에서 풀어낸 덩어리 하나.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Block {
    /// `p`, `h1`~`h6`, `li`, `pre`, `hr`, `img`.
    pub kind: String,
    pub text: String,
    /// 이 덩어리 안의 링크들: (보이는 글, 가리키는 곳).
    pub links: Vec<(String, String)>,
    /// 목록의 머리표("• ", "1. ")이거나 그림의 주소.
    pub extra: String,
    /// 들여쓰기 단계 (목록과 인용의 깊이).
    pub indent: u32,
    pub center: bool,
    /// 글자 색 (0xAARRGGBB). 따로 정하지 않았으면 `None`.
    pub color: Option<u32>,
}

/// 풀어낸 문서.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Page {
    pub title: String,
    pub background: Option<u32>,
    pub foreground: Option<u32>,
    pub blocks: Vec<Block>,
}

enum Token {
    Text(String),
    Open(String, Vec<(String, String)>),
    Close(String),
}

/// 글자 참조(`&amp;`, `&#65;`)를 글자로.
fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest[1..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '#'))
            .map_or(rest.len(), |end| end + 1);
        let name = &rest[1..end];
        let decoded = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            "copy" => Some('©'),
            "reg" => Some('®'),
            "trade" => Some('™'),
            "hellip" => Some('…'),
            "mdash" => Some('—'),
            "ndash" => Some('–'),
            "lsquo" => Some('‘'),
            "rsquo" => Some('’'),
            "ldquo" => Some('“'),
            "rdquo" => Some('”'),
            "bull" => Some('•'),
            "middot" => Some('·'),
            "deg" => Some('°'),
            "times" => Some('×'),
            "euro" => Some('€'),
            "laquo" => Some('«'),
            "raquo" => Some('»'),
            "larr" => Some('←'),
            "rarr" => Some('→'),
            _ => name.strip_prefix('#').and_then(|number| {
                let code = match number.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                    None => number.parse().ok()?,
                };
                char::from_u32(code)
            }),
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &rest[end..];
                rest = rest.strip_prefix(';').unwrap_or(rest);
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// 태그 안쪽(`a href="x" target=y`)을 이름과 속성들로.
fn parse_tag(inside: &str) -> (String, Vec<(String, String)>) {
    let inside = inside.trim().trim_end_matches('/');
    let name_end = inside
        .find(|c: char| c.is_whitespace())
        .unwrap_or(inside.len());
    let name = inside[..name_end].to_ascii_lowercase();
    let mut attributes = Vec::new();
    let mut rest = inside[name_end..].trim_start();
    while !rest.is_empty() {
        let key_end = rest
            .find(|c: char| c.is_whitespace() || c == '=')
            .unwrap_or(rest.len());
        let key = rest[..key_end].to_ascii_lowercase();
        rest = rest[key_end..].trim_start();
        let mut value = String::new();
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start();
            match after.chars().next() {
                Some(quote @ ('"' | '\'')) => {
                    let body = &after[1..];
                    let end = body.find(quote).unwrap_or(body.len());
                    value = decode_entities(&body[..end]);
                    rest = body.get(end + 1..).unwrap_or("");
                }
                _ => {
                    let end = after
                        .find(|c: char| c.is_whitespace())
                        .unwrap_or(after.len());
                    value = decode_entities(&after[..end]);
                    rest = &after[end..];
                }
            }
        }
        if key.is_empty() {
            // 이름 없이 값만 있는 이상한 조각: 한 글자 건너뛰어 끝없이 돌지 않게 한다.
            let skip = rest.chars().next().map_or(0, char::len_utf8);
            rest = &rest[skip..];
        } else {
            attributes.push((key, value));
        }
        rest = rest.trim_start();
    }
    (name, attributes)
}

/// 대소문자를 가리지 않고 `needle`(소문자 ASCII)을 찾는다.
fn find_ignore_case(haystack: &str, needle: &str) -> Option<usize> {
    let (hay, needle) = (haystack.as_bytes(), needle.as_bytes());
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    (0..=hay.len() - needle.len())
        .find(|&at| hay[at..at + needle.len()].eq_ignore_ascii_case(needle))
}

fn tokenize(html: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut rest = html;
    while !rest.is_empty() {
        let Some(at) = rest.find('<') else {
            tokens.push(Token::Text(rest.to_string()));
            break;
        };
        if at > 0 {
            tokens.push(Token::Text(rest[..at].to_string()));
        }
        rest = &rest[at..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.find("-->").map_or("", |end| &comment[end + 3..]);
            continue;
        }
        let starts_tag = rest[1..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'));
        if !starts_tag {
            // 태그가 아닌 그냥 '<' 글자.
            tokens.push(Token::Text("<".to_string()));
            rest = &rest[1..];
            continue;
        }
        let Some(end) = rest.find('>') else {
            break;
        };
        let inside = &rest[1..end];
        rest = &rest[end + 1..];
        if inside.starts_with(['!', '?']) {
            continue;
        }
        if let Some(name) = inside.strip_prefix('/') {
            tokens.push(Token::Close(name.trim().to_ascii_lowercase()));
            continue;
        }
        let (name, attributes) = parse_tag(inside);
        // 안쪽이 HTML이 아닌 요소: 닫는 태그까지 통째로 건너뛰거나(스크립트, 스타일) 글로 둔다.
        if matches!(name.as_str(), "script" | "style" | "title" | "textarea") {
            let closing = format!("</{name}");
            let end = find_ignore_case(rest, &closing).unwrap_or(rest.len());
            let body = &rest[..end];
            let after = &rest[end..];
            rest = after.find('>').map_or("", |close| &after[close + 1..]);
            if name == "title" {
                tokens.push(Token::Open(name.clone(), attributes));
                tokens.push(Token::Text(body.to_string()));
                tokens.push(Token::Close(name));
            }
            continue;
        }
        tokens.push(Token::Open(name, attributes));
    }
    tokens
}

/// 색 이름이나 `#rgb`·`#rrggbb`를 0xAARRGGBB로.
pub(crate) fn parse_color(text: &str) -> Option<u32> {
    let text = text.trim().to_ascii_lowercase();
    if let Some(hex) = text.strip_prefix('#') {
        return match hex.len() {
            3 => {
                let mut value = 0;
                for c in hex.chars() {
                    let digit = c.to_digit(16)?;
                    value = (value << 8) | (digit * 17);
                }
                Some(0xFF00_0000 | value)
            }
            6 => Some(0xFF00_0000 | u32::from_str_radix(hex, 16).ok()?),
            _ => None,
        };
    }
    let rgb = match text.as_str() {
        "black" => 0x000000,
        "white" => 0xFFFFFF,
        "red" => 0xFF0000,
        "green" => 0x008000,
        "lime" => 0x00FF00,
        "blue" => 0x0000FF,
        "yellow" => 0xFFFF00,
        "orange" => 0xFFA500,
        "purple" => 0x800080,
        "gray" | "grey" => 0x808080,
        "silver" => 0xC0C0C0,
        "maroon" => 0x800000,
        "navy" => 0x000080,
        "teal" => 0x008080,
        "aqua" | "cyan" => 0x00FFFF,
        "fuchsia" | "magenta" => 0xFF00FF,
        "olive" => 0x808000,
        "brown" => 0xA52A2A,
        "pink" => 0xFFC0CB,
        _ => return None,
    };
    Some(0xFF00_0000 | rgb)
}

fn attribute<'a>(attributes: &'a [(String, String)], name: &str) -> Option<&'a str> {
    attributes
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

/// `style="color: red; text-align: center"`에서 항목 하나의 값.
fn style_value<'a>(attributes: &'a [(String, String)], property: &str) -> Option<&'a str> {
    attribute(attributes, "style")?.split(';').find_map(|item| {
        let (key, value) = item.split_once(':')?;
        key.trim()
            .eq_ignore_ascii_case(property)
            .then_some(value.trim())
    })
}

/// 문서를 만들어 가는 동안의 상태.
#[derive(Default)]
struct Builder {
    page: Page,
    text: String,
    pending_space: bool,
    links: Vec<(String, String)>,
    /// 열려 있는 링크: (가리키는 곳, 링크의 글이 시작되는 자리).
    link: Option<(String, usize)>,
    heading: u8,
    pre: u32,
    /// 열려 있는 목록들. 번호 목록이면 다음 번호.
    lists: Vec<Option<u32>>,
    marker: Option<String>,
    quote: u32,
    center: u32,
    center_once: bool,
    /// 색을 정한 요소들 (요소 이름, 색).
    colors: Vec<(String, u32)>,
    block_color: Option<u32>,
    in_title: bool,
    in_head: bool,
}

impl Builder {
    /// 모아 둔 글을 덩어리로 내놓는다.
    fn flush(&mut self) {
        let text = std::mem::take(&mut self.text);
        let links = std::mem::take(&mut self.links);
        let marker = self.marker.take();
        let color = self.block_color.take();
        let center = self.center > 0 || std::mem::take(&mut self.center_once);
        self.pending_space = false;
        self.link = None;
        let text = match self.pre > 0 {
            true => text.trim_matches('\n').to_string(),
            false => text.trim().to_string(),
        };
        if text.is_empty() && marker.is_none() {
            return;
        }
        let kind = match (self.heading, self.pre > 0, marker.is_some()) {
            (level @ 1..=6, _, _) => format!("h{level}"),
            (_, true, _) => "pre".to_string(),
            (_, _, true) => "li".to_string(),
            _ => "p".to_string(),
        };
        self.page.blocks.push(Block {
            kind,
            text,
            links,
            extra: marker.unwrap_or_default(),
            indent: self.lists.len().saturating_sub(1) as u32 + self.quote,
            center,
            color,
        });
    }

    fn add_text(&mut self, raw: &str) {
        let text = decode_entities(raw);
        if self.in_title {
            self.page.title.push_str(text.trim());
            return;
        }
        if self.in_head {
            return;
        }
        if self.pre > 0 {
            self.text.push_str(&text);
        } else {
            for c in text.chars() {
                if c.is_whitespace() && c != '\u{a0}' {
                    self.pending_space = true;
                    continue;
                }
                if self.pending_space && !self.text.is_empty() && !self.text.ends_with('\n') {
                    self.text.push(' ');
                }
                self.pending_space = false;
                self.text.push(if c == '\u{a0}' { ' ' } else { c });
            }
        }
        if self.block_color.is_none() && !self.text.is_empty() {
            self.block_color = self.colors.last().map(|(_, color)| *color);
        }
    }

    fn open(&mut self, name: &str, attributes: &[(String, String)]) {
        let color = attribute(attributes, "color")
            .or_else(|| style_value(attributes, "color"))
            .and_then(parse_color);
        match name {
            "head" => self.in_head = true,
            "title" => self.in_title = true,
            "body" => {
                self.in_head = false;
                self.page.background = attribute(attributes, "bgcolor")
                    .or_else(|| style_value(attributes, "background-color"))
                    .or_else(|| style_value(attributes, "background"))
                    .and_then(parse_color);
                self.page.foreground = attribute(attributes, "text")
                    .and_then(parse_color)
                    .or(color);
                return;
            }
            "br" => {
                self.text.push('\n');
                self.pending_space = false;
            }
            "hr" => {
                self.flush();
                self.page.blocks.push(Block {
                    kind: "hr".into(),
                    ..Block::default()
                });
            }
            "img" => {
                self.flush();
                self.page.blocks.push(Block {
                    kind: "img".into(),
                    text: attribute(attributes, "alt").unwrap_or("").to_string(),
                    extra: attribute(attributes, "src").unwrap_or("").to_string(),
                    indent: self.lists.len().saturating_sub(1) as u32 + self.quote,
                    center: self.center > 0,
                    ..Block::default()
                });
            }
            "a" => {
                if let Some(href) = attribute(attributes, "href") {
                    self.link = Some((href.to_string(), self.text.len()));
                }
            }
            // 표의 칸은 한 줄 안에서 띄어 놓는다.
            "td" | "th" => {
                if !self.text.is_empty() {
                    self.text.push_str("   ");
                    self.pending_space = false;
                }
            }
            "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "li" | "pre"
            | "blockquote" | "center" | "table" | "tr" | "dl" | "dt" | "dd" | "section"
            | "article" | "header" | "footer" | "nav" | "main" | "aside" | "form" | "address"
            | "figure" | "figcaption" | "details" | "summary" => {
                self.flush();
                let aligned = attribute(attributes, "align")
                    .or_else(|| style_value(attributes, "text-align"))
                    .is_some_and(|align| align.eq_ignore_ascii_case("center"));
                self.center_once = aligned;
                match name {
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        self.heading = name.as_bytes()[1] - b'0';
                    }
                    "pre" => self.pre += 1,
                    "ul" => self.lists.push(None),
                    "ol" => {
                        let start = attribute(attributes, "start").and_then(|n| n.parse().ok());
                        self.lists.push(Some(start.unwrap_or(1)));
                    }
                    "li" => {
                        self.marker = Some(match self.lists.last_mut() {
                            Some(Some(number)) => {
                                let marker = format!("{number}. ");
                                *number = number.saturating_add(1);
                                marker
                            }
                            _ => "• ".to_string(),
                        });
                    }
                    "blockquote" | "dd" => self.quote += 1,
                    "center" => self.center += 1,
                    _ => {}
                }
            }
            _ => {}
        }
        if let Some(color) = color {
            self.colors.push((name.to_string(), color));
        }
    }

    fn close(&mut self, name: &str) {
        match name {
            "head" => self.in_head = false,
            "title" => self.in_title = false,
            "a" => {
                if let Some((href, start)) = self.link.take() {
                    let shown = self.text.get(start..).unwrap_or("").trim().to_string();
                    self.links.push((shown, href));
                }
            }
            "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "li" | "pre"
            | "blockquote" | "center" | "table" | "tr" | "dl" | "dt" | "dd" | "section"
            | "article" | "header" | "footer" | "nav" | "main" | "aside" | "form" | "address"
            | "figure" | "figcaption" | "details" | "summary" | "body" | "html" => {
                self.flush();
                match name {
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => self.heading = 0,
                    "pre" => self.pre = self.pre.saturating_sub(1),
                    "ul" | "ol" => {
                        self.lists.pop();
                    }
                    "blockquote" | "dd" => self.quote = self.quote.saturating_sub(1),
                    "center" => self.center = self.center.saturating_sub(1),
                    _ => {}
                }
            }
            _ => {}
        }
        // 이 요소가 정한 색을 거둔다.
        if let Some(at) = self.colors.iter().rposition(|(owner, _)| owner == name) {
            self.colors.truncate(at);
        }
    }
}

/// HTML을 덩어리들로 푼다.
pub(crate) fn parse(html: &str) -> Page {
    let mut builder = Builder::default();
    for token in tokenize(html) {
        match token {
            Token::Text(text) => builder.add_text(&text),
            Token::Open(name, attributes) => builder.open(&name, &attributes),
            Token::Close(name) => builder.close(&name),
        }
    }
    builder.flush();
    builder.page
}

/// 꾸밈없는 글(`text/plain`)을 문서로: 줄 바꿈을 그대로 둔 덩어리 하나.
pub(crate) fn plain(text: &str) -> Page {
    let mut page = Page::default();
    if !text.trim().is_empty() {
        page.blocks.push(Block {
            kind: "pre".into(),
            text: text.trim_matches('\n').to_string(),
            ..Block::default()
        });
    }
    page
}

/// 덩어리 하나가 자바 쪽에서 차지하는 글 수.
const FIELDS: usize = 7;

pub(crate) fn register(runtime: &mut Runtime) {
    // 문서를 풀어 글들의 배열로 돌려준다: 제목, 바탕색, 글자색, 그리고 덩어리마다
    // 종류·글·링크들·덧붙임·들여쓰기·가운데 여부·색. (색은 십진수 글, 없으면 빈 글.
    // 링크들은 "글\u{1}주소"를 \u{2}로 이은 것.)
    runtime.register_intrinsic(
        "Ldev/meari/android/Host;",
        "parseHtml",
        "(Ljava/lang/String;Z)[Ljava/lang/String;",
        |runtime, args| {
            let source = reference(args, 0)
                .and_then(|text| runtime.string_value(text))
                .unwrap_or_default();
            let page = match int(args, 1) != 0 {
                true => plain(&source),
                false => parse(&source),
            };
            let color =
                |color: Option<u32>| color.map_or(String::new(), |c| (c as i32).to_string());
            let mut fields = Vec::with_capacity(3 + page.blocks.len() * FIELDS);
            fields.push(page.title.clone());
            fields.push(color(page.background));
            fields.push(color(page.foreground));
            for block in &page.blocks {
                let links: Vec<String> = block
                    .links
                    .iter()
                    .map(|(shown, href)| format!("{shown}\u{1}{href}"))
                    .collect();
                fields.push(block.kind.clone());
                fields.push(block.text.clone());
                fields.push(links.join("\u{2}"));
                fields.push(block.extra.clone());
                fields.push(block.indent.to_string());
                fields.push(if block.center { "1" } else { "0" }.to_string());
                fields.push(color(block.color));
            }
            let mut strings = Vec::with_capacity(fields.len());
            for field in &fields {
                strings.push(Some(runtime.new_string(field)?));
            }
            let class = runtime.find_class("[Ljava/lang/String;")?;
            let array = runtime.new_array(class, strings.len() as i32)?;
            if let Some(slot) = runtime.array_mut(array) {
                *slot = ArrayData::Ref(strings);
            }
            Ok(Some(Value::Ref(Some(array))))
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(page: &Page) -> Vec<(&str, &str)> {
        page.blocks
            .iter()
            .map(|block| (block.kind.as_str(), block.text.as_str()))
            .collect()
    }

    #[test]
    fn a_document_becomes_blocks() {
        let page = parse(
            "<!DOCTYPE html><html><head><title> 도움말 </title>\
             <style>p { color: red }</style><script>if (a < b) { x(); }</script></head>\
             <body bgcolor=\"#102030\" text=white>\
             <h1>제목</h1><p>첫   문단\n입니다.</p>둘째 &amp; <b>굵은</b> 글<br>다음 줄\
             <hr><pre>  그대로\n    둠</pre></body></html>",
        );
        assert_eq!(page.title, "도움말");
        assert_eq!(page.background, Some(0xFF10_2030));
        assert_eq!(page.foreground, Some(0xFFFF_FFFF));
        assert_eq!(
            kinds(&page),
            [
                ("h1", "제목"),
                ("p", "첫 문단 입니다."),
                ("p", "둘째 & 굵은 글\n다음 줄"),
                ("hr", ""),
                ("pre", "  그대로\n    둠"),
            ]
        );
    }

    #[test]
    fn lists_links_and_images() {
        let page = parse(
            "<ul><li>하나<li>둘 <a href='two.html'>자세히</a></li>\
             <ol start=3><li>셋</li><li>넷</li></ol></ul>\
             <center><img src=\"pic.png\" alt='그림'></center>\
             <p align=center><font color=\"#f00\">빨강</font> 그리고 <a href=\"http://a/?x=1&amp;y=2\">밖</a>",
        );
        let marks: Vec<(&str, &str, u32)> = page
            .blocks
            .iter()
            .map(|b| (b.extra.as_str(), b.text.as_str(), b.indent))
            .collect();
        assert_eq!(
            marks,
            [
                ("• ", "하나", 0),
                ("• ", "둘 자세히", 0),
                ("3. ", "셋", 1),
                ("4. ", "넷", 1),
                ("pic.png", "그림", 0),
                ("", "빨강 그리고 밖", 0),
            ]
        );
        assert_eq!(page.blocks[1].links, [("자세히".into(), "two.html".into())]);
        assert!(page.blocks[4].center && page.blocks[4].kind == "img");
        let last = &page.blocks[5];
        assert!(last.center);
        assert_eq!(last.color, Some(0xFFFF_0000));
        assert_eq!(last.links, [("밖".into(), "http://a/?x=1&y=2".into())]);
    }

    #[test]
    fn entities_and_colors() {
        assert_eq!(
            decode_entities("&lt;a&gt; &#65;&#x42; &nbsp;&copy; &없음; & 끝 &amp"),
            "<a> AB \u{a0}© &없음; & 끝 &"
        );
        assert_eq!(parse_color("#abc"), Some(0xFFAA_BBCC));
        assert_eq!(parse_color(" Navy "), Some(0xFF00_0080));
        assert_eq!(parse_color("#12345"), None);
        assert_eq!(parse_color("rgb(1,2,3)"), None);
    }

    /// 깨진 HTML, 잘린 HTML에서 멈추거나 패닉하지 않는다.
    #[test]
    fn broken_html_does_not_panic() {
        let source = "<html><body><p class='a' id=b>글 <a href=\"x\">링크</a> &amp; &#x41; \
                      <ul><li>가<ol><li>나</ol></ul><table><tr><td>1<td>2</table>\
                      <!-- 주석 --><script>a<b</script><img src=x><pre>\n줄\n</pre></p></body>";
        let chars: Vec<char> = source.chars().collect();
        for end in 0..=chars.len() {
            let cut: String = chars[..end].iter().collect();
            parse(&cut);
        }
        for junk in [
            "<",
            "<<<<",
            "</",
            "<a",
            "<a href=",
            "<a href='",
            "<a =",
            "< a>",
            "<!--",
            "<!",
            "&",
            "&#",
            "&#x;",
            "&#99999999999;",
            "<p =x =y>",
            "</p></p></ul></ol>",
            "<title>",
            "<script>",
            "<a b=c d='e' f=\"g\" h>",
            "<a ='x'>",
            "\u{0}<\u{0}>",
        ] {
            parse(junk);
        }
        // 닫히지 않은 것은 끝에서 닫힌 셈 친다.
        assert_eq!(
            kinds(&parse("<h2>머리<p>글")),
            [("h2", "머리"), ("h2", "글")]
        );
        assert_eq!(kinds(&plain("한 줄\n두 줄\n")), [("pre", "한 줄\n두 줄")]);
    }
}
