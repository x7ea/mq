import platform
import subprocess
import sys


def run_build(file: str):
    cmd = ["powershell", f"./build/{file}.ps1"] if file == "Windows" else ["bash", f"./build/{file}.sh"]
    subprocess.run(cmd + sys.argv[1:], check=False)

os = platform.system()
run_build(os)
