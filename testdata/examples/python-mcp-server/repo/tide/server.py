"""Starts the MCP server and gives it its tools."""
from fastmcp import FastMCP

from tide import harbours, moon
from tide.next import next_high_water

mcp = FastMCP("tide")
mcp.add_tool(next_high_water)
harbours.register(mcp)


@mcp.tool()
def tide_at(harbour: str, hour: int) -> float:
    """Gives the height of the water."""
    return 0.0


@mcp.tool("compare-days")
def compare(first: str, second: str) -> str:
    """Compares two days."""
    return ""


@mcp.tool(name=moon.tool_name())
def moon_phase() -> str:
    """Gives the phase of the moon."""
    return ""


@mcp.resource("tide://harbours")
def all_harbours() -> list[str]:
    return []


@mcp.prompt()
def plan_a_trip() -> str:
    return "Plan a trip."


def main():
    mcp.run()
