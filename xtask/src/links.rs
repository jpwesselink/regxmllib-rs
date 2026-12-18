//! Checks of the links between the pages of the docs site. `rspress build`
//! fails on a link to a page that does not exist; these tests also check
//! the `#anchor` of each link against the headings of the page it points to.

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::path::{Path, PathBuf};

    fn content_dir() -> PathBuf {
        crate::root().join("docs/content")
    }

    /// The pages, by route (`/how-to/events`), with their source.
    fn pages() -> BTreeMap<String, String> {
        fn walk(dir: &Path, base: &Path, out: &mut BTreeMap<String, String>) {
            for entry in fs::read_dir(dir).expect("read dir") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    if path
                        .file_name()
                        .is_some_and(|n| n != "components" && n != "public")
                    {
                        walk(&path, base, out);
                    }
                    continue;
                }
                let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
                    continue;
                };
                if ext != "md" && ext != "mdx" {
                    continue;
                }
                let rel = path.strip_prefix(base).unwrap().with_extension("");
                let mut route = format!("/{}", rel.to_string_lossy().replace('\\', "/"));
                if let Some(dir) = route.strip_suffix("/index") {
                    route = format!("{dir}/");
                }
                out.insert(route, fs::read_to_string(&path).expect("read page"));
            }
        }
        let mut out = BTreeMap::new();
        let dir = content_dir();
        walk(&dir, &dir, &mut out);
        out
    }

    /// The anchor rspress gives a heading: lower case, spaces as `-`,
    /// punctuation other than `-` and `_` left out.
    fn slug(heading: &str) -> String {
        heading
            .trim()
            .to_lowercase()
            .chars()
            .filter_map(|c| match c {
                ' ' => Some('-'),
                c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
                _ => None,
            })
            .collect()
    }

    fn anchors(src: &str) -> BTreeSet<String> {
        let mut in_code = false;
        let mut out = BTreeSet::new();
        for line in src.lines() {
            if line.trim_start().starts_with("```") {
                in_code = !in_code;
                continue;
            }
            if in_code {
                continue;
            }
            let hashes = line.chars().take_while(|c| *c == '#').count();
            if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
                out.insert(slug(&line[hashes..].replace('`', "")));
            }
        }
        out
    }

    /// Links to pages of the site: `](/path#anchor)`.
    fn links(src: &str) -> Vec<String> {
        src.match_indices("](/")
            .filter_map(|(i, _)| {
                let rest = &src[i + 2..];
                rest.find(')').map(|end| rest[..end].to_owned())
            })
            .collect()
    }

    #[test]
    fn slugs_like_rspress() {
        assert_eq!(
            slug("Errors that are not events"),
            "errors-that-are-not-events"
        );
        assert_eq!(slug("XML Schemas"), "xml-schemas");
        assert_eq!(slug("1. Install the command"), "1-install-the-command");
    }

    #[test]
    fn every_link_has_its_page_and_anchor() {
        let pages = pages();
        assert!(
            pages.contains_key("/how-to/events"),
            "routes: {:?}",
            pages.keys()
        );
        let mut dead = Vec::new();
        for (route, src) in &pages {
            for link in links(src) {
                let (path, anchor) = match link.split_once('#') {
                    Some((p, a)) => (p, Some(a)),
                    None => (link.as_str(), None),
                };
                let Some(target) = pages.get(path) else {
                    dead.push(format!("{route}: {link} (no page)"));
                    continue;
                };
                if let Some(a) = anchor {
                    if !anchors(target).contains(a) {
                        dead.push(format!("{route}: {link} (no heading)"));
                    }
                }
            }
        }
        assert!(dead.is_empty(), "dead links:\n{}", dead.join("\n"));
    }
}
