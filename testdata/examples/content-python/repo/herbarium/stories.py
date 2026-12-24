"""Writes the story of a plant with a prompt from the folder prompts."""
from pathlib import Path

from openai import OpenAI

PROMPTS = Path(__file__).parent / "prompts"


def read(name):
    prompt = (PROMPTS / f"{name}.md").read_text()
    return OpenAI().responses.create(model="small", input=prompt)


def load(path):
    return open(path).read()
