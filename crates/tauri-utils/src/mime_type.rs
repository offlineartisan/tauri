// Copyright 2019-2024 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

//! Determine a mime type from a URI or file contents.

use std::fmt;

const MIMETYPE_PLAIN: &str = "text/plain";
const MAX_KNOWN_EXT_LEN: usize = 6; // "jsonld"

/// [Web Compatible MimeTypes](https://developer.mozilla.org/en-US/docs/Web/HTTP/Basics_of_HTTP/MIME_types#important_mime_types_for_web_developers)
#[allow(missing_docs)]
pub enum MimeType {
  Css,
  Csv,
  Html,
  Ico,
  Js,
  Json,
  Jsonld,
  Mp4,
  OctetStream,
  Rtf,
  Svg,
  Txt,
}

impl std::fmt::Display for MimeType {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.as_str())
  }
}

impl MimeType {
  fn as_str(&self) -> &'static str {
    match self {
      MimeType::Css => "text/css",
      MimeType::Csv => "text/csv",
      MimeType::Html => "text/html",
      MimeType::Ico => "image/vnd.microsoft.icon",
      MimeType::Js => "text/javascript",
      MimeType::Json => "application/json",
      MimeType::Jsonld => "application/ld+json",
      MimeType::Mp4 => "video/mp4",
      MimeType::OctetStream => "application/octet-stream",
      MimeType::Rtf => "application/rtf",
      MimeType::Svg => "image/svg+xml",
      MimeType::Txt => MIMETYPE_PLAIN,
    }
  }

  /// parse a URI suffix to convert text/plain mimeType to their actual web compatible mimeType.
  pub fn parse_from_uri(uri: &str) -> MimeType {
    Self::parse_from_uri_with_fallback(uri, Self::Html)
  }

  /// parse a URI suffix to convert text/plain mimeType to their actual web compatible mimeType with specified fallback for unknown file extensions.
  pub fn parse_from_uri_with_fallback(uri: &str, fallback: MimeType) -> MimeType {
    Self::uri_known_extension(uri).unwrap_or(fallback)
  }

  /// resolve a known extension directly from a URI path without allocating, ignoring query strings and fragments.
  fn uri_known_extension(uri: &str) -> Option<MimeType> {
    let bytes = uri.as_bytes();
    let path_end = memchr::memchr2(b'?', b'#', bytes).unwrap_or(bytes.len());
    let path = &bytes[..path_end];
    // Every known extension is 2..=6 ASCII bytes, so a `.` earlier than 7 bytes from the end cannot match.
    // Any slice crossing `/` or `\` is also rejected by `from_known_extension`, because known extensions contain only ASCII letters and digits.
    let start = path.len().saturating_sub(MAX_KNOWN_EXT_LEN + 1);
    let mut i = path.len();
    while i > start {
      i -= 1;
      if path[i] == b'.' {
        if i == 0 || matches!(path[i - 1], b'/' | b'\\') {
          return None;
        }
        return Self::from_known_extension(&path[i + 1..]);
      }
    }
    None
  }

  /// map a file extension slice (ASCII case-insensitively) to a known mime type without allocating.
  fn from_known_extension(suffix: &[u8]) -> Option<MimeType> {
    let mime = match suffix.len() {
      2 if suffix.eq_ignore_ascii_case(b"js") => Self::Js,
      3 => {
        let lower = [
          suffix[0].to_ascii_lowercase(),
          suffix[1].to_ascii_lowercase(),
          suffix[2].to_ascii_lowercase(),
        ];
        match &lower {
          b"bin" => Self::OctetStream,
          b"css" => Self::Css,
          b"csv" => Self::Csv,
          b"ico" => Self::Ico,
          b"mjs" => Self::Js,
          b"mp4" => Self::Mp4,
          b"rtf" => Self::Rtf,
          b"svg" => Self::Svg,
          b"txt" => Self::Txt,
          _ => return None,
        }
      }
      4 => {
        let lower = [
          suffix[0].to_ascii_lowercase(),
          suffix[1].to_ascii_lowercase(),
          suffix[2].to_ascii_lowercase(),
          suffix[3].to_ascii_lowercase(),
        ];
        match &lower {
          b"html" => Self::Html,
          b"json" => Self::Json,
          b"less" | b"sass" | b"styl" => Self::Css,
          _ => return None,
        }
      }
      6 if suffix.eq_ignore_ascii_case(b"jsonld") => Self::Jsonld,
      _ => return None,
    };
    Some(mime)
  }

  /// text types that `infer` can't detect from content, so the extension is used as is.
  fn is_text(&self) -> bool {
    matches!(
      self,
      Self::Css
        | Self::Csv
        | Self::Html
        | Self::Js
        | Self::Json
        | Self::Jsonld
        | Self::Svg
        | Self::Txt
    )
  }

  /// infer mimetype from content (or) URI if needed.
  pub fn parse(content: &[u8], uri: &str) -> String {
    Self::parse_with_fallback(content, uri, Self::Html)
  }
  /// get the mimetype from the URI extension for text types, otherwise infer it from content (or) URI with specified fallback.
  pub fn parse_with_fallback(content: &[u8], uri: &str, fallback: MimeType) -> String {
    let known = Self::uri_known_extension(uri);
    if let Some(ref mime) = known {
      if mime.is_text() {
        return mime.as_str().to_owned();
      }
    }

    match infer::get(content).map(|info| info.mime_type()) {
      Some(mime) if mime != MIMETYPE_PLAIN => mime.to_owned(),
      _ => known.unwrap_or(fallback).as_str().to_owned(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn should_parse_mimetype_from_uri() {
    let css = MimeType::parse_from_uri(
      "https://unpkg.com/browse/bootstrap@4.1.0/dist/css/bootstrap-grid.css",
    )
    .to_string();
    assert_eq!(css, "text/css".to_string());

    let csv: String = MimeType::parse_from_uri("https://example.com/random.csv").to_string();
    assert_eq!(csv, "text/csv".to_string());

    let ico: String =
      MimeType::parse_from_uri("https://icons.duckduckgo.com/ip3/microsoft.com.ico").to_string();
    assert_eq!(ico, String::from("image/vnd.microsoft.icon"));

    let html: String = MimeType::parse_from_uri("https://tauri.app/index.html").to_string();
    assert_eq!(html, String::from("text/html"));

    let js: String =
      MimeType::parse_from_uri("https://unpkg.com/react@17.0.1/umd/react.production.min.js")
        .to_string();
    assert_eq!(js, "text/javascript".to_string());

    let json: String =
      MimeType::parse_from_uri("https://unpkg.com/browse/react@17.0.1/build-info.json").to_string();
    assert_eq!(json, String::from("application/json"));

    let jsonld: String = MimeType::parse_from_uri("https:/example.com/hello.jsonld").to_string();
    assert_eq!(jsonld, String::from("application/ld+json"));

    let mjs: String = MimeType::parse_from_uri("https://example.com/bundled.mjs").to_string();
    assert_eq!(mjs, String::from("text/javascript"));

    let mp4: String = MimeType::parse_from_uri("https://example.com/video.mp4").to_string();
    assert_eq!(mp4, String::from("video/mp4"));

    let rtf: String = MimeType::parse_from_uri("https://example.com/document.rtf").to_string();
    assert_eq!(rtf, String::from("application/rtf"));

    let svg: String = MimeType::parse_from_uri("https://example.com/picture.svg").to_string();
    assert_eq!(svg, String::from("image/svg+xml"));

    let txt: String = MimeType::parse_from_uri("https://example.com/file.txt").to_string();
    assert_eq!(txt, String::from("text/plain"));

    let custom_scheme = MimeType::parse_from_uri("wry://tauri.app").to_string();
    assert_eq!(custom_scheme, String::from("text/html"));
  }

  #[test]
  fn should_ignore_extension_case() {
    assert_eq!(
      MimeType::parse_from_uri("assets/app.JS").to_string(),
      "text/javascript"
    );
    assert_eq!(
      MimeType::parse_from_uri("assets/Style.Css").to_string(),
      "text/css"
    );
    assert_eq!(
      MimeType::parse(
        b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>",
        "Logo.SVG"
      ),
      "image/svg+xml"
    );
    assert_eq!(
      MimeType::parse(b"<?xml version=\"1.0\"?><svg></svg>", "Logo.SVG"),
      "image/svg+xml"
    );
  }

  #[test]
  fn should_prefer_extension_over_content_for_text_types() {
    let js = b"var e=1;function t(h){if(h.slice(0,5)===`%PDF-`)return`application/pdf`}export{t};";
    assert_eq!(MimeType::parse(js, "/assets/x.js"), "text/javascript");
    assert_eq!(MimeType::parse(js, "/assets/x.mjs"), "text/javascript");
    assert_eq!(
      MimeType::parse(b"/* %PDF- */ a{}", "/assets/x.css"),
      "text/css"
    );
    assert_eq!(
      MimeType::parse(b"%PDF-1.7", "/assets/readme.txt"),
      "text/plain"
    );
    // other types still use the content
    assert_eq!(
      MimeType::parse(b"%PDF-1.7", "/video.mp4"),
      "application/pdf"
    );
    assert_eq!(MimeType::parse(b"%PDF-1.7", "/doc.pdf"), "application/pdf");
    assert_eq!(
      MimeType::parse(b"\0asm\x01\0\0\0", "/app.wasm"),
      "application/wasm"
    );
  }

  #[test]
  fn should_ignore_query_and_fragment_in_uri() {
    assert_eq!(
      MimeType::parse_from_uri("/app.js?v=1#main").to_string(),
      "text/javascript"
    );
    assert_eq!(
      MimeType::parse_from_uri("/app.js?v=1").to_string(),
      "text/javascript"
    );
    assert_eq!(
      MimeType::parse_from_uri("/app.js#main").to_string(),
      "text/javascript"
    );
    assert_eq!(
      MimeType::parse_from_uri("/app.js#top?v=1").to_string(),
      "text/javascript"
    );
    assert_eq!(
      MimeType::parse_from_uri("/app.js?redirect=/home").to_string(),
      "text/javascript"
    );
    assert_eq!(
      MimeType::parse_from_uri("/app.js#/dashboard").to_string(),
      "text/javascript"
    );
    assert_eq!(
      MimeType::parse_from_uri("/app.js?dir=a\\b").to_string(),
      "text/javascript"
    );
    assert_eq!(
      MimeType::parse_from_uri("https://example.com/style.CSS?hash=abc").to_string(),
      "text/css"
    );
    assert_eq!(
      MimeType::parse_from_uri("https://example.com/file.BIN?download=1").to_string(),
      "application/octet-stream"
    );
    assert_eq!(
      MimeType::parse(b"<?xml version=\"1.0\"?><svg></svg>", "/logo.svg?raw=1"),
      "image/svg+xml"
    );
    assert_eq!(
      MimeType::parse_from_uri("https://example.com/page.html?ref=foo.js").to_string(),
      "text/html"
    );
    assert_eq!(
      MimeType::parse_from_uri("https://example.com/page?file=foo.js").to_string(),
      "text/html"
    );
    assert_eq!(
      MimeType::parse_from_uri("https://example.com/page#section.css").to_string(),
      "text/html"
    );
    assert_eq!(
      MimeType::parse_from_uri_with_fallback(
        "https://example.com/index.html#top",
        MimeType::OctetStream
      )
      .to_string(),
      "text/html"
    );
  }

  #[test]
  fn should_not_match_dotless_names_or_dotfiles_as_extensions() {
    let html = b"<!DOCTYPE html><html></html>";
    for name in [
      "js", "JS", "css", "mjs", "txt", "csv", "svg", "json", "jsonld", "html", "ico", "mp4", "rtf",
      "bin", "BIN",
    ] {
      assert_eq!(
        MimeType::parse(html, name),
        "text/html",
        "unexpected mime for dotless route `{name}`"
      );
      assert_eq!(
        MimeType::parse_with_fallback(html, name, MimeType::OctetStream),
        "text/html",
        "unexpected mime with octet-stream fallback for `{name}`"
      );
      assert_eq!(
        MimeType::parse_from_uri_with_fallback(name, MimeType::OctetStream).to_string(),
        "application/octet-stream",
        "dotless `{name}` should use fallback"
      );
    }

    assert_eq!(MimeType::parse_from_uri("js").to_string(), "text/html");
    assert_eq!(MimeType::parse_from_uri("css").to_string(), "text/html");
    assert_eq!(MimeType::parse_from_uri("bin").to_string(), "text/html");
    assert_eq!(
      MimeType::parse_from_uri_with_fallback("about", MimeType::Txt).to_string(),
      "text/plain"
    );
    assert_eq!(
      MimeType::parse_from_uri("tauri://localhost").to_string(),
      "text/html"
    );
    assert_eq!(MimeType::parse_from_uri("").to_string(), "text/html");
    assert_eq!(MimeType::parse_from_uri("/").to_string(), "text/html");
    assert_eq!(
      MimeType::parse_from_uri_with_fallback("/assets/v1.0/css", MimeType::OctetStream).to_string(),
      "application/octet-stream"
    );
    assert_eq!(
      MimeType::parse_from_uri_with_fallback("/assets/foo.js/", MimeType::OctetStream).to_string(),
      "application/octet-stream"
    );
    assert_eq!(
      MimeType::parse_from_uri("C:\\dir\\app.js").to_string(),
      "text/javascript"
    );
    assert_eq!(
      MimeType::parse_from_uri_with_fallback("C:\\dir.v1\\js", MimeType::OctetStream).to_string(),
      "application/octet-stream"
    );
    assert_eq!(
      MimeType::parse_from_uri_with_fallback("C:\\dir\\.js", MimeType::OctetStream).to_string(),
      "application/octet-stream"
    );
    assert_eq!(
      MimeType::parse_from_uri_with_fallback(".js", MimeType::OctetStream).to_string(),
      "application/octet-stream"
    );
    assert_eq!(
      MimeType::parse_from_uri_with_fallback("/dir/.js", MimeType::OctetStream).to_string(),
      "application/octet-stream"
    );
    assert_eq!(
      MimeType::parse_from_uri(".env.json").to_string(),
      "application/json"
    );
    assert_eq!(
      MimeType::parse_from_uri("..js").to_string(),
      "text/javascript"
    );
    assert_eq!(
      MimeType::parse_from_uri_with_fallback("file.", MimeType::OctetStream).to_string(),
      "application/octet-stream"
    );
    assert_eq!(
      MimeType::parse_from_uri_with_fallback("foo.js.", MimeType::OctetStream).to_string(),
      "application/octet-stream"
    );
    assert_eq!(
      MimeType::parse_from_uri_with_fallback("foo.js.a", MimeType::OctetStream).to_string(),
      "application/octet-stream"
    );
    assert_eq!(
      MimeType::parse_from_uri("assets/页面.css").to_string(),
      "text/css"
    );
    assert_eq!(
      MimeType::parse(b"raw opaque bytes", "data.bin"),
      "application/octet-stream"
    );
    assert_eq!(MimeType::parse(b"%PDF-1.7", "data.bin"), "application/pdf");
  }

  #[test]
  fn should_match_all_known_extensions_and_boundaries_case_insensitively() {
    for (uri, expected) in [
      ("a.js", "text/javascript"),
      ("a.JS", "text/javascript"),
      ("a.mjs", "text/javascript"),
      ("a.MJS", "text/javascript"),
      ("a.css", "text/css"),
      ("a.LESS", "text/css"),
      ("a.SaSs", "text/css"),
      ("a.STYL", "text/css"),
      ("a.CSV", "text/csv"),
      ("a.HTML", "text/html"),
      ("a.ICO", "image/vnd.microsoft.icon"),
      ("a.JSON", "application/json"),
      ("a.jsonld", "application/ld+json"),
      ("a.JSONLD", "application/ld+json"),
      ("a.MP4", "video/mp4"),
      ("a.RTF", "application/rtf"),
      ("a.SVG", "image/svg+xml"),
      ("a.TXT", "text/plain"),
      ("a.BIN", "application/octet-stream"),
    ] {
      assert_eq!(
        MimeType::parse_from_uri_with_fallback(uri, MimeType::OctetStream).to_string(),
        expected,
        "mismatch for `{uri}`"
      );
    }

    // 7-byte and non-ASCII extensions must not match earlier dots or ASCII extensions.
    for uri in [
      "foo.js.1234567",
      "a.jsonld2",
      "a.1234567",
      "a.\u{00E9}s",
      "a.c\u{00A0}s",
    ] {
      assert_eq!(
        MimeType::parse_from_uri_with_fallback(uri, MimeType::OctetStream).to_string(),
        "application/octet-stream",
        "unexpected match for `{uri}`"
      );
    }
  }
}
