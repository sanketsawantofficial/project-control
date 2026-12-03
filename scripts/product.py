"""Print the product's name, version or file-name slug from product.toml, for the builds.

python scripts/product.py name|version|slug
"""

import re
import sys
import tomllib
from pathlib import Path

PRODUCT = tomllib.loads(
    (Path(__file__).resolve().parent.parent / "product.toml").read_text(encoding="utf-8")
)


def slug() -> str:
    """The name as it goes in file names: "Some Name" -> "Some-Name"."""
    return re.sub(r"[^A-Za-z0-9]+", "-", PRODUCT["APP_NAME"]).strip("-")


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else ""
    answers = {"name": PRODUCT["APP_NAME"], "version": PRODUCT["VERSION"], "slug": slug()}
    if what not in answers:
        sys.exit("say: name, version or slug")
    print(answers[what])
