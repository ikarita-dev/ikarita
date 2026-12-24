from setuptools import find_namespace_packages, setup

REQUIRES = ["acme.money>=1"]

setup(
    name="acme-tax",
    description="The tax of each country.",
    package_dir={"": "src"},
    packages=find_namespace_packages("src"),
    install_requires=REQUIRES,
)
