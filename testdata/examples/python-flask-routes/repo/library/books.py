"""Lists, changes and lends the books."""
from flask import Blueprint
from flask.views import MethodView

from library.guard import login_required

# The prefix of the registration wins over this one.
bp = Blueprint("books", __name__, url_prefix="/old-books")


class BookView(MethodView):
    def get(self, book_id):
        return "a book"

    def delete(self, book_id):
        return "", 204


def lend(book_id):
    return "lent"


bp.add_url_rule("/<int:book_id>", view_func=BookView.as_view("book"))
bp.add_url_rule("/<int:book_id>/lend", view_func=login_required(lend), methods=["POST"])


@bp.get("/new")
@login_required
def new():
    return "a form"
