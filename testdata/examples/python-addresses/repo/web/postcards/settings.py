"""The settings of the app."""
from pydantic_settings import BaseSettings


class Settings(BaseSettings):
    stamp_url: str = "https://api.stamps-of-the-world.dev"
    letter_url: str


settings = Settings()
