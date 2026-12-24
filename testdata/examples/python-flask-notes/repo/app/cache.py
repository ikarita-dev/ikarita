"""Keeps the last notes in memory."""

import redis

store = redis.from_url("redis://")
