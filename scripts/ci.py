"""Stream a verification command and summarize its result on the GitHub check."""
from collections import deque
import re
import subprocess
import sys


def main():
    tail = deque(maxlen=32)
    passed = ignored = 0
    renderer = None
    sys.stdout.reconfigure(errors="replace")
    with subprocess.Popen(sys.argv[1:], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                          encoding="utf-8", errors="replace") as process:
        for line in process.stdout:
            print(line, end="", flush=True)
            summary = re.match(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", line)
            if summary:
                passed += int(summary[1])
                ignored += int(summary[2])
            if re.fullmatch(r"Modelshot window check: Direct3D 12 \([a-zA-Z]+\)", line.rstrip()):
                renderer = line.rstrip()
            if line.strip():
                tail.append(line.rstrip()[:500])
    if process.returncode:
        # Keep the error visible on the check even when the job log expires.
        message = "\n".join(tail).replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
        print(f"::error::{message}")
    else:
        if passed or ignored:
            print(f"::notice::{passed} Rust tests passed, {ignored} ignored")
        if renderer:
            print(f"::notice::{renderer}")
    return process.returncode


if __name__ == "__main__":
    sys.exit(main())
