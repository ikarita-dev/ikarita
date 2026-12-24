"""Answers the questions about one reader."""
from flask import Blueprint
from flask_restful import Api, Resource

bp = Blueprint("readers", __name__)
api = Api(bp)


class Card(Resource):
    def get(self, reader_id):
        return {}


api.add_resource(Card, "/<int:reader_id>/card")


@bp.route("/<int:reader_id>")
def reader(reader_id):
    return {}


@bp.route(make_rule("loans"), methods=["DELETE"])
def loans():
    return {}
