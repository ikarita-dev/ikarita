"""Reads the settings of the app from the environment."""
from pydantic_settings import BaseSettings


class Settings(BaseSettings):
    API_PREFIX: str = "/api/v1"
    REPORTS: str


settings = Settings()
