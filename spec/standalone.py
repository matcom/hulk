"""Prepare the standalone book with embedded fonts and linked navigation."""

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
# Scriptorium emits the same linked contents for print and screen.
headings = re.findall(r'<h([12]) id="([^"]+)"[^>]*>(.*?)</h[12]>', html)
targets = re.findall(r'<a class="toc-entry [^"]+" href="#([^"]+)"', html)
if 'class="tp-title"' not in html:
    raise ValueError("The book must have a title page")
if not targets or len(set(targets)) != len(targets) or targets != [anchor for _, anchor, _ in headings]:
    raise ValueError("The contents must link to every chapter and section in order")
start = html.index('<div class="unit"><div class="toc-h">')
end = html.index('<div class="pagebreak">', start)
html = (
    html[:start]
    + '<nav id="contents" aria-label="Contents">'
    + html[start:end]
    + '</nav><div class="book-bar"><a href="#contents">↑ Contents</a></div>'
    + html[end:]
)
related = {
    "the-match-expression": ["reading-a-line-and-evaluation-order"],
    "names-and-guards": ["scope-and-shadowing"],
    "exhaustiveness-and-unreachable-arms": ["recursion"],
    "handling-a-failed-division": ["branch-evaluation-and-types", "integer-division-and-euclids-algorithm"],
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
