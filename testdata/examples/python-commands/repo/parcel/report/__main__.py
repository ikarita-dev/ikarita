"""Writes the report of the day."""
import argparse


def main():
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers()
    commands.add_parser("day")
    commands.add_parser("week")


main()
