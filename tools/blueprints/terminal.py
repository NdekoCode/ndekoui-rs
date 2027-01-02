# Runs a program in a terminal, which is when `ndekoui init` asks its questions.
# Usage: terminal.py <what to type> <program> [arguments]
import os
import pty
import sys

typed = sys.argv[1].encode()
program = sys.argv[2:]
pid, terminal = pty.fork()
if pid == 0:
    os.execvp(program[0], program)
os.write(terminal, typed)
while True:
    try:
        output = os.read(terminal, 4096)
    except OSError:
        break
    if not output:
        break
    os.write(1, output)
_, status = os.waitpid(pid, 0)
sys.exit(os.waitstatus_to_exitcode(status))
