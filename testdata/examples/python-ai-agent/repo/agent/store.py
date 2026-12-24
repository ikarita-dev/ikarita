"""Keeps the scans of the pages."""

import boto3

client = boto3.client("s3")
queue = boto3.client("sts")
