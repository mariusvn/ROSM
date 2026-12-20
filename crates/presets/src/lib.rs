//! JOSM tagging presets (XML format, https://josm.openstreetmap.de/wiki/TaggingPresets).
//! Supported: group, item, separator, chunk/reference, key, text, combo, multiselect, check, checkgroup,
//! label, link, optional, space, item_separator, preset_link, list_entry. Roles and icons are ignored.

use anyhow::Result;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::HashMap;

struct XmlElement {
    name: String,
    attributes: Vec<(String, String)>,
    children: Vec<XmlElement>,
}

impl XmlElement {
    fn get(&self, key: &str) -> Option<&str> {
        self.attributes.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str())
    }
}

fn parse_dom(text: &str) -> Result<XmlElement> {
    let mut reader = Reader::from_str(text);
    // the bottom element is a document root holding the top-level element
    let mut open_elements = vec![XmlElement { name: String::new(), attributes: vec![], children: vec![] }];
    loop {
        match reader.read_event()? {
            event @ (Event::Start(_) | Event::Empty(_)) => {
                let (start, is_empty) = match &event {
                    Event::Start(start) => (start, false),
                    Event::Empty(start) => (start, true),
                    _ => unreachable!(),
                };
                let mut attributes = Vec::new();
                for attribute in start.attributes() {
                    let attribute = attribute?;
                    attributes.push((attribute.key.as_ref().to_string(), attribute.normalized_value(quick_xml::XmlVersion::Implicit1_0)?.into_owned()));
                }
                let element = XmlElement { name: start.name().as_ref().to_string(), attributes, children: vec![] };
                if is_empty {
                    open_elements.last_mut().unwrap().children.push(element);
                } else {
                    open_elements.push(element);
                }
            }
            Event::End(_) => {
                let element = open_elements.pop().unwrap();
                match open_elements.last_mut() {
                    Some(parent) => parent.children.push(element),
                    None => anyhow::bail!("unbalanced XML"),
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let mut document = open_elements.pop().unwrap();
    document.children.pop().ok_or_else(|| anyhow::anyhow!("empty preset file"))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    Node,
    Way,
    ClosedWay,
    Relation,
    Multipolygon,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Match {
    None,
    Key,
    KeyRequired,
    KeyValue,
    KeyValueRequired,
}

#[derive(Clone, Debug)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

#[derive(Clone, Debug)]
pub enum Field {
    /// Fixed tag set by the preset.
    Key { key: String, value: String },
    Text { key: String, label: String, default: Option<String> },
    Combo { key: String, label: String, choices: Vec<Choice>, editable: bool, default: Option<String> },
    Multi { key: String, label: String, choices: Vec<Choice>, delimiter: char },
    Check { key: String, label: String, on: String, off: String, default_on: bool },
    Label(String),
    Link(String),
    PresetLink(String),
    /// Start of the optional part of the form.
    Optional(String),
    Space,
}

impl Field {
    pub fn key(&self) -> Option<&str> {
        match self {
            Field::Key { key, .. } | Field::Text { key, .. } | Field::Combo { key, .. } | Field::Multi { key, .. } | Field::Check { key, .. } => Some(key),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    /// "Group/Subgroup" path.
    pub group: String,
    pub types: Vec<Type>,
    pub fields: Vec<Field>,
    /// (key, accepted values (empty: any), how it counts)
    matchers: Vec<(String, Vec<String>, Match)>,
}

#[derive(Clone, Debug)]
pub enum Menu {
    Group(String, Vec<Menu>),
    Item(usize),
    Separator,
}

#[derive(Default)]
pub struct Presets {
    pub items: Vec<Item>,
    pub menu: Vec<Menu>,
}

/// What a primitive is, for the preset type filter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Node,
    Way,
    ClosedWay,
    Relation,
    Multipolygon,
}

impl Item {
    /// Tags the preset always sets (its fixed keys, and keys it matches with a single value).
    pub fn fixed_tags(&self) -> Vec<(&str, &str)> {
        let mut tags: Vec<(&str, &str)> =
            self.fields.iter().filter_map(|field| if let Field::Key { key, value } = field { Some((key.as_str(), value.as_str())) } else { None }).collect();
        for (key, values, _) in &self.matchers {
            if let [value] = &values[..] {
                if !tags.iter().any(|(existing_key, _)| existing_key == key) {
                    tags.push((key.as_str(), value.as_str()));
                }
            }
        }
        tags
    }

    pub fn path(&self) -> String {
        if self.group.is_empty() { self.name.clone() } else { format!("{}/{}", self.group, self.name) }
    }

    pub fn applies_to(&self, target: Target) -> bool {
        self.types.is_empty()
            || self.types.iter().any(|&preset_type| match (preset_type, target) {
                (Type::Node, Target::Node) | (Type::Relation, Target::Relation) | (Type::Multipolygon, Target::Multipolygon) => true,
                (Type::Way, Target::Way | Target::ClosedWay) => true,
                (Type::ClosedWay, Target::ClosedWay) => true,
                (Type::Relation, Target::Multipolygon) => true,
                _ => false,
            })
    }

    /// Match score of these tags (None: the preset does not describe them).
    pub fn score(&self, tags: &dyn Fn(&str) -> Option<String>) -> Option<u32> {
        let mut score = 0;
        let mut any_matched = false;
        for (key, accepted_values, match_kind) in &self.matchers {
            let actual_value = tags(key);
            let key_matches = actual_value.is_some();
            let value_matches = match &actual_value {
                Some(actual) => {
                    accepted_values.is_empty() || accepted_values.iter().any(|accepted| accepted == actual || actual.split(';').any(|part| part == accepted))
                }
                None => false,
            };
            match match_kind {
                Match::KeyRequired if !key_matches => return None,
                Match::KeyValueRequired if !value_matches => return None,
                Match::KeyRequired => score += 1,
                Match::KeyValueRequired => score += 2,
                Match::Key if key_matches => score += 1,
                Match::KeyValue if value_matches => score += 2,
                _ => continue,
            }
            any_matched = true;
        }
        any_matched.then_some(score)
    }
}

fn split_list(text: &str, delimiter: char) -> Vec<String> {
    text.split(delimiter).map(|entry| entry.trim().to_string()).filter(|entry| !entry.is_empty()).collect()
}

fn parse_match(attribute: Option<&str>, default: Match) -> Match {
    match attribute {
        Some("none") => Match::None,
        Some("key") => Match::Key,
        Some("key!") => Match::KeyRequired,
        Some("keyvalue") => Match::KeyValue,
        Some("keyvalue!") => Match::KeyValueRequired,
        _ => default,
    }
}

/// Chunks by id, for `reference` elements; references nest at most 8 deep.
struct ParseContext<'a> {
    chunks: HashMap<String, &'a XmlElement>,
}

impl<'a> ParseContext<'a> {
    fn list_entries(&self, element: &XmlElement, choices: &mut Vec<Choice>, depth: u32) {
        for child in &element.children {
            match child.name.as_str() {
                "list_entry" => {
                    let value = child.get("value").unwrap_or("").to_string();
                    let label = child.get("display_value").map(str::to_string).unwrap_or_else(|| value.clone());
                    choices.push(Choice { value, label });
                }
                "reference" if depth < 8 => {
                    if let Some(chunk) = child.get("ref").and_then(|chunk_id| self.chunks.get(chunk_id)) {
                        self.list_entries(chunk, choices, depth + 1);
                    }
                }
                _ => {}
            }
        }
    }

    /// Choices of a combo or multiselect: its `values` attribute, then its list_entry children.
    fn choices(&self, element: &XmlElement, default_delimiter: char) -> (Vec<Choice>, char) {
        let delimiter = element.get("delimiter").and_then(|text| text.chars().next()).unwrap_or(default_delimiter);
        let mut choices = Vec::new();
        if let Some(values_text) = element.get("values") {
            let values = split_list(values_text, delimiter);
            let labels = element.get("display_values").map(|text| split_list(text, delimiter)).unwrap_or_default();
            for (i, value) in values.iter().enumerate() {
                choices.push(Choice { value: value.clone(), label: labels.get(i).cloned().unwrap_or_else(|| value.clone()) });
            }
        }
        self.list_entries(element, &mut choices, 0);
        (choices, delimiter)
    }

    fn fields(&self, element: &XmlElement, item: &mut Item, depth: u32) {
        for child in &element.children {
            let key = child.get("key").unwrap_or("").to_string();
            let label = child.get("text").map(str::to_string).unwrap_or_else(|| key.clone());
            let match_kind = |default| parse_match(child.get("match"), default);
            let field = match child.name.as_str() {
                "key" => {
                    let value = child.get("value").unwrap_or("").to_string();
                    item.matchers.push((key.clone(), vec![value.clone()], match_kind(Match::KeyValueRequired)));
                    Field::Key { key, value }
                }
                "text" => {
                    item.matchers.push((key.clone(), vec![], match_kind(Match::None)));
                    Field::Text { key, label, default: child.get("default").map(str::to_string) }
                }
                "combo" => {
                    let (choices, _) = self.choices(child, ',');
                    item.matchers.push((key.clone(), choices.iter().map(|choice| choice.value.clone()).collect(), match_kind(Match::None)));
                    Field::Combo { key, label, choices, editable: child.get("editable") != Some("false"), default: child.get("default").map(str::to_string) }
                }
                "multiselect" => {
                    let (choices, delimiter) = self.choices(child, ';');
                    item.matchers.push((key.clone(), vec![], match_kind(Match::None)));
                    Field::Multi { key, label, choices, delimiter }
                }
                "check" => {
                    item.matchers.push((key.clone(), vec![child.get("value_on").unwrap_or("yes").to_string()], match_kind(Match::None)));
                    Field::Check {
                        key,
                        label,
                        on: child.get("value_on").unwrap_or("yes").to_string(),
                        off: child.get("value_off").unwrap_or("no").to_string(),
                        default_on: child.get("default") == Some("on"),
                    }
                }
                "label" => Field::Label(label),
                "link" => match child.get("wiki").map(|page| format!("https://wiki.openstreetmap.org/wiki/{page}")).or_else(|| child.get("href").map(str::to_string)) {
                    Some(url) => Field::Link(url),
                    None => continue,
                },
                "preset_link" => Field::PresetLink(child.get("preset_name").unwrap_or("").to_string()),
                "space" | "item_separator" => Field::Space,
                "optional" => {
                    item.fields.push(Field::Optional(child.get("text").unwrap_or(i18n::tr!("Optional")).to_string()));
                    self.fields(child, item, depth);
                    continue;
                }
                "checkgroup" => {
                    self.fields(child, item, depth);
                    continue;
                }
                "reference" if depth < 8 => {
                    if let Some(chunk) = child.get("ref").and_then(|chunk_id| self.chunks.get(chunk_id)) {
                        self.fields(chunk, item, depth + 1);
                    }
                    continue;
                }
                _ => continue,
            };
            item.fields.push(field);
        }
    }

    fn walk(&self, element: &XmlElement, group: &str, items: &mut Vec<Item>, menu: &mut Vec<Menu>) {
        for child in &element.children {
            match child.name.as_str() {
                "group" => {
                    let name = child.get("name").unwrap_or("?");
                    let path = if group.is_empty() { name.to_string() } else { format!("{group}/{name}") };
                    let mut submenu = Vec::new();
                    self.walk(child, &path, items, &mut submenu);
                    menu.push(Menu::Group(name.to_string(), submenu));
                }
                "item" => {
                    let types = child
                        .get("type")
                        .map(|type_list| {
                            type_list
                                .split(',')
                                .filter_map(|type_name| match type_name.trim() {
                                    "node" => Some(Type::Node),
                                    "way" => Some(Type::Way),
                                    "closedway" => Some(Type::ClosedWay),
                                    "relation" => Some(Type::Relation),
                                    "multipolygon" => Some(Type::Multipolygon),
                                    _ => None,
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let mut item = Item { name: child.get("name").unwrap_or("?").to_string(), group: group.to_string(), types, fields: vec![], matchers: vec![] };
                    self.fields(child, &mut item, 0);
                    menu.push(Menu::Item(items.len()));
                    items.push(item);
                }
                "separator" => menu.push(Menu::Separator),
                _ => {}
            }
        }
    }
}

fn collect_chunks<'a>(element: &'a XmlElement, chunks: &mut HashMap<String, &'a XmlElement>) {
    for child in &element.children {
        if child.name == "chunk" {
            if let Some(id) = child.get("id") {
                chunks.insert(id.to_string(), child);
            }
        } else {
            collect_chunks(child, chunks);
        }
    }
}

impl Presets {
    pub fn parse(text: &str) -> Result<Presets> {
        let root = parse_dom(text)?;
        let mut chunks = HashMap::new();
        collect_chunks(&root, &mut chunks);
        let context = ParseContext { chunks };
        let mut presets = Presets::default();
        context.walk(&root, "", &mut presets.items, &mut presets.menu);
        Ok(presets)
    }

    /// Best preset for these tags and this kind of object.
    pub fn best(&self, target: Target, tags: &dyn Fn(&str) -> Option<String>) -> Option<usize> {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.applies_to(target))
            .filter_map(|(index, item)| item.score(tags).map(|score| (score, index)))
            // highest score, then the first in file order
            .max_by_key(|&(score, index)| (score, std::cmp::Reverse(index)))
            .map(|(_, index)| index)
    }

    /// Search by name, group path and fixed tags, best matches first.
    pub fn search(&self, query: &str, target: Option<Target>) -> Vec<usize> {
        let query = query.trim().to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        let mut hits: Vec<(u32, usize)> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| target.is_none_or(|target| item.applies_to(target)))
            .filter_map(|(index, item)| {
                let name = item.name.to_lowercase();
                let fixed_tags = item
                    .fields
                    .iter()
                    .filter_map(|field| match field {
                        Field::Key { key, value } => Some(format!("{key}={value}")),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                let searchable_text = format!("{} {} {}", name, item.group.to_lowercase(), fixed_tags);
                if !words.iter().all(|word| searchable_text.contains(word)) {
                    return None;
                }
                let rank = if name == query { 0 } else if name.starts_with(&query) { 1 } else if name.contains(&query) { 2 } else { 3 };
                Some((rank, index))
            })
            .collect();
        hits.sort();
        hits.into_iter().map(|(_, index)| index).collect()
    }

    pub fn by_name(&self, name: &str) -> Option<usize> {
        self.items.iter().position(|item| item.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn josm() -> Presets {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/defaultpresets.xml");
        Presets::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn parses_josm_defaults() {
        let presets = josm();
        assert!(presets.items.len() > 800, "{} items", presets.items.len());
        let results = presets.search("residential", Some(Target::Way));
        assert!(!results.is_empty());
        // chunks are inlined: road presets carry the surface combo
        let road = &presets.items[presets.by_name("Residential").expect("Residential")];
        assert!(road.fields.iter().any(|field| field.key() == Some("surface")));
    }

    #[test]
    fn matches_tags() {
        let presets = josm();
        let tags = |key: &str| match key {
            "highway" => Some("residential".to_string()),
            "name" => Some("Rue X".to_string()),
            _ => None,
        };
        let best = presets.best(Target::Way, &tags).expect("a preset");
        assert_eq!(presets.items[best].name, "Residential");
        let building_tags = |key: &str| (key == "building").then(|| "yes".to_string());
        let best = presets.best(Target::ClosedWay, &building_tags).expect("building preset");
        assert!(presets.items[best].name.contains("Building"), "{}", presets.items[best].name);
    }
}
