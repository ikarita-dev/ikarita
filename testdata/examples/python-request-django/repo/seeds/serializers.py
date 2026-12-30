"""The JSON of the packets."""
from rest_framework import serializers

from .models import Kind, Note, Packet


class KindSerializer(serializers.ModelSerializer):
    class Meta:
        model = Kind
        fields = ["name"]


class PacketSerializer(serializers.ModelSerializer):
    class Meta:
        model = Packet
        fields = ["grams"]


class PacketPageSerializer(serializers.ModelSerializer):
    kinds = KindSerializer(many=True, read_only=True)

    class Meta:
        model = Packet
        fields = ["grams", "kinds"]


class NoteSerializer(serializers.ModelSerializer):
    class Meta:
        model = Note
        fields = ["text", "packet"]
