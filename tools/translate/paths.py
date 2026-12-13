"""Where the translator's Python scripts find what lies outside their folder:
the repository this folder belongs to, ndekoui's checkout (`NDEKOUI_DIR`,
else the `ndekoui` folder next to the repository or next to one of its
parent folders) and the lanes' shared tools (`NDEKOUI_RS_LANES`, else
ndekoui-rs's `port/tools/lanes`)."""
import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
UPSTREAM = os.path.expanduser("~/.cache/ndekoui-rs-tools/upstream-02233b0")


def ndekoui_directory():
    given = os.environ.get("NDEKOUI_DIR")
    if given is not None:
        return Path(given).resolve()
    for folder in REPO.parents:
        candidate = folder / "ndekoui"
        if (candidate / "package.json").exists():
            return candidate
    raise SystemExit("ndekoui not found next to the repository: set NDEKOUI_DIR to its checkout")


def lanes_directory():
    given = os.environ.get("NDEKOUI_RS_LANES")
    if given is not None:
        return Path(given).resolve()
    own = REPO / "port" / "tools" / "lanes"
    if own.is_dir():
        return own
    for folder in REPO.parents:
        candidate = folder / "ndekoui-rs" / "port" / "tools" / "lanes"
        if candidate.is_dir():
            return candidate
    raise SystemExit("port/tools/lanes not found: set NDEKOUI_RS_LANES to it")
