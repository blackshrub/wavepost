//! Texts with places to fill in, such as `Hi {{name}}`, in any field of a message. `{{name|friend}}` says what stands
//! there when the name is not known.

use std::collections::BTreeMap;

use rusqlite::{OptionalExtension, params};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

use crate::content::Content;
use crate::core::{ApiError, Core, now};

pub type Variables = BTreeMap<String, String>;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Template {
    pub id: String,
    pub content: Content,
    /// The names to fill in.
    pub variables: Vec<String>,
    pub updated_at: i64,
}

/// What stands in one `{{name|friend}}`.
struct Place<'a> {
    start: usize,
    end: usize,
    name: &'a str,
    or: Option<&'a str>,
}

fn places(text: &str) -> Vec<Place<'_>> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find("{{").map(|i| i + from) {
        let Some(end) = text[start..].find("}}").map(|i| i + start) else { break };
        let inside = &text[start + 2..end];
        let (name, or) = inside.split_once('|').map_or((inside, None), |(name, or)| (name, Some(or.trim())));
        let name = name.trim();
        if !name.is_empty() && name.len() <= 64 && !name.contains(['{', '\n']) {
            found.push(Place { start, end: end + 2, name, or });
        }
        from = end + 2;
    }
    found
}

pub(crate) fn has_places(text: &str) -> bool {
    !places(text).is_empty()
}

pub(crate) fn value<'a>(with: &'a Variables, name: &str) -> Option<&'a String> {
    with.get(name).or_else(|| with.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v))
}

fn each_text(value: &mut Value, work: &mut impl FnMut(&mut String)) {
    match value {
        Value::String(text) => work(text),
        Value::Array(all) => all.iter_mut().for_each(|v| each_text(v, work)),
        Value::Object(all) => all.values_mut().for_each(|v| each_text(v, work)),
        _ => {}
    }
}

fn value_of(content: &Content) -> Value {
    serde_json::to_value(content).unwrap_or_default()
}

pub fn names(content: &Content) -> Vec<String> {
    let mut found = Vec::new();
    each_text(&mut value_of(content), &mut |text| {
        for Place { name, .. } in places(text) {
            if !found.iter().any(|n| n == name) {
                found.push(name.to_owned());
            }
        }
    });
    found
}

/// Fills in one text for showing it. A place without a value stays as it is.
pub fn fill_text(text: &str, variables: &Value, phone: &str) -> String {
    let given = |name: &str| {
        let known = variables.as_object().into_iter().flatten();
        let own = known.filter(|(k, _)| k.eq_ignore_ascii_case(name)).find_map(|(_, v)| v.as_str());
        own.or_else(|| name.eq_ignore_ascii_case("phone").then(|| phone.split('@').next().unwrap_or(phone)))
    };
    let (mut done, mut from) = (String::with_capacity(text.len()), 0);
    for Place { start, end, name, or } in places(text) {
        done.push_str(&text[from..start]);
        done.push_str(given(name).or(or).unwrap_or(&text[start..end]));
        from = end;
    }
    done + &text[from..]
}

/// Fills in every place once. What a value contains is never filled in again.
pub fn fill(content: &Content, with: &Variables) -> Result<Content, ApiError> {
    let mut value = value_of(content);
    fill_all(&mut value, with)?;
    serde_json::from_value(value).map_err(|e| ApiError::new(422, "VALIDATION_ERROR", e.to_string()))
}

/// The same for every text in a value.
pub(crate) fn fill_all(all: &mut Value, with: &Variables) -> Result<(), ApiError> {
    let mut missing: Vec<String> = Vec::new();
    each_text(all, &mut |text| {
        let mut done = String::with_capacity(text.len());
        let mut from = 0;
        for Place { start, end, name, or } in places(text) {
            done.push_str(&text[from..start]);
            // An empty cell of a table is a name that nobody knows.
            let known = value(with, name).map(String::as_str);
            match or.map_or(known, |or| known.filter(|v| !v.trim().is_empty()).or(Some(or))) {
                Some(value) => done.push_str(value),
                None if !missing.iter().any(|m| m == name) => missing.push(name.to_owned()),
                None => {}
            }
            from = end;
        }
        if from > 0 {
            done.push_str(&text[from..]);
            *text = done;
        }
    });
    if !missing.is_empty() {
        let text = format!("No value for {}.", missing.join(", "));
        return Err(ApiError::new(422, "VARIABLE_MISSING", text));
    }
    Ok(())
}

impl Core {
    /// Fetches the files of a message that is kept for later, so they are still there when it is sent.
    pub async fn keep_files(&self, content: &mut Content) -> Result<(), ApiError> {
        for file in content.files() {
            if !file.url.as_deref().is_some_and(|u| u.contains("{{")) {
                self.media.fill(file).await?;
            }
        }
        Ok(())
    }

    pub async fn templates(&self) -> Result<Vec<Template>, ApiError> {
        let rows = self.store.read(|c| {
            c.prepare_cached("SELECT id, content, updated_at FROM templates ORDER BY id")?
                .query_map([], template)?
                .collect()
        });
        Ok(rows.await?)
    }

    pub fn template(&self, id: &str) -> Result<Template, ApiError> {
        let found = self.store.read_now(|c| {
            c.prepare_cached("SELECT id, content, updated_at FROM templates WHERE id = ?1")?
                .query_row([id], template)
                .optional()
        })?;
        found.ok_or_else(|| ApiError::new(404, "TEMPLATE_NOT_FOUND", format!("There is no template \"{id}\".")))
    }

    pub async fn save_template(&self, id: String, mut content: Content) -> Result<Template, ApiError> {
        if id.is_empty() || id.len() > 64 || id.contains('/') {
            return Err(ApiError::new(400, "VALIDATION_ERROR", "id: 1 to 64 characters, without a slash."));
        }
        content.check()?;
        self.keep_files(&mut content).await?;
        let (row, text) = (id.clone(), value_of(&content).to_string());
        self.store
            .write(move |c| {
                c.execute(
                    "INSERT INTO templates (id, content, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)
                     ON CONFLICT DO UPDATE SET content = ?2, updated_at = ?3",
                    params![row, text, now()],
                )
            })
            .await?;
        crate::cluster::whole::shared_changed().await;
        self.template(&id)
    }

    pub async fn remove_template(&self, id: String) -> Result<(), ApiError> {
        self.template(&id)?;
        self.store.write(move |c| c.execute("DELETE FROM templates WHERE id = ?1", [id])).await?;
        crate::cluster::whole::shared_changed().await;
        Ok(())
    }
}

fn template(r: &rusqlite::Row) -> rusqlite::Result<Template> {
    let broken = || Content::Other { kind: "broken".into(), text: None };
    let content: Content = serde_json::from_str(&r.get::<_, String>(1)?).unwrap_or_else(|_| broken());
    Ok(Template { id: r.get(0)?, variables: names(&content), content, updated_at: r.get(2)? })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(text: &str) -> Content {
        Content::Text { text: text.into(), link_preview: false }
    }

    #[test]
    fn places_are_filled_once_and_a_missing_value_is_named() {
        let with = Variables::from([("name".into(), "Ana {{code}}".into()), ("Code".into(), "7".into())]);
        let asked = text("Hi {{ name }}, {{code}} {{}} {{open");
        assert_eq!(names(&asked), ["name", "code"]);
        assert_eq!(fill(&asked, &with).unwrap().text(), Some("Hi Ana {{code}}, 7 {{}} {{open"));
        let or = text("Hi {{ghost | friend}}, {{name|friend}}");
        assert_eq!(names(&or), ["ghost", "name"]);
        assert_eq!(fill(&or, &with).unwrap().text(), Some("Hi friend, Ana {{code}}"));
        let empty = Variables::from([("name".into(), " ".into())]);
        assert_eq!(fill(&text("{{name|friend}}{{name}}"), &empty).unwrap().text(), Some("friend "));
        assert!(fill(&text("{{ghost}}"), &with).unwrap_err().message.contains("ghost"));
    }
}
