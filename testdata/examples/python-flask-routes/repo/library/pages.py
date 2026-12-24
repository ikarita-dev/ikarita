"""Shows the first pages of the site."""
from flask import Blueprint, abort

bp = Blueprint("pages", __name__)


@bp.route("/")
@bp.route("/index")
def index():
    return "Books"


@bp.route("/contact", methods=["GET", "POST", "OPTIONS"])
def contact():
    abort(404)
