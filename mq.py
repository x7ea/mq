import subprocess
import sys


def run_build(file: str):
    cmd, ext = ("powershell", "ps1") if file == "win32" else ("bash", "sh")
    subprocess.run([cmd, f"./build/{file}.{ext}"] + sys.argv[1:], check=False)

run_build(sys.platform)
