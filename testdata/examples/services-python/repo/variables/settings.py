import os

import environ
from decouple import config

env = environ.Env()
A = os.environ["OPENAI_API_KEY"]
B = config("REDIS_URL", default="redis://localhost")
C = env.bool("DEBUG")
D = os.getenv(A)
