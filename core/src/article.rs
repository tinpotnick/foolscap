//! Picking the article out of a web page, for feeds that carry only the
//! opening of each piece. No network here.

use dom_smoothie::{Config, Readability};

/// Fewer characters than this is not an article: a paywall's notice, a
/// page that is drawn by scripts, a "page not found".
const LEAST: usize = 500;

/// The article in a page, as HTML, with the site's menus, adverts and
/// footers left behind. `None` if no article could be picked out. What
/// comes back is no safer than the page it came from: it is made safe
/// where it is shown, like anything from a feed.
pub fn whole(page: &str, address: &str) -> Option<String> {
    let config = Config { max_elements_to_parse: 30_000, ..Default::default() };
    let mut reader = Readability::new(page, Some(address), Some(config)).ok()?;
    let article = reader.parse().ok()?;
    (article.length >= LEAST).then(|| article.content.to_string())
}
