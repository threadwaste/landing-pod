use std::env;
use std::path::PathBuf;
use std::process;

use tiny_http::{Header, Response, Server};

use landing_pod::nb::{self, Bookmark};

mod render;

fn resolve_nb_root() -> Option<PathBuf> {
    if let Ok(d) = env::var("NB_DIR") {
        return Some(PathBuf::from(d));
    }
    env::var_os("HOME").map(|h| PathBuf::from(h).join(".nb"))
}

fn selected_tag(request_url: &str) -> Option<String> {
    let qs = request_url.split_once('?').map(|(_, q)| q)?;
    form_urlencoded::parse(qs.as_bytes())
        .find(|(k, _)| k == "tag")
        .map(|(_, v)| v.into_owned())
        .filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_query_string_returns_none() {
        assert_eq!(selected_tag("/"), None);
    }

    #[test]
    fn empty_tag_value_returns_none() {
        assert_eq!(selected_tag("/?tag="), None);
    }

    #[test]
    fn unrelated_param_returns_none() {
        assert_eq!(selected_tag("/?other=foo"), None);
    }

    #[test]
    fn ascii_tag_decodes() {
        assert_eq!(selected_tag("/?tag=foo"), Some("foo".to_string()));
    }

    #[test]
    fn percent_encoded_utf8_decodes() {
        assert_eq!(selected_tag("/?tag=caf%C3%A9"), Some("café".to_string()));
    }

    #[test]
    fn tag_among_other_params() {
        assert_eq!(
            selected_tag("/?page=2&tag=foo&sort=asc"),
            Some("foo".to_string())
        );
    }
}

fn load_bookmarks(dir: &std::path::Path) -> Vec<Bookmark> {
    let mut bookmarks = nb::collect_from_dir(dir).unwrap_or_else(|e| {
        eprintln!("error reading bookmarks: {}", e);
        Vec::new()
    });
    bookmarks.sort_by(|a, b| match (a.pin_order, b.pin_order) {
        (Some(x), Some(y)) => x.cmp(&y),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
    });
    bookmarks
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: landing-pod <notebook> [port]");
        process::exit(2);
    }
    let notebook = args[1].clone();
    let port: u16 = args
        .get(2)
        .map(|s| s.parse().unwrap_or(3000))
        .unwrap_or(3000);

    let root = match resolve_nb_root() {
        Some(r) => r,
        None => {
            eprintln!("could not resolve nb root (set $NB_DIR or $HOME)");
            process::exit(1);
        }
    };
    let dir = root.join(&notebook);
    if !dir.is_dir() {
        eprintln!("notebook directory not found: {}", dir.display());
        process::exit(1);
    }

    let bind_address = env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1".to_string());
    let addr = format!("{}:{}", bind_address, port);
    let server = Server::http(&addr).expect("failed to bind");
    eprintln!("serving {} on http://{}", dir.display(), addr);

    for request in server.incoming_requests() {
        let active_tag = selected_tag(request.url());
        let bookmarks = load_bookmarks(&dir);
        let body = render::page(&notebook, &bookmarks, active_tag.as_deref()).into_string();
        let response = Response::from_string(body).with_header(
            Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap(),
        );
        let _ = request.respond(response);
    }
}
