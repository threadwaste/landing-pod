use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
    pub tags: Vec<String>,
    /// Position in the notebook's `.pindex` (0 = first pinned). `None` if unpinned.
    pub pin_order: Option<usize>,
}

pub fn collect_from_dir(dir: &Path) -> io::Result<Vec<Bookmark>> {
    let mut entries: Vec<(String, Bookmark)> = Vec::new();
    walk(dir, &mut entries)?;

    let pindex_path = dir.join(".pindex");
    if pindex_path.is_file() {
        let content = fs::read_to_string(&pindex_path)?;
        apply_pindex(&mut entries, &content);
    }

    Ok(entries.into_iter().map(|(_, b)| b).collect())
}

fn apply_pindex(entries: &mut [(String, Bookmark)], pindex: &str) {
    let pin_map: HashMap<&str, usize> = pindex
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .enumerate()
        .map(|(i, line)| (line, i))
        .collect();
    for (filename, bm) in entries.iter_mut() {
        if let Some(&order) = pin_map.get(filename.as_str()) {
            bm.pin_order = Some(order);
        }
    }
}

fn walk(dir: &Path, out: &mut Vec<(String, Bookmark)>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.starts_with('.') {
                    continue;
                }
            }
            walk(&path, out)?;
        } else if file_type.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.ends_with(".bookmark.md") {
                    if let Some(bm) = parse_file(&path)? {
                        out.push((name.to_string(), bm));
                    }
                }
            }
        }
    }
    Ok(())
}

fn parse_file(path: &Path) -> io::Result<Option<Bookmark>> {
    let content = fs::read_to_string(path)?;
    Ok(parse_str(&content).map(|raw| {
        let title = raw.title.unwrap_or_else(|| {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("(untitled)")
                .to_string()
        });
        Bookmark {
            title,
            url: raw.url,
            tags: raw.tags,
            pin_order: None,
        }
    }))
}

struct Raw {
    title: Option<String>,
    url: String,
    tags: Vec<String>,
}

fn parse_str(content: &str) -> Option<Raw> {
    let mut title: Option<String> = None;
    let mut url: Option<String> = None;
    let mut tags: Vec<String> = Vec::new();
    let mut in_tags = false;

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed == "## Tags" || trimmed.starts_with("## Tags ") {
            in_tags = true;
            continue;
        }
        if in_tags && (trimmed.starts_with("## ") || trimmed.starts_with("# ")) {
            in_tags = false;
        }
        if in_tags {
            for tok in trimmed.split_whitespace() {
                if let Some(t) = tok.strip_prefix('#') {
                    let t: String = t
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                        .collect();
                    if !t.is_empty() && !tags.iter().any(|x| x == &t) {
                        tags.push(t);
                    }
                }
            }
        }

        if title.is_none() {
            if let Some(rest) = trimmed.strip_prefix("# ") {
                title = Some(rest.trim().to_string());
            }
        }
        if url.is_none() {
            if let Some(u) = extract_url(trimmed) {
                url = Some(u);
            }
        }
    }

    url.map(|url| Raw { title, url, tags })
}

fn extract_url(line: &str) -> Option<String> {
    let start = line.find('<')?;
    let after = &line[start + 1..];
    let end = after.find('>')?;
    let candidate = &after[..end];
    if candidate.starts_with("http://") || candidate.starts_with("https://") {
        Some(candidate.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_title_and_url() {
        let raw = parse_str("# My Site\n\n<https://example.com>\n").unwrap();
        assert_eq!(raw.title.as_deref(), Some("My Site"));
        assert_eq!(raw.url, "https://example.com");
        assert!(raw.tags.is_empty());
    }

    #[test]
    fn parses_tags_section() {
        let s = "# Site\n\n<https://example.com>\n\n## Tags\n\n#foo #bar-baz #qux_1\n";
        let raw = parse_str(s).unwrap();
        assert_eq!(raw.tags, vec!["foo", "bar-baz", "qux_1"]);
    }

    #[test]
    fn tags_section_ends_at_next_heading() {
        let s = "# Site\n\n<https://example.com>\n\n## Tags\n\n#foo\n\n## Notes\n\n#ignored\n";
        let raw = parse_str(s).unwrap();
        assert_eq!(raw.tags, vec!["foo"]);
    }

    #[test]
    fn extracts_first_url_only() {
        let s = "# Site\n\n<https://first.example>\n\n<https://second.example>\n";
        let raw = parse_str(s).unwrap();
        assert_eq!(raw.url, "https://first.example");
    }

    #[test]
    fn ignores_non_url_angle_brackets() {
        let s = "# Site\n\n<not-a-url>\n\n<https://real.example>\n";
        let raw = parse_str(s).unwrap();
        assert_eq!(raw.url, "https://real.example");
    }

    #[test]
    fn returns_none_without_url() {
        assert!(parse_str("# Title only\n").is_none());
    }

    #[test]
    fn dedupes_tags() {
        let s = "# X\n<https://x.example>\n## Tags\n#foo #foo #bar\n";
        let raw = parse_str(s).unwrap();
        assert_eq!(raw.tags, vec!["foo", "bar"]);
    }

    fn mk(title: &str) -> Bookmark {
        Bookmark {
            title: title.into(),
            url: "https://x.example".into(),
            tags: vec![],
            pin_order: None,
        }
    }

    #[test]
    fn pindex_sets_pin_order_in_listed_position() {
        let mut entries = vec![
            ("a.bookmark.md".to_string(), mk("A")),
            ("b.bookmark.md".to_string(), mk("B")),
            ("c.bookmark.md".to_string(), mk("C")),
        ];
        apply_pindex(&mut entries, "c.bookmark.md\na.bookmark.md\n");
        assert_eq!(entries[0].1.pin_order, Some(1));
        assert_eq!(entries[1].1.pin_order, None);
        assert_eq!(entries[2].1.pin_order, Some(0));
    }

    #[test]
    fn pindex_ignores_blank_lines_and_unknown_files() {
        let mut entries = vec![("a.bookmark.md".to_string(), mk("A"))];
        // blanks are skipped before enumerate, so a.bookmark.md gets slot 1
        apply_pindex(&mut entries, "\nmissing.bookmark.md\n\na.bookmark.md\n");
        assert_eq!(entries[0].1.pin_order, Some(1));
    }
}
