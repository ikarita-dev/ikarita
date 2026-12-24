"""Shows the first pages of the site."""
from flask import Blueprint, render_template, request

bp = Blueprint("pages", __name__)


@bp.route("/")
@bp.route("/index")
def index():
    return render_template("index.html")


@bp.route("/contact", methods=["GET", "POST", "OPTIONS"])
def contact():
    if request.method == "POST":
        return render_template(request.form["page"])
    return render_template("contact.html")
