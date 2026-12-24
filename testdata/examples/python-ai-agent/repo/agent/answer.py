"""Writes the answer with the pages that the search found."""

import anthropic
from langchain_openai import ChatOpenAI


def answer(question, pages):
    return anthropic.Anthropic().messages.create(model="claude", messages=[])
