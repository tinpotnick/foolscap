//! Reading feeds, finding them from a page, and OPML.

use foolscap_core::{feed, opml};

const PODCAST: &[u8] = include_bytes!("feeds/podcast.xml");
const BLOG: &[u8] = include_bytes!("feeds/blog.xml");

#[test]
fn a_podcast_is_read_with_its_audio() {
    let p = feed::parse(PODCAST, "https://example.org/arabic/feed.xml").unwrap();
    assert_eq!(p.title, "Arabic in Ten Minutes");
    assert_eq!(p.site.as_deref(), Some("https://example.org/arabic"));
    assert_eq!(p.entries.len(), 3);
    let e = &p.entries[0];
    assert_eq!(e.id, "lesson-3");
    assert_eq!(e.title, "Lesson 3: At the market");
    assert_eq!(e.published, Some(1796803200));
    let a = e.audio.as_ref().unwrap();
    assert_eq!(a.address, "http://media.example.org/arabic/3.mp3?src=feed");
    assert_eq!(a.kind.as_deref(), Some("audio/mpeg"));
    assert_eq!(a.bytes, Some(4800000));
    assert_eq!(a.seconds, Some(605), "10:05 is 605 seconds");
    assert_eq!(p.entries[1].audio.as_ref().unwrap().seconds, Some(562), "a bare number is seconds");
    assert_eq!(p.entries[2].audio.as_ref().unwrap().seconds, None);
}

#[test]
fn a_blog_is_read_with_its_words() {
    let p = feed::parse(BLOG, "https://blog.example.net/atom.xml").unwrap();
    assert_eq!(p.title, "A Small Blog");
    assert_eq!(p.site.as_deref(), Some("https://blog.example.net/"));
    let e = &p.entries[0];
    assert!(e.audio.is_none());
    assert_eq!(e.link.as_deref(), Some("https://blog.example.net/keeping"), "made whole from the feed's address");
    assert!(e.content.as_deref().unwrap().contains("scrapbook"));
    assert_eq!(p.entries[1].summary.as_deref(), Some("Hello."));
}

#[test]
fn something_that_is_not_a_feed_is_refused_in_plain_words() {
    let e = feed::parse(b"<html><body>hello</body></html>", "https://example.org/").unwrap_err();
    assert!(e.0.starts_with("that is not a feed"), "{e}");
}

#[test]
fn a_page_names_its_feeds() {
    let html = r#"<html><head>
        <link rel="stylesheet" href="/site.css">
        <LINK REL="alternate" TYPE="application/rss+xml" title="Posts" HREF="/feed.xml?a=1&amp;b=2">
        <link href='https://other.example/atom' type='application/atom+xml' rel='alternate home'>
        <link rel="alternate" hreflang="fr" href="/fr/">
        <link rel=alternate type=application/feed+json href=feed.json>
        </head></html>"#;
    assert_eq!(
        feed::find_feeds(html, "https://example.org/blog/"),
        vec![
            "https://example.org/feed.xml?a=1&b=2",
            "https://other.example/atom",
            "https://example.org/blog/feed.json",
        ]
    );
    assert!(feed::find_feeds("<p>no head at all", "https://example.org/").is_empty());
}

#[test]
fn html_becomes_plain_words() {
    assert_eq!(
        feed::plain_text("<p>Buying &amp; selling.</p><p>Numbers   to <b>twenty</b>.</p>"),
        "Buying & selling.\n\nNumbers to twenty."
    );
}

#[test]
fn opml_is_read_whatever_wrote_it() {
    let text = r#"<?xml version="1.0"?>
      <opml version="1.0"><body>
        <outline text="feeds">
          <outline type="rss" text="In Our Time" xmlUrl="https://example.org/iot.rss" />
          <outline type="rss" title="Tom &amp; Jerry" text="ignored" xmlurl="https://example.org/tj" />
          <outline type="rss" text="Again" xmlUrl="https://example.org/iot.rss" />
        </outline>
      </body></opml>"#;
    assert_eq!(
        opml::read(text).unwrap(),
        vec![
            ("In Our Time".to_string(), "https://example.org/iot.rss".to_string()),
            ("Tom & Jerry".to_string(), "https://example.org/tj".to_string()),
        ]
    );
}

#[test]
fn a_feed_says_who_makes_it_and_names_its_cover() {
    let parsed = feed::parse(include_bytes!("feeds/podcast.xml"), "https://example.org/arabic/feed.xml").unwrap();
    assert_eq!(parsed.image.as_deref(), Some("https://example.org/arabic/cover.jpg"));
    assert_eq!(parsed.description.as_deref(), Some("Short lessons."));
}

#[test]
fn a_sites_icons_are_found_best_first() {
    let page = r#"<html><head>
        <link rel="icon" href="/favicon-32.png" sizes="32x32">
        <link rel="icon" type="image/svg+xml" href="/icon.svg">
        <LINK REL="apple-touch-icon" HREF="touch.png?v=2&amp;x=1">
        <link rel="shortcut icon" href=/favicon.ico>
        <link rel="stylesheet" href="/icon.css">
        <link rel="icon" href="javascript:alert(1)">
        </head><body>é <link rel="icon" href="//cdn.example.net/big.png" sizes="512x512"></body></html>"#;
    assert_eq!(
        feed::find_icons(page, "https://example.org/blog/"),
        [
            "https://cdn.example.net/big.png",
            "https://example.org/blog/touch.png?v=2&x=1",
            "https://example.org/favicon-32.png",
            "https://example.org/favicon.ico",
        ]
    );
    assert!(feed::find_icons("<p>No icons here.</p>", "https://example.org/").is_empty());
}

#[test]
fn a_cover_is_shrunk_and_what_is_not_a_picture_is_refused() {
    use foolscap_core::net::shrink;
    let mut big = Vec::new();
    image::RgbImage::from_pixel(1400, 700, image::Rgb([200, 60, 40]))
        .write_to(&mut std::io::Cursor::new(&mut big), image::ImageFormat::Jpeg)
        .unwrap();
    let small = image::load_from_memory(&shrink(&big).unwrap()).unwrap();
    assert_eq!((small.width(), small.height()), (256, 128), "shrunk to fit, keeping its shape");
    let mut tiny = Vec::new();
    image::RgbImage::from_pixel(16, 16, image::Rgb([0, 0, 0]))
        .write_to(&mut std::io::Cursor::new(&mut tiny), image::ImageFormat::Png)
        .unwrap();
    let kept = image::load_from_memory(&shrink(&tiny).unwrap()).unwrap();
    assert_eq!(kept.width(), 16, "a small one is not blown up");
    assert!(shrink(b"<html>Not found</html>").is_none());
    assert!(shrink(b"").is_none());
}

#[test]
fn the_usual_places_for_a_feed_are_tried_beside_the_page_and_at_the_top() {
    let places = feed::usual_places("https://example.org/uk?x=1");
    assert_eq!(places[0], "https://example.org/uk/feed/");
    assert!(places.contains(&"https://example.org/uk/rss.xml".to_string()));
    assert!(places.contains(&"https://example.org/feed/".to_string()));
    assert!(places.contains(&"https://example.org/atom.xml".to_string()));
    let top = feed::usual_places("https://example.org/");
    assert_eq!(top.len(), 7, "the top of a site is tried once, not twice");
    assert!(feed::usual_places("not an address").is_empty());
}

#[test]
fn the_article_is_picked_out_of_its_page() {
    use foolscap_core::article;
    let page = include_str!("feeds/story.html");
    let whole = article::whole(page, "https://longfield.example.org/2026/canal").expect("an article");
    assert!(whole.contains("The winter the canal froze"));
    assert!(whole.contains("the one the feed never carried"));
    assert!(whole.contains("https://longfield.example.org/pictures/ice.jpg"), "addresses are made whole: {whole}");
    for gone in ["Donate today", "Subscribe now", "Cookies", "track()"] {
        assert!(!whole.contains(gone), "{gone} came along: {whole}");
    }
    // A page with nothing to read is not mistaken for an article.
    assert!(article::whole("<html><body><p>Please sign in to continue.</p></body></html>", "https://x.example/").is_none());
    assert!(article::whole("", "https://x.example/").is_none());
}

/// A made-up MP3: a tag, a frame that only notes the length, then frames
/// of 128 kbit/s at 44.1 kHz, each numbered so they can be told apart.
fn made_up_mp3(frames: usize) -> Vec<u8> {
    let mut out = b"ID3\x04\x00\x00\x00\x00\x00\x0aabcdefghij".to_vec();
    let frame = |n: usize, mark: &[u8]| {
        let mut f = vec![0xff, 0xfb, 0x90, 0x00];
        f.extend_from_slice(mark);
        f.resize(417, 0);
        f[416] = n as u8;
        f
    };
    out.extend(frame(255, b"....................................Info"));
    for n in 0..frames {
        out.extend(frame(n, b""));
    }
    out
}

#[test]
fn a_stretch_is_cut_out_of_an_mp3_by_copying_whole_frames() {
    use foolscap_core::cut;
    let whole = made_up_mp3(200); // 200 frames of 1152 samples: about 5.2 seconds
    let each = 1152.0 / 44100.0;
    let clip = cut::mp3(&whole, 1.0, 2.0).expect("a clip");
    assert_eq!(clip.len() % 417, 0, "whole frames only");
    let frames: Vec<u8> = clip.chunks(417).map(|f| f[416]).collect();
    let first = (1.0 / each) as u8; // the frame that one second falls in
    assert_eq!(frames[0], first);
    assert_eq!(*frames.last().unwrap(), (2.0 / each) as u8);
    assert!(frames.windows(2).all(|w| w[1] == w[0] + 1), "in order, none missed");
    assert!(clip.starts_with(&[0xff, 0xfb]), "no tag, and not the frame that notes the length");
    // From the very start: still without that first frame.
    assert_eq!(cut::mp3(&whole, 0.0, 0.1).unwrap()[416], 0);
    // Past the end, or not an MP3 at all: nothing.
    assert!(cut::mp3(&whole, 60.0, 70.0).is_none());
    assert!(cut::mp3(b"RIFF....WAVEfmt not an mp3 at all, just some bytes", 0.0, 5.0).is_none());
    assert!(cut::mp3(&[], 0.0, 5.0).is_none());
}

#[test]
fn a_page_that_plays_an_episode_is_not_taken_for_its_sound() {
    // Found in use: a podcast that would not play. Its feed names, inside
    // each episode's sound, a web page that plays it, and that page's
    // address was kept as the sound's.
    let p = feed::parse(include_bytes!("feeds/player.xml"), "https://shows.example.org/second-thoughts/feed.xml").unwrap();
    assert_eq!(p.entries.len(), 2);
    let a = p.entries[0].audio.as_ref().unwrap();
    assert_eq!(a.address, "https://sound.example.org/second-thoughts/2/audio.mp3?from=feed");
    assert_eq!(a.kind.as_deref(), Some("audio/mpeg"));
    assert_eq!(a.seconds, Some(2785));
    assert_eq!(p.entries[0].link.as_deref(), Some("https://shows.example.org/second-thoughts/2-the-letter"));
    // With no enclosure beside it, and the player closed further on.
    assert_eq!(p.entries[1].audio.as_ref().unwrap().address, "https://sound.example.org/second-thoughts/1/audio.mp3");
}
