import platform
import subprocess
import sys


def run_build(file: str):
    subprocess.run([f"./build/{file}.sh", sys.argv[1]], check=False)

run_build(platform.system())
