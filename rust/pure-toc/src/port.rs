//! The Rust port of `src/pure-toc.js`.

#![forbid(unsafe_code)]

use indexmap::IndexMap;
use serde_json::Value;

fn key(v: &Value, next_ref: &mut usize) -> String {
    if crate::js::is_undefined(v) {
        return "u".into();
    }
    if let Some(u) = crate::js::string_units(v) {
        return format!("s:{u:?}");
    }
    if let Some(n) = crate::js::as_number(v) {
        let bits = (n + 0.0).to_bits();
        return format!("d:{bits:x}");
    }
    match v {
        Value::Null => "n".into(),
        Value::Bool(b) => format!("b:{b}"),
        _ => {
            *next_ref += 1;
            format!("r:{next_ref}")
        }
    }
}

const FALSY: [&str; 6] = ["u", "n", "b:false", "s:[]", "d:0", "d:7ff8000000000000"];

fn truthy_key(k: &str) -> bool {
    !FALSY.contains(&k)
}

fn truthy(v: &Value) -> bool {
    truthy_key(&key(v, &mut 0))
}

fn prop(v: &Value, name: &str) -> Result<Value, String> {
    if matches!(v, Value::Null) || crate::js::is_undefined(v) {
        let kind = ["undefined", "null"][usize::from(matches!(v, Value::Null))];
        return Err(format!(
            "TypeError: Cannot read properties of {kind} (reading '{name}')"
        ));
    }
    Ok(v.as_object()
        .and_then(|o| o.get(name))
        .cloned()
        .unwrap_or_else(crate::js::undefined))
}

fn has_items(v: &Value) -> bool {
    if let Some(u) = crate::js::string_units(v) {
        return !u.is_empty();
    }
    match v {
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => o.get("length").is_some_and(truthy),
        _ => false,
    }
}

fn iterable(v: &Value, msg: &str) -> Result<Vec<Value>, String> {
    if let Some(units) = crate::js::string_units(v) {
        let items = char::decode_utf16(units).map(|c| {
            c.map_or_else(
                |e| crate::js::utf16_string(&[e.unpaired_surrogate()]),
                |c| Value::String(c.to_string()),
            )
        });
        return Ok(items.collect());
    }
    v.as_array()
        .cloned()
        .ok_or_else(|| format!("TypeError: {msg}"))
}

type Ids = IndexMap<String, Value>;
type Map = IndexMap<String, String>;

struct Walk(Ids, Map, Map, usize);

impl Walk {
    fn visit(&mut self, item: Value, parent: Option<&str>) -> Result<(), String> {
        let id = prop(&item, "id")?;
        let sub = prop(&item, "subitems")?;
        let ikey = key(&item, &mut self.3);
        self.0.insert(ikey.clone(), id.clone());
        self.2.extend(parent.map(|p| (ikey.clone(), p.to_string())));
        self.1.insert(key(&id, &mut self.3), ikey.clone());
        if has_items(&sub) {
            for child in iterable(&sub, "item.subitems is not iterable")? {
                self.visit(child, Some(&ikey))?;
            }
        }
        Ok(())
    }
}

/// Port of `tocParentIds` (`src/pure-toc.js:9`).
pub fn toc_parent_ids(toc: Value, id: Value) -> Result<Value, String> {
    let mut w = Walk(IndexMap::new(), IndexMap::new(), IndexMap::new(), 0);
    if !matches!(toc, Value::Null) && !crate::js::is_undefined(&toc) {
        for item in iterable(&toc, "(toc ?? []) is not iterable")? {
            w.visit(item, None)?;
        }
    }
    let mut out = Vec::new();
    let mut current = w.1.get(&key(&id, &mut w.3)).cloned();
    while let Some(k) = current {
        if !truthy_key(&k) {
            break;
        }
        out.push(w.0.get(&k).cloned().unwrap_or_else(crate::js::undefined));
        current = w.2.get(&k).cloned();
    }
    out.reverse();
    Ok(Value::Array(out))
}
