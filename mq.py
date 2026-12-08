import subprocess
import sys


def run_build(file: str):
    PATH = "./config/build/"
    cmd = ["powershell", f"{PATH}{file}.ps1"] if file == "win32" else ["bash", f"{PATH}{file}.sh"]
    subprocess.run(cmd + sys.argv[1:], check=False)

os = sys.platform
run_build(os)
