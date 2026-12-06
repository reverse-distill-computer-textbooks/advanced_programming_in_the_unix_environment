"""Toy asynchronous length-bounded reader: no actual I/O or privileged APIs."""
from itertools import product

EVENTS = ("a", "bc", "INTR", "BLOCK", "EOF")

class Reader:
    def __init__(self, size):
        self.size = size
        self.data = ""
        self.status = "complete" if size == 0 else "pending"

    def push(self, event):
        if self.status in ("complete", "short_eof"):
            return
        self.status = "pending"
        if event == "EOF":
            self.status = "short_eof"
        elif event == "BLOCK":
            self.status = "waiting"
        elif event != "INTR":
            self.data += event[:self.size - len(self.data)]
            if len(self.data) == self.size:
                self.status = "complete"

def oracle(trace, size):
    # Derive from first-EOF prefix; controls are not payload.
    if size == 0:
        return "complete", ""
    end = trace.index("EOF") if "EOF" in trace else len(trace)
    useful = "".join(e for e in trace[:end] if e not in ("INTR", "BLOCK"))
    if len(useful) >= size:
        return "complete", useful[:size]
    if end < len(trace):
        return "short_eof", useful
    return ("waiting" if trace and trace[-1] == "BLOCK" else "pending"), useful

def run(trace, size):
    r = Reader(size)
    for event in trace:
        r.push(event)
    return r.status, r.data

def check():
    tested = 0
    for n in range(7):
        for t in product(EVENTS, repeat=n):
            for size in range(4):
                assert run(t, size) == oracle(t, size)
                tested += 1
    return tested

if __name__ == "__main__":
    for name, trace in [
        ("wait", ["a", "BLOCK"]),
        ("resumed", ["a", "BLOCK", "INTR", "bc"]),
        ("eof", ["a", "EOF", "bc"]),
    ]:
        status, data = run(trace, 3)
        print(f"{name}={status}:{data}")
    print(f"exhaustive_io_cases={check()}")
