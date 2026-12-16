//! The changelog built into the app (every version stays readable offline: GitHub keeps only the
//! newest release) and the highlights of a release found by the update check, as Gimbo Wall
//! shows them.

pub struct Entry {
    pub version: String,
    pub points: Vec<String>,
    pub fixes: Vec<String>,
}

/// The versions of CHANGELOG.md (German) or CHANGELOG.en.md, newest first.
pub fn load(german: bool) -> Vec<Entry> {
    parse(if german { include_str!("../CHANGELOG.md") } else { include_str!("../CHANGELOG.en.md") })
}

/// "## <version>" starts an entry; its "- " lines are the main points, the rows
/// "| <picture>… | text |" of the fixes table the fixes.
pub fn parse(markdown: &str) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    for line in markdown.lines().map(str::trim) {
        if let Some(v) = line.strip_prefix("## ") {
            entries.push(Entry { version: v.trim().to_string(), points: Vec::new(), fixes: Vec::new() });
        } else if let Some(e) = entries.last_mut() {
            let (points, fixes) = item(line);
            e.points.extend(points);
            e.fixes.extend(fixes);
        }
    }
    entries
}

/// The main points and the number of fixes in the release notes of a new version, from their
/// part in this language ("### … Deutsch" / "### … English") when there is one.
pub fn highlights(notes: &str, german: bool) -> (Vec<String>, usize) {
    let (want, other) = if german { ("Deutsch", "English") } else { ("English", "Deutsch") };
    let mut part = String::new();
    let mut inside = !notes.lines().any(|l| l.starts_with('#') && (l.contains(want) || l.contains(other)));
    for line in notes.lines() {
        if line.starts_with('#') {
            if line.contains(want) {
                inside = true;
                continue;
            }
            if line.contains(other) {
                inside = false;
            }
        }
        if inside {
            part.push_str(line);
            part.push('\n');
        }
    }
    let (mut points, mut fixes) = (Vec::new(), 0);
    // the hidden block of the notes (the short lines another app reads, the signature) is no point
    let mut hidden = false;
    for line in part.lines() {
        if line.trim_start().starts_with("<!--") {
            hidden = !line.contains("-->");
            continue;
        }
        if hidden {
            hidden = !line.contains("-->");
            continue;
        }
        let (p, f) = item(line);
        points.extend(p);
        fixes += usize::from(f.is_some());
    }
    points.truncate(4);
    (points, fixes)
}

/// A main point ("- " in the changelog, "* " in release notes, not indented) or a fix row.
fn item(line: &str) -> (Option<String>, Option<String>) {
    if let Some(p) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        let p = clean(p);
        return ((!p.is_empty()).then_some(p), None);
    }
    if line.starts_with("| <picture>") {
        if let Some(text) = line.trim_end().strip_suffix('|').and_then(|l| l.rsplit_once("</picture> |")).map(|(_, t)| clean(t)) {
            return (None, (!text.is_empty()).then_some(text));
        }
    }
    (None, None)
}

/// Markdown off: links to their text, no bold or code marks.
fn clean(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after.find("](").and_then(|j| after[j..].find(')').map(|k| (j, j + k))) {
            Some((j, end)) => {
                out.push_str(&after[..j]);
                rest = &after[end + 1..];
            }
            None => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out.replace("**", "").replace("__", "").replace('`', "").trim().trim_end_matches(':').trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_versions_points_and_fixes() {
        let md = "# Changes\n\n- not a version\n\n## 3.5.1\n\n- **Signed updates**: only with the [key](x.md)\n\n## 3.5.0\n\n- `Keyboard` in windows\n\n| Area | What |\n|---|---|\n| <picture><img src=\"a\" alt=\"Net\"></picture> | The **IP** shows |\n";
        let e = parse(md);
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].version, "3.5.1");
        assert_eq!(e[0].points, ["Signed updates: only with the key"]);
        assert!(e[0].fixes.is_empty());
        assert_eq!(e[1].points, ["Keyboard in windows"]);
        assert_eq!(e[1].fixes, ["The IP shows"]);
    }

    #[test]
    fn the_built_in_changelogs_match() {
        let (de, en) = (load(true), load(false));
        assert!(de.len() > 30 && de.len() == en.len());
        for (a, b) in de.iter().zip(&en) {
            assert_eq!(a.version, b.version);
            assert_eq!(a.fixes.len(), b.fixes.len(), "{}", a.version);
        }
        assert_eq!(de[0].version, crate::util::VERSION);
    }

    #[test]
    fn highlights_take_the_own_language() {
        let notes = "### <img alt='DE'> Deutsch\n\n* **Neu**: A\n\n| <picture>x</picture> | Fix |\n| <picture>x</picture> | Fix 2 |\n\n### <img alt='GB'> English\n\n* **New**: A\n\n| <picture>x</picture> | Fix |\n| <picture>x</picture> | Fix 2 |\n\n<!--\n- Neu · New\n-->\n";
        assert_eq!(highlights(notes, true), (vec!["Neu: A".to_string()], 2));
        assert_eq!(highlights(notes, false), (vec!["New: A".to_string()], 2));
        // notes without language parts: all of them
        assert_eq!(highlights("* One\n* Two\n", true).0, ["One", "Two"]);
    }
}
