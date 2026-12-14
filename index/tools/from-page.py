#!/usr/bin/env python3
"""Make a draft list from a page that names many shows.

    python3 tools/from-page.py https://www.prx.org/shows --title "PRX" -o drafts/prx.opml

For a list keeper to run by hand. It reads the page, follows each link
that might be a show to the show's own site, finds the podcast feed
there, asks the feed what it calls itself, and writes a draft list. It
also writes a report beside the draft saying what it left out and why.

A draft is not a list yet: read it, take out what does not belong, and
only then propose it (see the README). Better still, send it to whoever
keeps the page and ask them to publish it themselves.

It asks each site only a few things, one site at a time, says who it is,
and does not go where a site's robots file says not to.

    --links REGEX   only follow links whose address matches (for a site
                    whose shows are pages of its own, e.g. '/podcasts/.')
    --any           keep feeds with no sound in them too (blogs)
    --limit N       stop after N shows (to try it)
    --keeper NAME   who keeps the list, if it has a keeper
"""
import argparse
import html
import json
import re
import sys
import time
import urllib.error
import urllib.request
import urllib.robotparser
import xml.etree.ElementTree as ET
from concurrent.futures import ThreadPoolExecutor
from html.parser import HTMLParser
from pathlib import Path
from threading import Lock
from urllib.parse import urljoin, urlparse

AGENT = "open-index-tools (a list keeper making a draft list by hand)"
# Places a page links to that are never a show's own site.
NOT_SHOWS = re.compile(
    r"(^|\.)(facebook|twitter|x|instagram|youtube|youtu|tiktok|linkedin|threads|bsky|mastodon|spotify|google|"
    r"amazon|audible|stitcher|pandora|iheart|tunein|patreon|paypal|squarespace|squarespace-cdn|wordpress|"
    r"gravatar|w3|schema|cloudflare|gstatic|googleapis|apple|mailchi|mailchimp|list-manage|eventbrite|donorbox)\.",
)
FEED_LOOK = re.compile(r"(\.rss|\.xml|/feed/?|/rss/?|[?&]format=rss|^https?://feeds?\.)", re.I)
APPLE_ID = re.compile(r"podcasts\.apple\.com/.*?/id(\d+)")
NS = {"itunes": "http://www.itunes.com/dtds/podcast-1.0.dtd", "atom": "http://www.w3.org/2005/Atom"}


class Links(HTMLParser):
    """The links in a page, and the feeds it says are its own."""

    def __init__(self, base):
        super().__init__(convert_charrefs=True)
        self.base, self.links, self.feeds, self.text, self.open = base, [], [], [], None

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        href = (a.get("href") or "").strip()
        if not href or href.startswith(("#", "mailto:", "tel:", "javascript:")):
            return
        address = urljoin(self.base, href)
        if tag == "link" and "alternate" in (a.get("rel") or "") and re.search("rss|atom", a.get("type") or ""):
            self.feeds.append(address)
        elif tag == "a":
            self.open = [address, ""]
            self.links.append(self.open)

    def handle_data(self, data):
        if self.open:
            self.open[1] += data

    def handle_endtag(self, tag):
        if tag == "a":
            self.open = None


robots, robots_lock, last, last_lock = {}, Lock(), {}, Lock()


def allowed(address):
    host = urlparse(address).scheme + "://" + urlparse(address).netloc
    with robots_lock:
        if host not in robots:
            parser = urllib.robotparser.RobotFileParser()
            try:
                with urllib.request.urlopen(urllib.request.Request(host + "/robots.txt", headers={"User-Agent": AGENT}), timeout=15) as r:
                    parser.parse(r.read(200_000).decode("utf-8", "replace").splitlines())
            except Exception:
                parser.parse([])  # no robots file: nothing is forbidden
            robots[host] = parser
        return robots[host].can_fetch(AGENT, address)


def get(address, most=600_000):
    """What is at an address, as text. Raises with a plain reason."""
    if urlparse(address).scheme not in ("http", "https"):
        raise ValueError("not a web address")
    if not allowed(address):
        raise PermissionError("its robots file says not to")
    host = urlparse(address).netloc
    with last_lock:  # one site is asked no more than once a second
        wait = last.get(host, 0) + 1 - time.time()
        last[host] = max(time.time(), last.get(host, 0) + 1)
    if wait > 0:
        time.sleep(wait)
    request = urllib.request.Request(address, headers={"User-Agent": AGENT, "Accept": "*/*"})
    for turn in range(3):
        try:
            with urllib.request.urlopen(request, timeout=30) as reply:
                return reply.read(most).decode("utf-8", "replace"), reply.geturl()
        except urllib.error.HTTPError as e:
            # Refused or gone is an answer. Busy is worth another try.
            if e.code not in (429, 500, 502, 503, 504) or turn == 2:
                raise
        except (urllib.error.URLError, TimeoutError, ConnectionError):
            # Often only this machine failing to look a name up while busy.
            if turn == 2:
                raise
        time.sleep(4 * (turn + 1))


def sentence(words):
    words = re.sub(r"<[^>]+>", " ", html.unescape(words or ""))
    words = " ".join(words.split())
    first = re.split(r"(?<=[.!?])\s", words, maxsplit=1)[0]
    return first if len(first) <= 200 else first[:199].rstrip() + "…"


def read_feed(address):
    """A feed's own account of itself, or None if it is not a feed."""
    text, final = get(address, 3_000_000)
    start = text[:3000].lower()
    if "<rss" not in start and "<feed" not in start and "<rdf" not in start:
        return None
    sound = bool(re.search(r"<enclosure[^>]+(audio|\.mp3|\.m4a)", text, re.I))
    head = text.split("<item", 1)[0].split("<entry", 1)[0]
    pick = lambda pattern: (re.search(pattern, head, re.S | re.I) or [None, None])[1]
    clean = lambda v: html.unescape(re.sub(r"^\s*<!\[CDATA\[|\]\]>\s*$", "", v or "").strip())
    title = clean(pick(r"<title[^>]*>(.*?)</title>"))
    if not title:
        return None
    site = clean(pick(r"<link>(.*?)</link>")) or clean(pick(r'<link[^>]+rel="alternate"[^>]+href="([^"]+)'))
    picture = clean(pick(r'<itunes:image[^>]*href=["\']([^"\']+)')) or clean(pick(r"<image>.*?<url>(.*?)</url>"))
    about = sentence(clean(pick(r"<description[^>]*>(.*?)</description>")) or clean(pick(r"<subtitle[^>]*>(.*?)</subtitle>")))
    return {"title": title, "feed": final, "site": site, "picture": picture, "about": about, "sound": sound}


def apple_feed(number):
    text, _ = get(f"https://itunes.apple.com/lookup?id={number}")
    results = json.loads(text).get("results") or []
    return results[0].get("feedUrl") if results else None


def find(link, name, any_feed):
    """The show behind one link: (what it is, None) or (None, why not)."""
    try:
        apple = APPLE_ID.search(link)
        if apple:
            candidates = [apple_feed(apple.group(1))]
        elif FEED_LOOK.search(link):
            candidates = [link]
        else:
            text, final = get(link)
            page = Links(final)
            page.feed(text)
            inside = [a for a, _ in page.links if FEED_LOOK.search(a) and not NOT_SHOWS.search(urlparse(a).netloc + ".")]
            apples = [APPLE_ID.search(a) for a, _ in page.links]
            candidates = list(dict.fromkeys(page.feeds + inside))[:6]
            if not candidates:
                first = next((m for m in apples if m), None)
                candidates = [apple_feed(first.group(1))] if first else []
        quiet = None
        for candidate in filter(None, candidates):
            try:
                found = read_feed(candidate)
            except Exception:
                continue
            if found and (found["sound"] or any_feed):
                return found, None
            quiet = quiet or found
        if quiet:
            return None, f"its feed has no sound in it ({quiet['feed']}); use --any to keep such feeds"
        return None, "no feed was found there"
    except PermissionError as e:
        return None, str(e)
    except Exception as e:
        return None, f"could not be read ({type(e).__name__}: {e})"[:160]


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("page")
    ask.add_argument("-o", "--out", required=True)
    ask.add_argument("--title", required=True)
    ask.add_argument("--keeper", default="")
    ask.add_argument("--links", default="")
    ask.add_argument("--any", action="store_true")
    ask.add_argument("--limit", type=int, default=0)
    args = ask.parse_args()

    text, final = get(args.page, 5_000_000)
    page = Links(final)
    page.feed(text)
    home = urlparse(final).netloc.removeprefix("www.")
    wanted, seen = [], set()
    for address, name in page.links:
        address = address.split("#")[0]
        host = urlparse(address).netloc.removeprefix("www.")
        if args.links:
            keep = re.search(args.links, address)
        else:  # by default a show is a link to somewhere else that is not a shop or a social site
            keep = host and host != home and not host.endswith("." + home) and (APPLE_ID.search(address) or not NOT_SHOWS.search(host + "."))
        key = address.rstrip("/").split("?")[0] if not APPLE_ID.search(address) else address
        if keep and key not in seen and urlparse(address).scheme in ("http", "https"):
            seen.add(key)
            wanted.append((address, " ".join(name.split())))
    if args.limit:
        wanted = wanted[: args.limit]
    print(f"{len(wanted)} links to look behind, from {final}", file=sys.stderr)

    with ThreadPoolExecutor(4) as pool:
        results = list(pool.map(lambda w: find(w[0], w[1], args.any), wanted))

    shows, left, by_feed = [], [], {}
    for (address, name), (found, why) in zip(wanted, results):
        if not found:
            left.append(f"{name or '(no words)'}  {address}\n    {why}")
        elif found["feed"] in by_feed:
            left.append(f"{name or '(no words)'}  {address}\n    the same feed as {by_feed[found['feed']]}")
        else:
            by_feed[found["feed"]] = found["title"]
            found["from"] = address
            shows.append(found)
    shows.sort(key=lambda s: re.sub(r"^(the|a|an)\s+", "", s["title"].lower()))

    opml = ET.Element("opml", version="2.0")
    head = ET.SubElement(opml, "head")
    ET.SubElement(head, "title").text = args.title
    if args.keeper:
        ET.SubElement(head, "ownerName").text = args.keeper
    body = ET.SubElement(opml, "body")
    for s in shows:
        o = ET.SubElement(body, "outline", type="rss", text=s["title"], xmlUrl=s["feed"])
        for name, value in (("htmlUrl", s["site"]), ("imageUrl", s["picture"]), ("description", s["about"])):
            if value and (name == "description" or urlparse(value).scheme in ("http", "https")):
                o.set(name, value)
    ET.indent(opml, "  ")
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text('<?xml version="1.0" encoding="UTF-8"?>\n' + ET.tostring(opml, encoding="unicode") + "\n")
    report = out.with_suffix(".txt")
    report.write_text(
        f"A draft of \"{args.title}\", made from {final} on {time.strftime('%Y-%m-%d')}.\n"
        f"It is a draft: read it before it goes anywhere.\n\n"
        f"Kept: {len(shows)}\n" + "".join(f"  {s['title']}\n    {s['feed']}\n    found behind {s['from']}\n" for s in shows)
        + f"\nLeft out: {len(left)}\n" + "".join(f"  {line}\n" for line in left)
    )
    print(f"{len(shows)} kept in {out}; {len(left)} left out, each with its reason in {report}", file=sys.stderr)


if __name__ == "__main__":
    main()
