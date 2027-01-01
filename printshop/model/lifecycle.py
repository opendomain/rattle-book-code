"""Executable specification, not a Rattle proof or implementation test.
Small-state exploration: balances, identity, terminal history and device attempts.
"""
from dataclasses import dataclass

@dataclass(frozen=True)
class State:
    credit: int
    available: int
    spent: int = 0
    jobs: tuple = ()  # sorted (id, pages, phase, physical send attempts)

    def invariant(self):
        ids = [i for i, *_ in self.jobs]
        assert len(ids) == len(set(ids))
        assert all(p > 0 and a in (0, 1) for _, p, _, a in self.jobs)
        assert all((phase == "pending" and attempts == 0) or
                   (phase in ("unknown", "settled", "released") and attempts == 1) or
                   (phase == "cancelled" and attempts == 0)
                   for _, _, phase, attempts in self.jobs)
        reserved = sum(p for _,p,s,_ in self.jobs if s in ("pending","unknown"))
        assert self.credit == self.available + reserved + self.spent
        assert self.spent == sum(p for _,p,s,_ in self.jobs if s=="settled")
        assert self.available >= 0

    def step(self, action, i, p=1):
        jobs = {j:(n,s,a) for j,n,s,a in self.jobs}
        av, spent = self.available, self.spent
        if action=="submit" and i not in jobs and 0<p<=av:
            jobs[i]=(p,"pending",0); av-=p
        elif i in jobs:
            n,s,a=jobs[i]
            if action=="send" and s=="pending":
                jobs[i]=(n,"unknown",1)
            elif action=="cancel" and s=="pending":
                jobs[i]=(n,"cancelled",0); av+=n
            elif action=="printed" and s=="unknown":
                jobs[i]=(n,"settled",1); spent+=n
            elif action=="not-printed" and s=="unknown":
                jobs[i]=(n,"released",1); av+=n
        result=State(self.credit,av,spent,tuple((j,*v) for j,v in sorted(jobs.items())))
        result.invariant()
        return result

def main():
    initial=State(4,4)
    seen={initial}; frontier={initial}
    for _ in range(8):
        new={s.step(action,i,p) for s in frontier
             for action in ("submit","send","cancel","printed","not-printed")
             for i in (1,2) for p in (1,2)} - seen
        seen |= new; frontier=new
    # A numerically consistent mutant duplicates an ID. An aggregate-only check misses it.
    bad=State(4,2,0,((1,1,"pending",0),(1,1,"pending",0)))
    try:
        bad.invariant()
    except AssertionError:
        pass
    else:
        raise AssertionError("identity mutant was accepted")
    print(f"{len(seen)} model states checked; identity mutant rejected")

if __name__=="__main__":
    main()
