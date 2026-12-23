"""The tools that a model can call."""

from mcp.server import MCPServer

from agent.answer import answer
from tools.search import search

mcp = MCPServer("Library")


@mcp.tool()
def ask(question: str) -> str:
    return answer(question, search(question))
