"""Makes the app and registers its blueprints."""
from flask import Flask


def create_app():
    app = Flask(__name__)

    from library import search
    from library.api import bp as api_bp
    from library.books import bp as books_bp
    from library.pages import bp as pages_bp

    app.register_blueprint(pages_bp)
    app.register_blueprint(books_bp, url_prefix="/books")
    app.register_blueprint(api_bp)
    search.init_app(app)

    @app.route("/health")
    def health():
        return "ok"

    return app
