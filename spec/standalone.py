"""Embed Scriptorium's local book fonts in the downloadable HTML edition."""

import base64
import re
from pathlib import Path
from urllib.parse import unquote


def embed_font(match):
    font = Path(unquote(match[1])).read_bytes()
    return "data:font/woff2;base64," + base64.b64encode(font).decode("ascii")


book = Path(__file__).parent / "build" / "hulk-spec.html"
html = re.sub(r"""file://([^'")]+\.woff2)""", embed_font, book.read_text(encoding="utf-8"))
if "file:///" in html:
    raise ValueError("The offline edition still references local files")
html = html.replace(
    "<head>",
    '<head><meta name="viewport" content="width=device-width, initial-scale=1">'
    "<title>The HULK Programming Language · A Guide and Reference</title>",
    1,
)
book.write_text(html, encoding="utf-8")
