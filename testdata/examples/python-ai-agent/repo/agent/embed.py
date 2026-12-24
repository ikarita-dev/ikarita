"""Turns a page into numbers."""

from transformers import AutoModel

MODEL = AutoModel.from_pretrained("acme/tiny-reader")
