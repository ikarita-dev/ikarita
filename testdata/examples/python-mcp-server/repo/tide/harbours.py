"""Knows the harbours."""
from fastmcp import FastMCP


def register(server: FastMCP):
    @server.tool()
    def find_harbour(name: str) -> str:
        """Finds a harbour by its name."""
        return name
