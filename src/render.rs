use maud::{DOCTYPE, Markup, PreEscaped, html};

use landing_pod::nb::Bookmark;

const STYLE_CSS: &str = include_str!("../assets/style.css");

fn unique_sorted_tags(bookmarks: &[Bookmark]) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    for bm in bookmarks {
        for t in &bm.tags {
            if !tags.iter().any(|x| x == t) {
                tags.push(t.clone());
            }
        }
    }
    tags.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    tags
}

fn host(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let h = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    h.trim_start_matches("www.").to_string()
}

fn format_tag_list(tags: &[String]) -> String {
    if tags.is_empty() {
        "—".to_string()
    } else {
        tags.join(", ")
    }
}

fn tag_link(tag: &str) -> String {
    let qs = form_urlencoded::Serializer::new(String::new())
        .append_pair("tag", tag)
        .finish();
    format!("/?{}", qs)
}

pub fn page(notebook: &str, bookmarks: &[Bookmark], active_tag: Option<&str>) -> Markup {
    let all_tags = unique_sorted_tags(bookmarks);
    let visible: Vec<&Bookmark> = match active_tag {
        Some(t) => bookmarks
            .iter()
            .filter(|bm| bm.tags.iter().any(|tag| tag == t))
            .collect(),
        None => bookmarks.iter().collect(),
    };
    let view_label = active_tag
        .map(|t| format!("#{}", t.to_uppercase()))
        .unwrap_or_else(|| "ALL".to_string());

    html! {
        (DOCTYPE)
        html {
            head {
                meta charset="utf-8";
                title { "NB:" (notebook) " · landing-pod" }
                style { (PreEscaped(STYLE_CSS)) }
            }
            body {
                header.dochead {
                    span.doctitle { "LANDING-POD · NOTEBOOK BOOKMARK INDEX" }
                    span.docno { "DOC-0001 · REV 001" }
                }

                div.metabar {
                    span { "NB " b { (notebook) } }
                    span { "VIEW " b { (view_label) } }
                    span { "N=" b { (format!("{:03}", visible.len())) } }
                    span { "TOTAL " b { (format!("{:03}", bookmarks.len())) } }
                    span { "TAGS " b { (format!("{:03}", all_tags.len())) } }
                }

                h2.section {
                    span { "§1.0  TAG SELECTOR" }
                    span.fig { "FIG. 01" }
                }
                nav.tagbar {
                    a class=[active_tag.is_none().then_some("active")] href="/" { "ALL" }
                    @for tag in &all_tags {
                        @let is_active = active_tag == Some(tag.as_str());
                        a class=[is_active.then_some("active")]
                            href=(tag_link(tag)) {
                            "#" (tag.to_uppercase())
                        }
                    }
                }

                h2.section {
                    span { "§2.0  BOOKMARK INDEX" }
                    span.fig { "FIG. 02" }
                }

                @if visible.is_empty() {
                    div.empty { "— NO ENTRIES MATCH SELECTION —" }
                } @else {
                    table.index {
                        thead {
                            tr {
                                th { "№" }
                                th { "TITLE" }
                                th { "HOST" }
                                th { "TAGS" }
                            }
                        }
                        tbody {
                            @for (i, bm) in visible.iter().enumerate() {
                                tr {
                                    td.num {
                                        (format!("{:02}", i + 1))
                                        @if bm.pin_order.is_some() {
                                            span.pin { "*" }
                                        }
                                    }
                                    td.title { a href=(&bm.url) { (&bm.title) } }
                                    td.host { (host(&bm.url)) }
                                    td.tags { (format_tag_list(&bm.tags)) }
                                }
                            }
                        }
                    }
                    @if visible.iter().any(|b| b.pin_order.is_some()) {
                        p.tablenote {
                            span.pin { "*" }
                            " PINNED"
                        }
                    }
                }

                footer.docfoot {
                    span { "— END OF DOCUMENT —" }
                    span { "SHEET 1 OF 1" }
                }
            }
        }
    }
}
