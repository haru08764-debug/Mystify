//! What the lyrics say in another language.
//!
//! A batch of lines goes to a public endpoint that wants no key, the answers are kept next to the
//! other data of the app, and a line that is already in the language asked for is left out.
use crate::client::ApiClient;
use serde::{Deserialize, Serialize};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    path::PathBuf,
    time::SystemTime,
};

/// The endpoint, which takes several `q` at once and answers in that order.
const ENDPOINT: &str = "https://translate.googleapis.com/translate_a/t";
/// How many lines one request carries.
const BATCH: usize = 24;
/// The longest line that is sent whole.
const LONGEST: usize = 600;
/// The most an answer may be.
const MOST_BYTES: usize = 512 * 1024;
/// How many songs are kept before the oldest go.
const KEPT: usize = 300;

#[derive(Serialize, Deserialize)]
struct Cached {
    version: u8,
    lang: String,
    lines: Vec<Option<String>>,
}

fn folder() -> PathBuf {
    crate::user_data::data_dir().join("translations")
}

fn path(uri: &str, lang: &str) -> PathBuf {
    let mut hash = DefaultHasher::new();
    uri.hash(&mut hash);
    lang.hash(&mut hash);
    folder().join(format!("{:016x}.json", hash.finish()))
}

/// The lines in `lang` as they were worked out before, if they were.
pub fn cached(uri: &str, lang: &str) -> Option<Vec<Option<String>>> {
    let text = std::fs::read_to_string(path(uri, lang)).ok()?;
    let found: Cached = serde_json::from_str(&text).ok()?;
    (found.version == 1 && found.lang == lang).then_some(found.lines)
}

fn keep(uri: &str, lang: &str, lines: &[Option<String>]) {
    let dir = folder();
    let _ = std::fs::create_dir_all(&dir);
    let body = Cached { version: 1, lang: lang.to_owned(), lines: lines.to_vec() };
    if let Ok(body) = serde_json::to_string(&body) {
        let _ = std::fs::write(path(uri, lang), body);
    }
    let Ok(list) = std::fs::read_dir(&dir) else { return };
    let mut files: Vec<(SystemTime, PathBuf)> = list
        .flatten()
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .collect();
    if files.len() > KEPT {
        files.sort();
        let extra = files.len() - KEPT;
        for (_, old) in files.drain(..extra) {
            let _ = std::fs::remove_file(old);
        }
    }
}

/// The address that asks for these lines, each one its own `q` so that the answers come in order.
fn address(lang: &str, lines: &[String]) -> Option<reqwest::Url> {
    let mut url = reqwest::Url::parse(ENDPOINT).ok()?;
    {
        let mut query = url.query_pairs_mut();
        query.append_pair("client", "gtx");
        query.append_pair("sl", "auto");
        query.append_pair("tl", lang);
        for line in lines {
            let text: String = line.chars().take(LONGEST).collect();
            // A blank line still needs its place, so that the answers line up.
            query.append_pair("q", if text.trim().is_empty() { " " } else { text.as_str() });
        }
    }
    Some(url)
}

/// What the service said, line for line. `None` when the answer does not belong to the lines sent.
///
/// A line comes back empty when it was blank to begin with, when the answer is, and when the line
/// was already in the language asked for: there is nothing to show under those.
fn read(answer: &serde_json::Value, lines: &[String], lang: &str) -> Option<Vec<Option<String>>> {
    let items = answer.as_array()?;
    if items.len() != lines.len() {
        return None;
    }
    Some(
        items
            .iter()
            .zip(lines)
            .map(|(item, line)| {
                let (words, from) = match item {
                    serde_json::Value::Array(pair) => (
                        pair.first().and_then(|v| v.as_str()).unwrap_or_default(),
                        pair.get(1).and_then(|v| v.as_str()).unwrap_or_default(),
                    ),
                    serde_json::Value::String(words) => (words.as_str(), ""),
                    _ => ("", ""),
                };
                let nothing = line.trim().is_empty() || words.trim().is_empty() || from == lang;
                if nothing { None } else { Some(words.to_owned()) }
            })
            .collect(),
    )
}

/// The lines in `lang`, worked out and kept for the next time.
pub async fn translate(api: &ApiClient, uri: &str, lang: &str, lines: &[String]) -> Result<Vec<Option<String>>, String> {
    if let Some(found) = cached(uri, lang) {
        return Ok(found);
    }
    if lines.iter().all(|line| line.trim().is_empty()) {
        return Ok(vec![None; lines.len()]);
    }
    let mut out: Vec<Option<String>> = Vec::with_capacity(lines.len());
    for batch in lines.chunks(BATCH) {
        let url = address(lang, batch).ok_or("no address to ask")?;
        let body = api
            .get_public_bytes_limited(url.as_str(), &[], MOST_BYTES)
            .await
            .map_err(|e| e.to_string())?;
        let parsed: serde_json::Value = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
        let found = read(&parsed, batch, lang).ok_or("the service sent another number of lines")?;
        out.extend(found);
    }
    keep(uri, lang, &out);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn lines(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|t| (*t).to_owned()).collect()
    }

    #[test]
    fn lines_come_back_in_order_and_blank_ones_stay_blank() {
        let answer = json!([["こんにちは", "en"], ["", "en"], ["さようなら", "en"]]);
        assert_eq!(
            read(&answer, &lines(&["Hello", "", "Goodbye"]), "ja"),
            Some(vec![Some("こんにちは".to_owned()), None, Some("さようなら".to_owned())])
        );
    }

    #[test]
    fn lines_already_in_the_language_are_left_out() {
        let answer = json!([["東京の夜", "ja"], ["こんにちは", "en"]]);
        assert_eq!(read(&answer, &lines(&["東京の夜", "Hello"]), "ja"), Some(vec![None, Some("こんにちは".to_owned())]));
    }

    #[test]
    fn an_answer_with_another_number_of_lines_is_refused() {
        assert_eq!(read(&json!([["a", "en"]]), &lines(&["one", "two"]), "ja"), None);
        assert_eq!(read(&json!({"error": "x"}), &lines(&["one"]), "ja"), None);
    }

    #[test]
    fn a_plain_string_answer_is_read_too() {
        let answer = json!(["こんにちは", "さようなら"]);
        assert_eq!(
            read(&answer, &lines(&["Hello", "Goodbye"]), "ja"),
            Some(vec![Some("こんにちは".to_owned()), Some("さようなら".to_owned())])
        );
    }

    #[test]
    fn every_line_is_asked_for_and_a_blank_one_keeps_its_place() {
        let url = address("ja", &lines(&["Hello", "  ", "Goodbye"])).expect("an address");
        let asked: Vec<String> = url.query_pairs().filter(|(k, _)| k.as_ref() == "q").map(|(_, v)| v.into_owned()).collect();
        assert_eq!(asked, vec!["Hello".to_owned(), " ".to_owned(), "Goodbye".to_owned()]);
        assert_eq!(url.query_pairs().find(|(k, _)| k.as_ref() == "tl").map(|(_, v)| v.into_owned()), Some("ja".to_owned()));
    }
}
