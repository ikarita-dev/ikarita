from pydantic import PostgresDsn
from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    """The settings of the desk, from the environment."""

    model_config = SettingsConfigDict(env_file=".env")

    API_PREFIX: str = "/api/v1"
    DATABASE_URL: PostgresDsn
    SMTP_HOST: str | None = None


settings = Settings()
