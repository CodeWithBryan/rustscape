"""Record the repository files an oracle check's Python reads (tools/run_oracles.py).

tools/run_oracles.py puts this directory on PYTHONPATH and names a log file in
RS09_ORACLE_TRACE; Python imports `sitecustomize` at start-up, in every
generator and every Python process a generator starts. The hook appends one
line per file opened and per subprocess argument that names an existing path
(javac sources, classpath entries), so the runner can check that a check's
declared `inputs` cover what it actually read. It changes nothing a check
does; without RS09_ORACLE_TRACE it is not installed.

With RS09_ARTIFACT_CACHE set it also installs locked_downloads.py (beside this
file): pinned jars come from one shared store and downloads retry HTTP 429.
"""
import os
import sys

_LOG = os.environ.get("RS09_ORACLE_TRACE")


def _install(log):
    import threading

    # Per thread: generators read files from several threads (the login
    # compiler helper does), and one thread's write must not hide another's.
    state = threading.local()

    def write(kind, value):
        state.busy = True
        try:
            fd = os.open(log, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o644)
            try:
                os.write(fd, f"{kind}\t{os.path.abspath(value)}\n".encode("utf-8", "surrogateescape"))
            finally:
                os.close(fd)
        except OSError:
            pass
        finally:
            state.busy = False

    def path_of(value):
        if isinstance(value, int):
            return None
        try:
            return os.fsdecode(os.fspath(value))
        except TypeError:
            return None

    def hook(event, args):
        if getattr(state, "busy", False):
            return
        if event == "open" and args:
            path = path_of(args[0])
            if path:
                write("open", path)
        elif event == "subprocess.Popen" and len(args) > 1:
            argv = args[1]
            if isinstance(argv, (str, bytes)):
                # Windows audits the joined command line.
                import shlex

                argv = [a.strip('"') for a in shlex.split(os.fsdecode(argv), posix=False)]
            argv = list(argv or ())
            program = path_of(args[0]) if args[0] is not None else (path_of(argv[0]) if argv else None)
            if program:
                write("exec", program)
            for arg in argv:
                text = path_of(arg)
                if not text:
                    continue
                for part in text.split(os.pathsep):
                    if part and os.path.exists(part):
                        write("arg", part)

    sys.addaudithook(hook)


if _LOG:
    _install(_LOG)

if os.environ.get("RS09_ARTIFACT_CACHE"):
    import locked_downloads

    locked_downloads.install()
