//! JOSM tagging presets (XML format, https://josm.openstreetmap.de/wiki/TaggingPresets).
//! Supported: group, item, separator, chunk/reference, key, text, combo, multiselect, check, checkgroup,
//! label, link, optional, space, item_separator, preset_link, list_entry. Roles and icons are ignored.

use anyhow::Result;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::HashMap;

struct El {
    name: String,
    attrs: Vec<(String, String)>,
    kids: Vec<El>,
}

impl El {
    fn get(&self, k: &str) -> Option<&str> {
        self.attrs.iter().find(|a| a.0 == k).map(|a| a.1.as_str())
    }
}

fn parse_dom(text: &str) -> Result<El> {
    let mut r = Reader::from_str(text);
    let mut stack = vec![El { name: String::new(), attrs: vec![], kids: vec![] }];
    loop {
        match r.read_event()? {
            ev @ (Event::Start(_) | Event::Empty(_)) => {
                let (e, empty) = match &ev {
                    Event::Start(e) => (e, false),
                    Event::Empty(e) => (e, true),
                    _ => unreachable!(),
                };
                let mut attrs = Vec::new();
                for a in e.attributes() {
                    let a = a?;
                    attrs.push((a.key.as_ref().to_string(), a.normalized_value(quick_xml::XmlVersion::Implicit1_0)?.into_owned()));
                }
                let el = El { name: e.name().as_ref().to_string(), attrs, kids: vec![] };
                if empty {
                    stack.last_mut().unwrap().kids.push(el);
                } else {
                    stack.push(el);
                }
            }
            Event::End(_) => {
                let el = stack.pop().unwrap();
                match stack.last_mut() {
                    Some(p) => p.kids.push(el),
                    None => anyhow::bail!("unbalanced XML"),
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let mut root = stack.pop().unwrap();
    root.kids.pop().ok_or_else(|| anyhow::anyhow!("empty preset file"))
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
        let mut out: Vec<(&str, &str)> = self.fields.iter().filter_map(|f| if let Field::Key { key, value } = f { Some((key.as_str(), value.as_str())) } else { None }).collect();
        for (k, vals, _) in &self.matchers {
            if let [v] = &vals[..] {
                if !out.iter().any(|(ok, _)| ok == k) {
                    out.push((k.as_str(), v.as_str()));
                }
            }
        }
        out
    }

    pub fn path(&self) -> String {
        if self.group.is_empty() { self.name.clone() } else { format!("{}/{}", self.group, self.name) }
    }

    pub fn applies_to(&self, t: Target) -> bool {
        self.types.is_empty()
            || self.types.iter().any(|&x| match (x, t) {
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
        let mut any = false;
        for (k, v, m) in &self.matchers {
            let have = tags(k);
            let ok_key = have.is_some();
            let ok_val = match &have {
                Some(h) => v.is_empty() || v.iter().any(|v| v == h || h.split(';').any(|x| x == v)),
                None => false,
            };
            match m {
                Match::KeyRequired if !ok_key => return None,
                Match::KeyValueRequired if !ok_val => return None,
                Match::KeyRequired => score += 1,
                Match::KeyValueRequired => score += 2,
                Match::Key if ok_key => score += 1,
                Match::KeyValue if ok_val => score += 2,
                _ => continue,
            }
            any = true;
        }
        any.then_some(score)
    }
}

fn split_list(s: &str, delim: char) -> Vec<String> {
    s.split(delim).map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

fn parse_match(s: Option<&str>, default: Match) -> Match {
    match s {
        Some("none") => Match::None,
        Some("key") => Match::Key,
        Some("key!") => Match::KeyRequired,
        Some("keyvalue") => Match::KeyValue,
        Some("keyvalue!") => Match::KeyValueRequired,
        _ => default,
    }
}

struct Ctx<'a> {
    chunks: HashMap<String, &'a El>,
}

impl<'a> Ctx<'a> {
    fn choices(&self, e: &El, out: &mut Vec<Choice>, depth: u32) {
        for k in &e.kids {
            match k.name.as_str() {
                "list_entry" => {
                    let v = k.get("value").unwrap_or("").to_string();
                    let l = k.get("display_value").map(str::to_string).unwrap_or_else(|| v.clone());
                    out.push(Choice { value: v, label: l });
                }
                "reference" if depth < 8 => {
                    if let Some(c) = k.get("ref").and_then(|r| self.chunks.get(r)) {
                        self.choices(c, out, depth + 1);
                    }
                }
                _ => {}
            }
        }
    }

    fn list(&self, e: &El, default_delim: char) -> (Vec<Choice>, char) {
        let delim = e.get("delimiter").and_then(|d| d.chars().next()).unwrap_or(default_delim);
        let mut out = Vec::new();
        if let Some(vals) = e.get("values") {
            let vals = split_list(vals, delim);
            let labels = e.get("display_values").map(|d| split_list(d, delim)).unwrap_or_default();
            for (i, v) in vals.iter().enumerate() {
                out.push(Choice { value: v.clone(), label: labels.get(i).cloned().unwrap_or_else(|| v.clone()) });
            }
        }
        self.choices(e, &mut out, 0);
        (out, delim)
    }

    fn fields(&self, e: &El, item: &mut Item, depth: u32) {
        for k in &e.kids {
            let key = k.get("key").unwrap_or("").to_string();
            let label = k.get("text").map(str::to_string).unwrap_or_else(|| key.clone());
            let m = |d| parse_match(k.get("match"), d);
            let field = match k.name.as_str() {
                "key" => {
                    let value = k.get("value").unwrap_or("").to_string();
                    item.matchers.push((key.clone(), vec![value.clone()], m(Match::KeyValueRequired)));
                    Field::Key { key, value }
                }
                "text" => {
                    item.matchers.push((key.clone(), vec![], m(Match::None)));
                    Field::Text { key, label, default: k.get("default").map(str::to_string) }
                }
                "combo" => {
                    let (choices, _) = self.list(k, ',');
                    item.matchers.push((key.clone(), choices.iter().map(|c| c.value.clone()).collect(), m(Match::None)));
                    Field::Combo { key, label, choices, editable: k.get("editable") != Some("false"), default: k.get("default").map(str::to_string) }
                }
                "multiselect" => {
                    let (choices, delimiter) = self.list(k, ';');
                    item.matchers.push((key.clone(), vec![], m(Match::None)));
                    Field::Multi { key, label, choices, delimiter }
                }
                "check" => {
                    item.matchers.push((key.clone(), vec![k.get("value_on").unwrap_or("yes").to_string()], m(Match::None)));
                    Field::Check {
                        key,
                        label,
                        on: k.get("value_on").unwrap_or("yes").to_string(),
                        off: k.get("value_off").unwrap_or("no").to_string(),
                        default_on: k.get("default") == Some("on"),
                    }
                }
                "label" => Field::Label(label),
                "link" => match k.get("wiki").map(|w| format!("https://wiki.openstreetmap.org/wiki/{w}")).or_else(|| k.get("href").map(str::to_string)) {
                    Some(u) => Field::Link(u),
                    None => continue,
                },
                "preset_link" => Field::PresetLink(k.get("preset_name").unwrap_or("").to_string()),
                "space" | "item_separator" => Field::Space,
                "optional" => {
                    item.fields.push(Field::Optional(k.get("text").unwrap_or("Optional").to_string()));
                    self.fields(k, item, depth);
                    continue;
                }
                "checkgroup" => {
                    self.fields(k, item, depth);
                    continue;
                }
                "reference" if depth < 8 => {
                    if let Some(c) = k.get("ref").and_then(|r| self.chunks.get(r)) {
                        self.fields(c, item, depth + 1);
                    }
                    continue;
                }
                _ => continue,
            };
            item.fields.push(field);
        }
    }

    fn walk(&self, e: &El, group: &str, items: &mut Vec<Item>, menu: &mut Vec<Menu>) {
        for k in &e.kids {
            match k.name.as_str() {
                "group" => {
                    let name = k.get("name").unwrap_or("?");
                    let path = if group.is_empty() { name.to_string() } else { format!("{group}/{name}") };
                    let mut sub = Vec::new();
                    self.walk(k, &path, items, &mut sub);
                    menu.push(Menu::Group(name.to_string(), sub));
                }
                "item" => {
                    let types = k
                        .get("type")
                        .map(|t| {
                            t.split(',')
                                .filter_map(|x| match x.trim() {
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
                    let mut item = Item { name: k.get("name").unwrap_or("?").to_string(), group: group.to_string(), types, fields: vec![], matchers: vec![] };
                    self.fields(k, &mut item, 0);
                    menu.push(Menu::Item(items.len()));
                    items.push(item);
                }
                "separator" => menu.push(Menu::Separator),
                _ => {}
            }
        }
    }
}

fn collect_chunks<'a>(e: &'a El, out: &mut HashMap<String, &'a El>) {
    for k in &e.kids {
        if k.name == "chunk" {
            if let Some(id) = k.get("id") {
                out.insert(id.to_string(), k);
            }
        } else {
            collect_chunks(k, out);
        }
    }
}

impl Presets {
    pub fn parse(text: &str) -> Result<Presets> {
        let root = parse_dom(text)?;
        let mut chunks = HashMap::new();
        collect_chunks(&root, &mut chunks);
        let ctx = Ctx { chunks };
        let mut p = Presets::default();
        ctx.walk(&root, "", &mut p.items, &mut p.menu);
        Ok(p)
    }

    /// Best preset for these tags and this kind of object.
    pub fn best(&self, t: Target, tags: &dyn Fn(&str) -> Option<String>) -> Option<usize> {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, it)| it.applies_to(t))
            .filter_map(|(i, it)| it.score(tags).map(|s| (s, i)))
            .max_by_key(|&(s, i)| (s, std::cmp::Reverse(i)))
            .map(|x| x.1)
    }

    /// Search by name, group path and fixed tags, best matches first.
    pub fn search(&self, q: &str, t: Option<Target>) -> Vec<usize> {
        let q = q.trim().to_lowercase();
        let words: Vec<&str> = q.split_whitespace().collect();
        let mut hits: Vec<(u32, usize)> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, it)| t.is_none_or(|t| it.applies_to(t)))
            .filter_map(|(i, it)| {
                let name = it.name.to_lowercase();
                let hay = format!("{} {} {}", name, it.group.to_lowercase(), it.fields.iter().filter_map(|f| match f {
                    Field::Key { key, value } => Some(format!("{key}={value}")),
                    _ => None,
                }).collect::<Vec<_>>().join(" "));
                if !words.iter().all(|w| hay.contains(w)) {
                    return None;
                }
                let rank = if name == q { 0 } else if name.starts_with(&q) { 1 } else if name.contains(&q) { 2 } else { 3 };
                Some((rank, i))
            })
            .collect();
        hits.sort();
        hits.into_iter().map(|x| x.1).collect()
    }

    pub fn by_name(&self, name: &str) -> Option<usize> {
        self.items.iter().position(|i| i.name == name)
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
        let p = josm();
        assert!(p.items.len() > 800, "{} items", p.items.len());
        let res = p.search("residential", Some(Target::Way));
        assert!(!res.is_empty());
        // chunks are inlined: road presets carry the surface combo
        let road = &p.items[p.by_name("Residential").expect("Residential")];
        assert!(road.fields.iter().any(|f| f.key() == Some("surface")));
    }

    #[test]
    fn matches_tags() {
        let p = josm();
        let tags = |k: &str| match k {
            "highway" => Some("residential".to_string()),
            "name" => Some("Rue X".to_string()),
            _ => None,
        };
        let best = p.best(Target::Way, &tags).expect("a preset");
        assert_eq!(p.items[best].name, "Residential");
        let b = |k: &str| (k == "building").then(|| "yes".to_string());
        let best = p.best(Target::ClosedWay, &b).expect("building preset");
        assert!(p.items[best].name.contains("Building"), "{}", p.items[best].name);
    }
}
