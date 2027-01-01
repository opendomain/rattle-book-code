"""Bounded, executable lifecycle specification and independent transcript oracle.

This is not an unbounded Rattle proof. It checks the observable interface, including
immutable replay decisions, per-ID identity and the attempted-send boundary.
"""
from dataclasses import dataclass
import argparse
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
MAX_JOB = 100
ACTIVE = ("pending", "outcome-unknown")
TERMINAL = ("settled", "released", "cancelled")


@dataclass(frozen=True)
class State:
    credit: int
    available: int
    spent: int = 0
    jobs: tuple = ()  # ordered (id, pages, phase, attempts)
    requests: tuple = ()  # ordered (id, requested pages, accepted)

    @property
    def reserved(self):
        return sum(p for _, p, s, _ in self.jobs if s in ACTIVE)

    def invariant(self):
        jobs = {i: (p, s, a) for i, p, s, a in self.jobs}
        requests = {i: (p, ok) for i, p, ok in self.requests}
        assert len(jobs) == len(self.jobs) and len(requests) == len(self.requests)
        assert 0 <= self.available <= self.credit <= 255
        assert self.credit == self.available + self.reserved + self.spent
        assert self.spent == sum(p for p, s, _ in jobs.values() if s == "settled")
        assert set(jobs) == {i for i, (_, ok) in requests.items() if ok}
        for i, (p, s, a) in jobs.items():
            assert requests[i] == (p, True)
            assert 0 < p <= MAX_JOB
            assert ((s in ("pending", "cancelled") and a == 0)
                    or (s in ("outcome-unknown", "settled", "released") and a == 1))

    def step(self, action, i, arg=None):
        jobs = {j: (p, s, a) for j, p, s, a in self.jobs}
        requests = {j: (p, ok) for j, p, ok in self.requests}
        av, spent = self.available, self.spent
        if action == "submit":
            if i in requests:
                old, accepted = requests[i]
                reply = ("accepted" if accepted else "refused") if old == arg else "conflict"
            else:
                accepted = 0 < arg <= min(MAX_JOB, av)
                requests[i] = (arg, accepted)
                if accepted:
                    jobs[i] = (arg, "pending", 0)
                    av -= arg
                reply = "accepted" if accepted else "refused"
        else:
            pages, phase, attempts = jobs.get(i, (0, "unknown", 0))
            if action == "status":
                reply = f"{phase} {pages}" if phase in ACTIVE else phase
            elif action == "print":
                reply = "not-sent"
                if phase == "pending":
                    attempts = 1
                    if arg == "done":
                        phase, reply = "settled", "printed"
                        spent += pages
                    elif arg == "refused":
                        phase, reply = "released", "printer-refused"
                        av += pages
                    elif arg == "timeout":
                        phase, reply = "outcome-unknown", "no-reply"
                    else:
                        raise ValueError(arg)
                    jobs[i] = (pages, phase, attempts)
            elif action == "cancel":
                reply = "not-cancelled"
                if phase == "pending":
                    jobs[i] = (pages, "cancelled", 0)
                    av += pages
                    reply = "cancelled"
            elif action == "reconcile":
                reply = "unchanged"
                if phase == "outcome-unknown":
                    if arg == "printed":
                        phase = "settled"
                        spent += pages
                    elif arg == "not-printed":
                        phase = "released"
                        av += pages
                    else:
                        raise ValueError(arg)
                    jobs[i] = (pages, phase, attempts)
                    reply = phase
            else:
                raise ValueError(action)
        result = State(self.credit, av, spent, tuple((j, *v) for j, v in sorted(jobs.items())),
                       tuple((j, *v) for j, v in sorted(requests.items())))
        result.invariant()
        # Frame conditions: every other ID and all prior request outcomes are unchanged.
        new = {j: (p, s, a) for j, p, s, a in result.jobs}
        for j, p, s, a in self.jobs:
            if j != i or s in TERMINAL:
                assert new[j] == (p, s, a)
        new_requests = {j: (p, ok) for j, p, ok in result.requests}
        assert all(new_requests[j] == (p, ok) for j, p, ok in self.requests)
        return result, reply

    def balance(self):
        return f"available={self.available} reserved={self.reserved}"


def command_vectors():
    for i in (1, 2):
        for p in (0, 1, 2, 4, 101):
            yield ("submit", i, p)
        for reply in ("done", "refused", "timeout"):
            yield ("print", i, reply)
        for reply in ("printed", "not-printed"):
            yield ("reconcile", i, reply)
        yield ("cancel", i, None)
        yield ("status", i, None)


def render(credit, commands):
    state = State(credit, credit)
    lines = [f"open {credit}"]
    output = [f"opened {state.balance()}"]
    for action, i, arg in commands:
        lines.append(f"{action} {i}" + ("" if arg is None else f" {arg}"))
        state, reply = state.step(action, i, arg)
        output.append(f"{reply} {state.balance()}")
    output.append(f"final {state.balance()} pending={state.reserved}")
    return "\n".join(lines) + "\n", "\n".join(output) + "\n"


def explore():
    initial = State(4, 4)
    seen = {initial: ()}
    frontier = [initial]
    while frontier:
        state = frontier.pop()
        for command in command_vectors():
            after, _ = state.step(*command)
            if after not in seen:
                seen[after] = (*seen[state], command)
                frontier.append(after)
    # Aggregate-preserving ID alias and altered initial decision must be rejected.
    mutants = (
        State(4, 2, jobs=((1, 1, "pending", 0), (1, 1, "pending", 0)),
              requests=((1, 1, True), (2, 1, True))),
        State(4, 3, jobs=((1, 1, "pending", 0),), requests=((1, 2, True),)),
    )
    for mutant in mutants:
        try:
            mutant.invariant()
        except AssertionError:
            continue
        raise AssertionError("identity/history mutant accepted")
    return seen


def compare(command, script, expected):
    completed = subprocess.run(command, input=script.encode(), capture_output=True, timeout=30)
    if (completed.returncode, completed.stdout, completed.stderr) != (0, expected.encode(), b""):
        raise AssertionError(f"transcript mismatch: {command!r}\ninput:\n{script}\n"
                             f"expected:\n{expected}\nactual: {completed.returncode}, "
                             f"{completed.stdout!r}, {completed.stderr!r}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--shop", nargs=argparse.REMAINDER, help="built executable or command")
    opts = parser.parse_args()
    seen = explore()
    # One path to every reachable state, followed by all visible transitions and
    # status queries. Deterministic rather than random; process resets are explicit.
    if opts.shop:
        for state, path in seen.items():
            script, expected = render(state.credit, (*path, ("status", 1, None), ("status", 2, None)))
            compare(opts.shop, script, expected)
    # Negative control of the actual comparison routine, not only arithmetic.
    script, expected = render(4, (("submit", 1, 2),))
    try:
        compare(["python3", "-c", "print('mutant')"], script, expected)
    except AssertionError:
        pass
    else:
        raise AssertionError("comparison accepted divergent output")
    print(f"{len(seen)} reachable model states; identity/history and divergent-output mutants rejected")
    if opts.shop:
        print("All model-derived endpoint transcripts matched stdout, stderr and exit status")


if __name__ == "__main__":
    main()
