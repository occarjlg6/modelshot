"""Stream a verification command and annotate its failure on the GitHub check."""
from collections import deque
import subprocess
import sys


def main():
    tail = deque(maxlen=32)
    with subprocess.Popen(sys.argv[1:], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                          encoding="utf-8", errors="replace") as process:
        for line in process.stdout:
            print(line, end="", flush=True)
            if line.strip():
                tail.append(line.rstrip()[:500])
    if process.returncode:
        # Keep the error visible on the check even when the job log expires.
        message = "\n".join(tail).replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
        print(f"::error::{message}")
    return process.returncode


if __name__ == "__main__":
    sys.exit(main())
