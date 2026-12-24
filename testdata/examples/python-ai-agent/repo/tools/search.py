"""Finds the pages that are near a question."""

from qdrant_client import QdrantClient

from agent import embed


def search(question):
    return QdrantClient().query_points(embed.MODEL)
