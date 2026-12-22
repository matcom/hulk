"""Embed Scriptorium's local book fonts in the downloadable HTML edition."""

import base64
import re
from pathlib import Path
from urllib.parse import unquote


def embed_font(match):
    font = Path(unquote(match[1])).read_bytes()
    return "data:font/woff2;base64," + base64.b64encode(font).decode("ascii")


book = Path(__file__).parent / "build" / "expressions.html"
html = re.sub(r"""file://([^'")]+\.woff2)""", embed_font, book.read_text(encoding="utf-8"))
if "file:///" in html:
    raise ValueError("The offline edition still references local files")
html = html.replace(
    "<head>",
    '<head><meta name="viewport" content="width=device-width, initial-scale=1">'
    "<title>Programming HULK</title>",
    1,
)
headings = re.findall(r'<h([12]) id="([^"]+)"[^>]*>(.*?)</h[12]>', html)
links = "".join(
    f'<a class="level-{level}" href="#{anchor}">{title}</a>'
    for level, anchor, title in headings
)
contents = f'<nav aria-label="Contents"><details><summary>Contents</summary>{links}</details></nav>'
html = re.sub(r"(<body[^>]*>)", lambda m: m[1] + contents, html, count=1)
related = {
    "contextual-typing": ["expression-bodies", "inferring-parameter-types"],
    "expression-bodies": ["contextual-typing", "inferring-parameter-types"],
    "inferring-parameter-types": ["contextual-typing", "expression-bodies"],
    "mutual-recursion": ["branch-evaluation-and-types"],
}
titles = {anchor: title for _, anchor, title in headings}
for anchor, targets in related.items():
    if anchor not in titles:
        continue
    references = " · ".join(
        f'<a href="#{target}">{titles[target]}</a>' for target in targets if target in titles
    )
    heading = f'<h2 id="{anchor}">{titles[anchor]}</h2>'
    if references:
        html = html.replace(heading, heading + f'<aside>{references}</aside>', 1)
book.write_text(html, encoding="utf-8")
