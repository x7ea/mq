import platform
import subprocess
import sys


def run_build(file: str):
    PATH = "./config/build/"
    cmd = ["powershell", f"{PATH}{file}.ps1"] if file == "Windows" else ["bash", f"{PATH}{file}.sh"]
    subprocess.run(cmd + sys.argv[1:], check=False)

os = platform.system().lower()
run_build(os)
