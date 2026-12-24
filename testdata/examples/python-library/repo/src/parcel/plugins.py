import importlib


def load(name):
    importlib.import_module("parcel.errors")
    return importlib.import_module(name)
