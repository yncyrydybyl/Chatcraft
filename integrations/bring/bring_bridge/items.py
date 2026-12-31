"""Pure helpers: parsing user input, rendering and comparing lists."""

from __future__ import annotations

import re

from bring_api import BringPurchase
from bring_api.types import Items

UUID_RE = re.compile(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", re.I)
# Split on newlines and commas, but not in "1,5" or inside parentheses.
_SEP = re.compile(r"(?:\n|,(?!\d))(?![^()\n]*\))")
_ITEM = re.compile(r"^(.*?)\s*(?:\(([^()]*)\))?$", re.S)


def parse(text: str) -> list[tuple[str, str]]:
    """``"Milch (2 l), Brot"`` -> ``[("Milch", "2 l"), ("Brot", "")]``"""
    matches = (_ITEM.match(part.strip()) for part in _SEP.split(text))
    return [(m[1], (m[2] or "").strip()) for m in matches if m and m[1]]


def find(items: list[BringPurchase], name: str, spec: str = "") -> BringPurchase | None:
    """The item with this name; if there are several, the one with the same specification."""
    same = [i for i in items if i.itemId.casefold() == name.casefold()]
    return next((i for i in same if i.specification == spec), same[0] if same else None)


def label(item: BringPurchase) -> str:
    return f"{item.itemId} ({item.specification})" if item.specification else item.itemId


def render(name: str, items: Items) -> str:
    if not items.purchase:
        return f"🛒 {name}: alles eingekauft 🎉"
    return "\n".join([f"🛒 {name} ({len(items.purchase)})", *(f"• {label(i)}" for i in items.purchase)])


def diff(old: Items, new: Items) -> list[str]:
    before = {i.uuid: i for i in old.purchase}
    after = {i.uuid: i for i in new.purchase}
    done = {i.uuid for i in new.recently}
    return [
        *(f"➕ {label(i)}" for u, i in after.items() if u not in before),
        *(f"✏️ {label(i)}" for u, i in after.items() if u in before and label(i) != label(before[u])),
        *(f"{'✅' if u in done else '➖'} {label(i)}" for u, i in before.items() if u not in after),
    ]
