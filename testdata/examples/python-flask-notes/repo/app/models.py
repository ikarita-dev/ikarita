from app import db


class Note(db.Model):
    """One note of a person."""

    id = db.Column(db.Integer, primary_key=True)
