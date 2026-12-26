//! Preview-first coordinated relocation of a physical key and its native dependencies.
//! Does not try to split a shared runtime-owned combat family.
use super::{binding_context, doc::Doc, keys::{canon_key, key_eq}, model::Model};

pub struct MovePlan {
    pub document: Doc,
    pub changes: Vec<String>,
    pub native_changed: bool,
}

fn reserved(key: &str) -> bool {
    matches!(key, "Esc" | "Backspace" | "Home" | "End" | "NumDecimal" | "NumMul" |
        "Mouse1" | "Mouse2" | "WheelUp" | "WheelDown") ||
        key.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok())
}

fn alias_name(word: &str) -> Option<&str> {
    let i = word.to_ascii_lowercase().rfind("key:")?;
    (i == 0 || word.as_bytes()[i - 1] == b':').then_some(&word[i + 4..])
}

fn is_option(name: &str) -> bool {
    matches!(name.to_ascii_lowercase().as_str(),
        "overlay_key" | "aim_key" | "pressure_key" | "diagnostic_dump_key" | "diagnostic_record_key")
}

/// Move all source-key rows in all contexts to an unused destination, along with
/// references to its native slot. Never change the physical keys of callers of
/// that slot. All edits are applied to a clone so failure leaves the input intact.
pub fn plan(doc: &Doc, from: &str, to: &str) -> Result<MovePlan, String> {
    let from = canon_key(from).ok_or("Invalid source key")?;
    let to = canon_key(to).ok_or("Choose a valid destination")?;
    if from == to { return Err("Choose a different key.".into()); }
    if reserved(&from) || reserved(&to) {
        return Err("Reserved overlay, diagnostic, trigger or internal key: coordinated move unavailable.".into());
    }
    let model = Model::build(doc);
    if model.sections.iter().any(|s| binding_context::scope(&s.name).is_some() &&
        s.binds.iter().any(|b| key_eq(&b.key, &from))) {
        return Err("This key has runtime-owned conditional routes. Review related functions; a coordinated move is not yet verified for this key.".into());
    }
    let native_changed = model.native.iter().any(|b| key_eq(&b.key, &from));
    // A destination must not be used as a physical source, an internal alias,
    // or an option, even in another context.
    let mut edits: Vec<(usize, Option<String>, Option<String>, String)> = Vec::new();
    for section in doc.sections() {
        let name = section.name.to_ascii_lowercase();
        let settings = matches!(name.as_str(), "options" | "mouse" | "groups");
        for idx in section.start..section.end {
            let Some(bind) = doc.bind_at(idx) else { continue };
            let option = name == "options" && is_option(&bind.key);
            let from_key = !settings && key_eq(&bind.key, &from);
            if (!settings && key_eq(&bind.key, &to)) ||
                (option && key_eq(&bind.value, &to)) ||
                bind.words.iter().any(|w| alias_name(w).is_some_and(|k| key_eq(k, &to))) {
                return Err(format!("{to} already has a mapping or alias in [{}]. Choose a free key.", section.name));
            }
            let option_move = option && key_eq(&bind.value, &from);
            if option_move && !bind.key.eq_ignore_ascii_case("pressure_key") {
                return Err(format!("{} is a protected runtime option.", bind.key));
            }
            let mut value = option_move.then(|| to.clone());
            if native_changed && name != "native" && !option &&
                bind.words.iter().any(|w| alias_name(w).is_some_and(|k| key_eq(k, &from))) {
                let words: Vec<_> = bind.words.iter().map(|w| {
                    match alias_name(w) {
                        Some(k) if key_eq(k, &from) => format!("{}{to}", &w[..w.len()-k.len()]),
                        _ => w.clone(),
                    }
                }).collect();
                value = Some(words.join(" "));
            }
            if from_key || value.is_some() {
                let key = from_key.then(|| to.clone());
                let before = format!("{} = {}", bind.key, bind.value);
                let after = format!("{} = {}", key.as_deref().unwrap_or(&bind.key), value.as_deref().unwrap_or(&bind.value));
                edits.push((idx, key, value, format!("[{}] {before} → {after}", section.name)));
            }
        }
    }
    if edits.is_empty() { return Err("No movable mappings found on this key.".into()); }
    let mut document = doc.clone();
    let mut changes = Vec::new();
    for (idx, key, value, description) in edits {
        document.edit_bind(idx, key.as_deref(), value.as_deref())?;
        changes.push(description);
    }
    Ok(MovePlan { document, changes, native_changed })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn r54_bundle_native_pair_alias_and_guard_preserve_comments() {
        let d = Doc::parse("[native]\nT = ACTION_A ACTION_B # companion\n[foot]\nT = key:T\n[menu : -]\nT =\nQ = tap(0-100):key:T # caller\n[groups]\nOTHER = key:T\n");
        let p = plan(&d, "T", "U").unwrap();
        assert!(p.native_changed);
        assert_eq!(p.changes.len(), 5);
        assert_eq!(p.document.text(), "[native]\nU = ACTION_A ACTION_B # companion\n[foot]\nU = key:U\n[menu : -]\nU =\nQ = tap(0-100):key:U # caller\n[groups]\nOTHER = key:U\n");
        assert!(d.text().contains("T = ACTION_A"));
    }
    #[test]
    fn r54_bundle_rejects_conflicts_and_protected_routes() {
        for text in ["[native]\nT = ACTION_A\n[menu]\nU =\n",
            "[native]\nT = ACTION_A\n[foot]\nQ = key:U\n",
            "[native]\nT = ACTION_A\n[throw_release : -]\nT =\n",
            "[options]\ngear = T\naim_key = T\n[native]\nT = ACTION_A\n"] {
            let doc = Doc::parse(text);
            assert!(plan(&doc, "T", "U").is_err());
            assert_eq!(doc.text(), text);
        }
        assert!(plan(&Doc::parse("[native]\nT = ACTION_A\n"), "T", "F4").is_err());
    }
    #[test]
    fn r54_bundle_approved_default_drop_item() {
        let doc = Doc::parse(include_str!("../../../config/truekeys-swingers-rc13.ini"));
        let p = plan(&doc, "T", "U").unwrap();
        assert!(p.document.text().contains("U = ID_2AB"));
        assert!(!p.document.text().contains("T = ID_2AB"));
        assert!(plan(&doc, "N", "U").is_err());
    }
}
