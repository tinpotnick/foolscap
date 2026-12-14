#!/usr/bin/env python3
"""Check the lists in this folder before proposing a change.

    python3 check.py          read every file and say what is wrong
    python3 check.py --fetch  also ask each feed whether it still answers

Nothing is changed. The exit code is 1 if anything is wrong.
"""
import sys
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path
from urllib.parse import urljoin, urlparse

here = Path(__file__).parent
fetch = "--fetch" in sys.argv
wrong = []


def web(address):
    return urlparse(address).scheme in ("http", "https")


def read(path):
    """The feeds and the lists a file names."""
    try:
        root = ET.parse(path).getroot()
    except ET.ParseError as e:
        wrong.append(f"{path.name}: not well-formed ({e})")
        return [], []
    opml = root if root.tag == "opml" else root.find(".//opml")
    if opml is None:
        wrong.append(f"{path.name}: not an OPML file")
        return [], []
    if not (opml.findtext("head/title") or "").strip():
        wrong.append(f"{path.name}: has no title in its head")
    feeds, lists = [], []
    for o in opml.iter("outline"):
        name = o.get("text") or o.get("title") or ""
        if o.get("xmlUrl"):
            if not name:
                wrong.append(f"{path.name}: a feed has no name ({o.get('xmlUrl')})")
            if not web(o.get("xmlUrl")):
                wrong.append(f"{path.name}: {name}: its feed is not a web address")
            feeds.append((name, o.get("xmlUrl")))
        elif o.get("url") and (o.get("type") == "include" or o.get("url").endswith(".opml")):
            if not name:
                wrong.append(f"{path.name}: a list has no name ({o.get('url')})")
            lists.append((name, o.get("url")))
    seen = set()
    for name, address in feeds:
        if address in seen:
            wrong.append(f"{path.name}: {name} is there twice")
        seen.add(address)
    return feeds, lists


def answers(address):
    request = urllib.request.Request(address, headers={"User-Agent": "open-index-check"})
    try:
        with urllib.request.urlopen(request, timeout=30) as reply:
            start = reply.read(4000).decode("utf-8", "replace").lower()
            return "<rss" in start or "<feed" in start or "<rdf" in start
    except Exception:
        return False


total = 0
top_feeds, top_lists = read(here / "index.opml")
files = [here / "index.opml"]
for name, address in top_lists:
    if web(address):
        continue  # kept by someone else, at their own address
    path = here / address
    if not path.is_file():
        wrong.append(f"index.opml: {name} points to {address}, which is not here")
        continue
    files.append(path)
named = {(here / a).resolve() for _, a in top_lists if not web(a)}
for path in sorted((here / "podcasts").glob("*.opml")):
    if path.resolve() not in named:
        wrong.append(f"{path.name}: is not named in index.opml")
for path in files[1:]:
    feeds, _ = read(path)
    total += len(feeds)
    if not feeds:
        wrong.append(f"{path.name}: names no feeds")
    if fetch:
        for name, address in feeds:
            if not answers(address):
                wrong.append(f"{path.name}: {name} did not answer as a feed ({address})")

print(f"{len(files) - 1} lists kept here, naming {total} feeds; {sum(web(a) for _, a in top_lists)} lists kept elsewhere.")
for line in wrong:
    print("wrong:", line)
sys.exit(1 if wrong else 0)
