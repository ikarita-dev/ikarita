"""Reads the settings from the environment."""
import os

SLOW = int(os.environ["SLOW_SECONDS"])
