"""The API for the terminals of the library."""
from flask import Blueprint

from library.api.readers import bp as readers_bp

bp = Blueprint("api", __name__, url_prefix="/api")
bp.register_blueprint(readers_bp, url_prefix="/readers")
