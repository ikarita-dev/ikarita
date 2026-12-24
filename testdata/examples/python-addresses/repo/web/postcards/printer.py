"""Sends a card to the printer."""
import os
from urllib.parse import urljoin
from urllib.request import urlopen

import httpx

from postcards.settings import settings

BASE = os.getenv("PRINTER_URL", "https://api.card-printer.dev")
V2 = f"{BASE}/v2"
# The old printer was at https://old.card-printer.dev.


class Client:
    ROOT = "https://queue.fast-paper.dev"

    def __init__(self, region):
        self.region = region

    def wait(self):
        return urlopen(self.ROOT + "/length")

    def near(self):
        return httpx.get(f"https://{self.region}/near")


def send(card):
    httpx.post(f"{V2}/cards", json=card)
    httpx.get(f"{settings.stamp_url}/today")
    httpx.get(settings.letter_url)
    httpx.get(urljoin("https://slow-mail.dev", "/boxes"))
    httpx.post("https://hooks.slack.com/services/your-key")
    return {"help": "https://help.card-printer.dev"}
