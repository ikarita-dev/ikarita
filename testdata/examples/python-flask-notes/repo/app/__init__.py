"""A small app for notes.

Use it with::

    app = Flask(__name__)
"""

from flask import Flask
from flask_sqlalchemy import SQLAlchemy

from config import Config

db = SQLAlchemy()


def create_app(config=Config):
    app = Flask(__name__)
    db.init_app(app)

    from app.main import bp

    app.register_blueprint(bp)
    return app


from app import models
